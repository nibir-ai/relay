import json
from pathlib import Path

import pytest
from relay_backend.realtime import configuration, status_record
from relay_backend import install_relay
from fastapi import FastAPI


STATUS_FIXTURES = json.loads(
    (Path(__file__).parent / "fixtures" / "realtime-status.json").read_text(encoding="utf-8")
)


@pytest.mark.parametrize("url", ["http://team.example", "https://user:secret@team.example", "https://team.example/?token=secret", "https://team.example/prefix", "ftp://team.example"])
def test_team_urls_reject_insecure_or_credential_bearing_origins(url):
    with pytest.raises(ValueError):
        configuration({"url":url,"project":"example","token":"private"})


def test_team_configuration_requires_all_values_and_supports_loopback(monkeypatch):
    for key in ("RELAY_TEAM_URL", "RELAY_TEAM_PROJECT", "RELAY_TEAM_TOKEN"):
        monkeypatch.delenv(key, raising=False)
    assert configuration() is None
    monkeypatch.setenv("RELAY_TEAM_URL", "http://127.0.0.1:4490/")
    with pytest.raises(ValueError, match="together"):
        configuration()
    monkeypatch.setenv("RELAY_TEAM_PROJECT", "example")
    monkeypatch.setenv("RELAY_TEAM_TOKEN", "private")
    assert configuration()["url"] == "http://127.0.0.1:4490"
    with pytest.raises(ValueError, match="both"):
        install_relay(FastAPI(), sync_status=True)


def test_team_status_matches_shared_protocol_fixture():
    row = STATUS_FIXTURES["status"]
    assert status_record({**row, **STATUS_FIXTURES["ignoredFields"]}) == row


@pytest.mark.parametrize("case", STATUS_FIXTURES["invalidStatuses"], ids=lambda case: case["name"])
def test_team_status_rejects_invalid_shared_protocol_fixtures(case):
    with pytest.raises(ValueError):
        status_record({**STATUS_FIXTURES["status"], **case["overrides"]})
