# Relay Backend

[API testing workflow](https://github.com/nibir-ai/relay/blob/main/docs/API-TESTING.md) covers discovery, authorization, requests, responses and exports.

An offline API testing interface for your FastAPI application. Install one Python package, mount it once, and open `/relay` on your backend's existing port.

[Documentation](https://relay-backend.pages.dev/) · [Swagger UI alternative](https://relay-backend.pages.dev/swagger-ui-alternative/) · [Free Postman alternative for local APIs](https://relay-backend.pages.dev/postman-alternative/)

The 0.1.0 backend beta adds session request history, response checks, and reviewed JSON and offline .relay downloads. Request history stays in the current browser tab. Review each export before sharing.

## Install

![Install Relay, mount it on FastAPI, then open /relay on the backend's existing port.](https://raw.githubusercontent.com/nibir-ai/relay/v0.0.5/docs/assets/fastapi-quickstart.png)

1. Install in your backend's Python environment:

```sh
python -m pip install relay-backend
```


A fresh installation gets the latest stable release. To update an existing installation:

```sh
python -m pip install --upgrade relay-backend
```

Restart the backend after upgrading. The browser title uses your application's name: `FastAPI(title="Ludo Portal")` becomes `Relay - Ludo Portal`. Any application's title works.

2. Add these lines where your FastAPI `app` is created:

```python
from relay_backend import install_relay
install_relay(app)
```

3. Restart the backend with its usual command and open `/relay` on its existing port.

<details>
<summary>Complete example for a new app</summary>

```python
from fastapi import FastAPI
from relay_backend import install_relay

app = FastAPI()
install_relay(app)

@app.get("/health", tags=["System"])
def health():
    return {"status": "ok"}
```

Run your backend normally, for example `uvicorn main:app --reload`, then visit `http://localhost:8000/relay/`.

</details>

No repository clone, Node installation, frontend build, CDN, separate Relay process, or target URL is required. Existing applications only need the import and `install_relay(app)` call. Use `install_relay(app, enabled=settings.DEBUG)` to keep Relay under your application's development flag. Install it on the FastAPI object before wrapping that object in Socket.IO or another ASGI wrapper.

## Included

- Code-generated OpenAPI endpoints grouped by tags, with inline request/response testing.
- Shared and per-endpoint bearer, Basic, API-key and explicit no-auth modes.
- Five color schemes, copy controls, response focus, and Relay/JSON endpoint exports.
- Manual endpoint status, defaulting to Done, with optional Git-shared status and inferred source attribution.
- A bundled standalone CLI for local OpenAPI backends and portable `.relay` reports.

Python 3.11+ is required. This is a local development tool: only loopback hosts/clients are accepted. Request execution invokes your real application middleware, dependencies and handlers. Tests can change your development data. Multipart upload, OAuth browser flows, remote/shared deployment are outside v0.0.4. Opt into automatic team statuses with `install_relay(app, sync_status=True)` using the backend repository's existing Git remote. [Team setup](https://github.com/nibir-ai/relay/blob/main/docs/GIT.md) explains access and conflict handling.

## Setup and handoff tools in 0.0.4

Run `python -m relay_backend init --project ./backend` to preview a supported FastAPI integration. Add `--apply` to write an unambiguous edit; factories and multiple apps receive manual guidance. `python -m relay_backend doctor --target http://127.0.0.1:8000 --json` checks the local runtime, OpenAPI and native mount with sanitized output. See [setup documentation](https://github.com/nibir-ai/relay/blob/main/docs/SETUP.md).

Endpoints include local Notes & activity, retained unsaved edits and explicit contract-change explanations. Named request examples load only when applied. Git shares statuses, not notes, credentials or request traffic.

The PyPI distribution is **relay-backend**; the Python import is **relay_backend**. The former `relay_agent` root import remains compatible. `relay-agent` on PyPI is an unrelated package.

[Documentation](https://github.com/nibir-ai/relay/blob/main/docs/README.md) · [Source](https://github.com/nibir-ai/relay) · [Issues](https://github.com/nibir-ai/relay/issues)

Licensed under Apache-2.0. Bundled React, Lucide and JetBrains Mono assets retain their respective licenses; see THIRD_PARTY_NOTICES.md.

## Realtime team statuses in 0.0.5

Keep your native integration. Set `RELAY_TEAM_URL`, `RELAY_TEAM_PROJECT` and your private `RELAY_TEAM_TOKEN` on the backend, then restart. Python uses `pip install --upgrade "relay-backend[realtime]"`; Node includes its realtime client. A team administrator runs the optional shared service once using the same Python package. Existing Git statuses can be reviewed and imported from `/relay/` without modifying Git files. Local API testing remains usable during service outages.

[Team setup, upgrades and migration](https://github.com/nibir-ai/relay/blob/main/docs/REALTIME.md)
