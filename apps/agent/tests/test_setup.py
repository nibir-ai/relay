import ast
import json
import os
import subprocess
import sys

import httpx
import pytest

from relay_backend.setup import doctor, initialize


def test_cli_help_and_version():
    from relay_backend import __version__
    help_result = subprocess.run([sys.executable,"-m","relay_backend","--help"],capture_output=True,text=True,check=True)
    assert "doctor" in help_result.stdout and "init" in help_result.stdout
    result = subprocess.run([sys.executable,"-m","relay_backend","--version"],capture_output=True,text=True,check=True)
    assert result.stdout.strip() == __version__


def test_init_preview_apply_idempotency_and_no_execution(tmp_path, capsys):
    file = tmp_path / "main.py"
    text = 'from fastapi import FastAPI\napp = FastAPI(title="Test")\nraise RuntimeError("must never execute")\n'
    file.write_bytes(text.replace("\n", "\r\n").encode())
    assert initialize(tmp_path)
    assert file.read_text() == text
    assert "Preview only" in capsys.readouterr().out
    assert initialize(tmp_path, apply=True)
    result = file.read_bytes()
    assert b"install_relay(app)\r\n" in result
    assert b"\n" not in result.replace(b"\r\n", b"")
    ast.parse(result)
    assert not initialize(tmp_path, apply=True)
    assert file.read_bytes() == result


def test_init_rejects_source_growth_before_editing(tmp_path, monkeypatch):
    file = tmp_path / "main.py"
    source = b"from fastapi import FastAPI\napp = FastAPI()\n"
    file.write_bytes(source)
    original_fstat = os.fstat

    def grow_after_inspection(descriptor):
        info = original_fstat(descriptor)
        with file.open("ab") as stream:
            stream.truncate(512 * 1024 + 1)
        return info

    monkeypatch.setattr(os, "fstat", grow_after_inspection)
    with pytest.raises(ValueError, match="byte limit"):
        initialize(tmp_path, apply=True)
    assert file.read_bytes() == source.ljust(512 * 1024 + 1, b"\0")


@pytest.mark.parametrize("text", [
    'from fastapi import FastAPI\ndef factory():\n    return FastAPI()\n',
    'from fastapi import FastAPI\na = FastAPI()\nb = FastAPI()\n',
    'from fastapi import FastAPI\napp = FastAPI(); other = 1\n',
    'from fastapi import FastAPI\napp = FastAPI()\napp = None\n',
    'from fastapi import FastAPI\nFastAPI = lambda: None\napp = FastAPI()\n',
])
def test_ambiguous_init_does_not_edit(tmp_path, text):
    file = tmp_path / "main.py"; file.write_text(text)
    assert not initialize(tmp_path, apply=True)
    assert file.read_text() == text


@pytest.mark.parametrize("apply", [False, True])
def test_init_guides_a_simple_factory_without_editing_or_importing(tmp_path, capsys, apply):
    file = tmp_path / "entry.py"
    source = (
        'from fastapi import FastAPI as Service\n'
        'raise RuntimeError("must never execute")\n'
        'def create_app():\n'
        '    api = Service()\n'
        '    @api.get("/me")\n'
        '    def me():\n'
        '        return {"ok": True}\n'
        '    return api\n'
    ).encode()
    file.write_bytes(source)
    assert not initialize(tmp_path, apply=apply)
    output = capsys.readouterr().out
    assert "Factory candidate: entry.py (create_app). No source changes." in output
    assert "Verify your startup command" in output
    assert "install_relay(api)" in output
    assert file.read_bytes() == source


@pytest.mark.parametrize("source", [
    "def create_app():\n    return FastAPI()\n",
    "def create_app():\n    app = FastAPI()\n    if flag:\n        return None\n    return app\n",
    "def create_app():\n    app = FastAPI()\n    app = wrap(app)\n    return app\n",
    "def create_app(FastAPI):\n    app = FastAPI()\n    return app\n",
    "def create_app():\n    app = FastAPI()\n    return app\ncreate_app = wrap(create_app)\n",
    "@decorate\ndef create_app():\n    app = FastAPI()\n    return app\n",
    "import relay_backend\ndef create_app():\n    app = FastAPI()\n    relay_backend.install_relay(app)\n    return app\n",
])
def test_init_skips_ambiguous_or_already_mounted_factory(tmp_path, capsys, source):
    file = tmp_path / "entry.py"
    source = ("from fastapi import FastAPI\n" + source).encode()
    file.write_bytes(source)
    assert not initialize(tmp_path, apply=True)
    assert "Factory candidate:" not in capsys.readouterr().out
    assert file.read_bytes() == source


def test_init_does_not_pick_a_factory_when_another_app_exists(tmp_path, capsys):
    entry = tmp_path / "factory.py"
    source = "from fastapi import FastAPI\ndef create_app():\n    app = FastAPI()\n    return app\n"
    entry.write_text(source)
    other = tmp_path / "other.py"
    other.write_text("from fastapi import FastAPI\napp = FastAPI()\n")
    assert not initialize(tmp_path, apply=True)
    assert "Factory candidate:" not in capsys.readouterr().out
    assert entry.read_text() == source


def test_init_checks_constructor_reassignment_in_the_candidate_file(tmp_path, capsys):
    entry = tmp_path / "main.py"
    source = "from fastapi import FastAPI as API\nAPI = other_factory\napp = API()\n"
    entry.write_text(source)
    (tmp_path / "other.py").write_text("from fastapi import FastAPI\n")
    assert not initialize(tmp_path, apply=True)
    assert "reassigned" in capsys.readouterr().out
    assert entry.read_text() == source


def test_doctor_only_fetches_schema_and_health_and_omits_secrets(tmp_path, monkeypatch):
    requests = []
    spec = {"openapi":"3.1.0","info":{"title":"private-example","version":"1"},"paths":{}}
    def handler(request):
        requests.append(request)
        return httpx.Response(200, json=spec if request.url.path == "/schema" else {"status":"ok","mode":"local","csrf_token":"private-token"})
    client = httpx.Client
    monkeypatch.setattr("relay_backend.setup.httpx.Client", lambda **kwargs: client(**kwargs, transport=httpx.MockTransport(handler)))
    result = doctor(tmp_path, "http://127.0.0.1:8000", "/schema")
    assert [request.url.path for request in requests] == ["/schema", "/relay/__relay/health"]
    assert all(request.method == "GET" for request in requests)
    assert "private" not in json.dumps(result)
    assert next(row for row in result["checks"] if row["name"] == "openapi")["state"] == "ok"
    result = doctor(tmp_path, "http://user:secret@example.com:8000")
    assert "secret" not in json.dumps(result)
    assert result["checks"][-1]["state"] == "error"


def test_doctor_malformed_schema_and_unreachable(tmp_path, monkeypatch):
    client = httpx.Client
    monkeypatch.setattr("relay_backend.setup.httpx.Client", lambda **kwargs: client(**kwargs, transport=httpx.MockTransport(lambda _: httpx.Response(200,text="private-not-json"))))
    result = doctor(tmp_path, "http://127.0.0.1:8000")
    assert result["checks"][-2]["state"] == "error"
    assert "private" not in json.dumps(result)
