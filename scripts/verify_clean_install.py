"""Exercise the published-style wheel from a clean environment outside the checkout."""
import argparse
import subprocess
import tempfile
import tomllib
import venv
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--minimum-dependencies", action="store_true", help="Verify the declared minimum runtime versions.")
source = parser.add_mutually_exclusive_group()
source.add_argument("--public-index", action="store_true", help="Install the latest version from PyPI and verify it matches this release.")
source.add_argument("--source-distribution", action="store_true", help="Install the built source archive instead of the wheel.")
args = parser.parse_args()
project = tomllib.loads((ROOT / "apps/agent/pyproject.toml").read_text())["project"]
stem = f"{project['name'].replace('-', '_')}-{project['version']}"
distribution = ROOT / "dist" / (f"{stem}.tar.gz" if args.source_distribution else f"{stem}-py3-none-any.whl")
with tempfile.TemporaryDirectory(prefix="relay-customer-") as directory:
    root = Path(directory)
    venv.EnvBuilder(with_pip=True).create(root / "env")
    python = root / "env" / ("Scripts/python.exe" if __import__('os').name == 'nt' else "bin/python")
    dependencies = ["fastapi==0.115.0", "uvicorn==0.30.0", "httpx==0.28.0"] if args.minimum_dependencies else []
    install = [project["name"], "--index-url", "https://pypi.org/simple", "--no-cache-dir"] if args.public_index else [str(distribution)]
    subprocess.run([str(python), "-m", "pip", "install", *install, *dependencies], cwd=root, check=True)
    import shutil
    shutil.copyfile(ROOT / "examples/fastapi/main.py", root / "main.py")
    shutil.copyfile(ROOT / "scripts/consumer_smoke.py", root / "verify.py")
    subprocess.run([str(python), str(root / "verify.py"), project["version"]], cwd=root, check=True)
