"""Test independent native Python and Node integrations against one team service."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import tomllib
import urllib.error
import urllib.request

ROOT = Path(__file__).resolve().parents[1]


def request(base, method, path, data=None, csrf=None):
    headers = {"Content-Type": "application/json"}
    if csrf:
        headers.update(Origin=base, **{"X-Relay-CSRF": csrf})
    message = urllib.request.Request(base + path, method=method, headers=headers,
                                     data=json.dumps(data).encode() if data is not None else None)
    try:
        with urllib.request.urlopen(message, timeout=8) as response:
            return response.status, json.load(response)
    except urllib.error.HTTPError as error:
        return error.code, json.load(error)


def wait(check, timeout=20):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            value = check()
            if value:
                return value
        except (OSError, urllib.error.URLError):
            pass
        time.sleep(0.1)
    raise AssertionError("Realtime integration did not reach its expected state.")


def main(require_installed=False, public_index=False, upgrade_from_public=False):
    if require_installed:
        import relay_backend
        import relay_team
        assert all("site-packages" in str(module.__file__) for module in (relay_backend, relay_team))
    node = shutil.which("node")
    assert node, "Node.js is required for the cross-runtime consumer check."
    version = tomllib.loads((ROOT / "apps/agent/pyproject.toml").read_text())["project"]["version"]
    names = {"python": "Python", "node": "Node"}
    if not (public_index or upgrade_from_public):
        fixture_path = ROOT / "apps/agent/tests/fixtures/realtime-status.json"
        status_fixture = json.loads(fixture_path.read_text(encoding="utf-8"))
        names = dict.fromkeys(names, status_fixture["status"]["actor_name"])
    actors = {identity: {"id": identity, "name": name, "email": ""} for identity, name in names.items()}
    with tempfile.TemporaryDirectory(prefix="relay-native-team-") as temporary:
        folder = Path(temporary)
        consumer_python = sys.executable
        if upgrade_from_public:
            import venv
            venv.EnvBuilder(with_pip=True).create(folder / "consumer-env")
            consumer_python = str(folder / "consumer-env" / ("Scripts/python.exe" if os.name == "nt" else "bin/python"))
            subprocess.run([consumer_python, "-m", "pip", "install", "relay-backend[realtime]==0.0.5",
                            "--index-url", "https://pypi.org/simple"], check=True)
        processes = []
        def start(command, environment):
            process = subprocess.Popen(command, cwd=folder, env=environment,
                                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            processes.append(process)
            return process
        def stop(process):
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=8)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait(timeout=5)
        def port():
            with socket.socket() as candidate:
                candidate.bind(("127.0.0.1", 0))
                return candidate.getsockname()[1]
        subprocess.run(["git", "init", "-q", str(folder)], check=True)
        environment = dict(os.environ)
        for key in ("PYTHONPATH", "RELAY_TEAM_URL", "RELAY_TEAM_PROJECT", "RELAY_TEAM_TOKEN"):
            environment.pop(key, None)
        members = [{"id": identity, "name": name, "role": "writer",
                    "token_sha256": hashlib.sha256((identity + "-developer-secret").encode()).hexdigest()}
                   for identity, name in names.items()]
        members.append({"id":"reader","name":"Reader","role":"reader","token_sha256":hashlib.sha256(b"reader-developer-secret").hexdigest()})
        configuration = folder / "members.json"
        configuration.write_text(json.dumps({"projects": {"example": {"members": members}}}))
        ports = set()
        while len(ports) < 3:
            ports.add(port())
        team_port, python_port, node_port = sorted(ports)
        team_base, python_base, node_base = [f"http://127.0.0.1:{value}" for value in (team_port, python_port, node_port)]
        team_environment = {**environment, "RELAY_TEAM_CONFIG": str(configuration), "RELAY_TEAM_DB": str(folder / "team.sqlite3")}
        team_command = [consumer_python, "-m", "relay_backend", "team", "serve", "--config", str(configuration), "--database", str(folder / "team.sqlite3"), "--port", str(team_port)]
        python_environment = {**environment, "RELAY_TEAM_URL": team_base, "RELAY_TEAM_PROJECT": "example", "RELAY_TEAM_TOKEN": "python-developer-secret"}
        node_environment = {**python_environment, "RELAY_TEAM_TOKEN": "node-developer-secret", "RELAY_TEST_PORT": str(node_port)}
        (folder / "backend.py").write_text('''from pathlib import Path
from fastapi import FastAPI, Header, HTTPException
from relay_backend import install_relay
app = FastAPI(title="Native team consumer")
@app.get("/api/me")
def me(authorization: str | None = Header(default=None)):
    if authorization != "Bearer local-api-secret":
        raise HTTPException(401, "API authorization required")
    return {"local": True}
install_relay(app, db_path=Path("workspace.sqlite3"))
''')
        (folder / "node.cjs").write_text('''const http=require('node:http');
const fs=require('node:fs');
const {relay}=require('./node_modules/relay-backend');
const middleware=relay({openapi:JSON.parse(fs.readFileSync('schema.json','utf8')),dataDir:process.cwd()+'/node-data'});
const server=http.createServer((req,res)=>{
  if(req.url.startsWith('/relay')) return middleware(req,res);
  res.setHeader('Content-Type','application/json');
  if(req.url==='/api/me' && req.headers.authorization==='Bearer local-api-secret') return res.end('{"local":true}');
  res.statusCode=401;res.end('{"detail":"API authorization required"}');
});
server.listen(Number(process.env.RELAY_TEST_PORT),'127.0.0.1');
process.on('SIGTERM',async()=>{await middleware.close();server.close();});
''')
        (folder / "package.json").write_text('{"name":"relay-team-consumer","private":true}')
        npm_cli = Path(subprocess.check_output([node, "-p", "require('node:path').join(require('node:path').dirname(process.execPath),'node_modules/npm/bin/npm-cli.js')"], text=True).strip())
        npm = [node, str(npm_cli)] if npm_cli.exists() else [shutil.which("npm")]
        package = "relay-backend@0.0.5" if upgrade_from_public else "relay-backend" if public_index else str(ROOT / "dist" / f"relay-backend-{version}.tgz")
        subprocess.run([*npm, "install", "--ignore-scripts", "--no-audit", "--no-fund",
                        "--registry=https://registry.npmjs.org", "--prefer-online", "--cache", str(folder / "npm-cache"),
                        package], cwd=folder, check=True)
        assert json.loads((folder / "node_modules/relay-backend/package.json").read_text())["version"] == ("0.0.5" if upgrade_from_public else version)
        try:
            team = start(team_command, team_environment)
            wait(lambda: request(team_base, "GET", "/health")[0] == 200)
            python_command = [consumer_python, "-m", "uvicorn", "backend:app", "--host", "127.0.0.1", "--port", str(python_port), "--timeout-graceful-shutdown", "2"]
            python = start(python_command, python_environment)
            wait(lambda: request(python_base, "GET", "/relay/__relay/health")[0] == 200)
            schema = request(python_base, "GET", "/openapi.json")[1]
            (folder / "schema.json").write_text(json.dumps(schema))
            node_process = start([node, str(folder / "node.cjs")], node_environment)
            wait(lambda: request(node_base, "GET", "/relay/__relay/health")[0] == 200)
            clients = {}
            for base in (python_base, node_base):
                csrf = request(base, "GET", "/relay/__relay/health")[1]["csrf_token"]
                snapshot = request(base, "POST", "/relay/__relay/sources/inspect", {}, csrf)[1]
                endpoint = next(row for row in snapshot["endpoints"] if row["id"] == "GET /api/me")
                clients[base] = (csrf, endpoint["fingerprint"])
                wait(lambda base=base: request(base, "GET", "/relay/__relay/workspace")[1].get("status_sync", {}).get("state") == "synced")
            assert clients[python_base][1] == clients[node_base][1], "Contract fingerprints must agree across runtimes."
            def update(base, progress=None, note=None, revision=None):
                csrf, fingerprint = clients[base]
                payload = {"endpoint_id": "GET /api/me", "fingerprint": fingerprint}
                if progress is not None: payload["progress"] = progress
                if note is not None: payload["note"] = note
                if revision is not None: payload["expected_revision"] = revision
                return request(base, "POST", "/relay/__relay/endpoints/update", payload, csrf)
            def row(base):
                return request(base, "GET", "/relay/__relay/workspace")[1]["endpoints"]["GET /api/me"]
            status_file = folder / ".relay" / "status.json"
            status_file.parent.mkdir()
            original = json.dumps({"version": 1, "endpoints": {"GET /api/me": {
                "fingerprint": clients[python_base][1], "progress": "done",
                "updated_by": {"name": "Old Git author", "email": "private@example.test"},
                "updated_at": "2026-10-01T00:00:00Z", "note": "Private Git note"}}})
            status_file.write_text(original)
            previews = {base: request(base, "GET", "/relay/__relay/statuses/migration")[1] for base in clients}
            assert all(p["entries"][0]["eligible"] for p in previews.values())
            assert "private@example.test" not in json.dumps(previews) and "Private Git note" not in json.dumps(previews)
            imported = request(python_base, "POST", "/relay/__relay/statuses/migration",
                {"plan_id": previews[python_base]["plan_id"], "selected": ["GET /api/me"]}, clients[python_base][0])
            assert imported[0] == 200 and imported[1]["imported"] == ["GET /api/me"]
            wait(lambda: row(node_base).get("team_revision") == 1)
            stale = request(node_base, "POST", "/relay/__relay/statuses/migration",
                {"plan_id": previews[node_base]["plan_id"], "selected": ["GET /api/me"]}, clients[node_base][0])
            assert stale[0] == 409 and row(node_base)["updated_by"] == actors["python"]
            assert status_file.read_text() == original
            assert update(python_base, "in_progress", "Private Python note", 1)[0] == 200
            wait(lambda: row(node_base).get("team_revision") == 2)
            assert row(node_base)["progress"] == "in_progress" and row(node_base)["updated_by"] == actors["python"]
            assert row(node_base)["note"] == ""
            assert update(node_base, "done", revision=0)[0] == 409
            assert update(node_base, "needs_fixing", revision=2)[0] == 200
            wait(lambda: row(python_base).get("team_revision") == 3)
            assert row(python_base)["updated_by"] == actors["node"]
            stop(team)
            for base in (python_base, node_base):
                wait(lambda base=base: request(base, "GET", "/relay/__relay/workspace")[1]["status_sync"]["state"] == "offline")
                assert update(base, "done", revision=3)[0] == 503
                assert update(base, note="Local note during outage")[0] == 200
                response = request(base, "POST", "/relay/__relay/execute",
                    {"method":"GET", "path":"/api/me", "headers":{"Authorization":"Bearer local-api-secret"}}, clients[base][0])
                assert response[0] == 200 and response[1]["status"] == 200
                assert json.loads(response[1]["body"]) == {"local": True}
            stop(python)
            stop(node_process)
            if upgrade_from_public:
                membership_before = configuration.read_bytes()
                git_before = status_file.read_bytes()
                subprocess.run([consumer_python, "-m", "pip", "install", "--force-reinstall",
                                str(ROOT / "dist" / f"relay_backend-{version}-py3-none-any.whl") + "[realtime]"],
                               cwd=folder, check=True)
                subprocess.run([*npm, "install", "--ignore-scripts", "--no-audit", "--no-fund",
                                str(ROOT / "dist" / f"relay-backend-{version}.tgz")], cwd=folder, check=True)
                assert configuration.read_bytes() == membership_before
                assert status_file.read_bytes() == git_before
            start(python_command, python_environment)
            start([node, str(folder / "node.cjs")], node_environment)
            wait(lambda: request(node_base, "GET", "/relay/__relay/health")[0] == 200)
            new_csrf = request(node_base, "GET", "/relay/__relay/health")[1]["csrf_token"]
            assert request(node_base, "POST", "/relay/__relay/sources/inspect", {}, new_csrf)[0] == 200
            for base in (python_base, node_base):
                wait(lambda base=base: row(base).get("team_revision") == 3)
                assert row(base)["progress"] == "needs_fixing"
                assert row(base)["note"] == "Local note during outage"
                assert row(base)["fingerprint"] == clients[base][1]
                assert row(base)["updated_by"] == actors["node"]
            start(team_command, team_environment)
            for base in (python_base, node_base):
                wait(lambda base=base: request(base, "GET", "/relay/__relay/workspace")[1]["status_sync"]["state"] == "synced")
                assert row(base)["team_revision"] == 3
            if upgrade_from_public:
                for base in (python_base, node_base):
                    csrf = request(base, "GET", "/relay/__relay/health")[1]["csrf_token"]
                    clients[base] = (csrf, clients[base][1])
                assert update(python_base, "done", revision=3)[0] == 200
                wait(lambda: row(node_base).get("team_revision") == 4)
                assert row(node_base)["progress"] == "done"
                assert row(node_base)["updated_by"] == actors["python"]
                assert row(node_base)["note"] == "Local note during outage"
            for filename in ("team.sqlite3", "workspace.sqlite3"):
                content = (folder / filename).read_bytes()
                assert b"local-api-secret" not in content and b"developer-secret" not in content
            for filename in (folder / "node-data").glob("*.json"):
                assert "developer-secret" not in filename.read_text() and "local-api-secret" not in filename.read_text()
            assert list(folder.glob("**/.relay/status.json")) == [status_file] and status_file.read_text() == original, "Realtime mode must preserve Git files."
            if not public_index:
                # This diagnostic capability is source development after 0.0.5.
                before_diagnostics = (folder / "team.sqlite3").read_bytes()
                commands = [[consumer_python, "-m", "relay_backend", "doctor", "--project", str(folder), "--status-mode", "realtime", "--json"],
                            [node, str(folder / "node_modules/relay-backend/lib/cli.cjs"), "doctor", "--project", str(folder), "--status-mode", "realtime", "--json"]]
                for command in commands:
                    for token, permission in (("python-developer-secret", "Writer"), ("reader-developer-secret", "Read-only")):
                        checked = subprocess.run(command, cwd=folder, env={**python_environment, "RELAY_TEAM_TOKEN": token},
                                                 capture_output=True, text=True, check=True)
                        checks = json.loads(checked.stdout)["checks"]
                        access = next(check for check in checks if check["name"] == "team_access")
                        assert permission in access["message"] and access["state"] in {"ok", "info"}
                        assert "developer-secret" not in checked.stdout and "local-api-secret" not in checked.stdout
                assert (folder / "team.sqlite3").read_bytes() == before_diagnostics
            print("Native Python/Node realtime: reviewed create-only Git migration, acknowledgement, attribution, conflict, private notes, offline API testing, cached restart and reconnect passed.")
            if upgrade_from_public:
                print("Public 0.0.5 realtime peers upgraded in place; membership configuration, Git status files, local notes, contract metadata, cached attribution and post-upgrade live writes passed.")
        finally:
            for process in reversed(processes):
                stop(process)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--require-installed", action="store_true")
    parser.add_argument("--public-index", action="store_true")
    parser.add_argument("--upgrade-from-public", action="store_true", help="Seed public 0.0.5 peers, upgrade in place during an outage, then verify reconnect recovery.")
    args = parser.parse_args()
    if args.public_index and args.upgrade_from_public:
        parser.error("Choose public-index verification or an upgrade, not both.")
    main(args.require_installed, args.public_index, args.upgrade_from_public)
