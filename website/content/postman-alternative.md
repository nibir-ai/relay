# A free Postman alternative for local backend APIs

Relay is a free, open-source Postman alternative for a specific workflow: testing your own local REST API from its generated OpenAPI contract. Instead of maintaining a separate request collection, install `relay-backend` and open a testing workspace at `/relay/` on the backend's existing localhost port.

The local workspace needs no Relay cloud account or subscription. Relay is Apache-2.0 licensed. Optional team collaboration requires separate configuration; a self-hosted service still has hosting costs.

## Should you use Relay or Postman?

| Your workflow | Fit |
| --- | --- |
| Test a local FastAPI, Express or Fastify app from generated OpenAPI | Relay is designed for this |
| Keep user/admin authentication overrides beside endpoints | Relay supports shared and per-endpoint auth |
| Share one captured response and request | Relay exports `.relay` and JSON reports |
| Work with standalone HTTP or HTTPS requests | The [Windows x64 beta](../guides/windows/) supports this in development |
| Bring existing Postman collections | The Windows beta opens supported Collection v2 method and URL pairs as session drafts |
| Depend on collection runners, pre-request scripts or broad protocol support | Use a client that supports these workflows |
| Need public interactive documentation | Consider a documentation tool; Relay's workspace is for local development |

Postman offers desktop and web applications. Its web workflow can use agents for local requests. See [Postman's official installation and agent documentation](https://learning.postman.com/docs/getting-started/installation/install-app/) for current options. This page does not claim that Postman always requires payment or that Relay implements every Postman feature.

## Start testing without recreating a collection

For FastAPI, install the Python package in the application's environment:

```sh
python -m pip install relay-backend
```

Then mount the workspace after constructing `app`:

```python
from relay_backend import install_relay
install_relay(app)
```

Restart your backend, open `/relay/` on its port, select a generated endpoint, enter the request inputs and execute. For JavaScript or TypeScript, use `npm install relay-backend` and follow the [Express and Fastify integration guide](../guides/node/).

## Test from a generated API contract

To evaluate the published backend workspace on an existing project:

1. Make sure the backend generates an accurate OpenAPI document, including request bodies and parameters.
2. Mount Relay using the appropriate framework adapter.
3. Find an endpoint using its method, path, summary or OpenAPI tag.
4. Enter a shared bearer token or choose an endpoint-specific authentication mode.
5. Execute a development request, inspect its response and export a report if needed.

This workflow uses your code-generated API contract as the source of truth.

## Try the Windows beta from source

The [Windows development build](../guides/windows/) opens supported Postman Collection v2 methods and literal HTTP or HTTPS URLs as editable drafts. Review each draft and configure its authentication before sending. Ctrl+Enter sends the current request. Use the arrow keys, Home, and End to navigate the request list. Auth settings apply to the selected draft for the session. Installer verification is still in progress.

## Local data and sharing

The UI and assets ship with the package. Authentication tokens and drafts remain in browser session memory and clear on reload. Exports can contain request bodies, parameters and captured responses, so review them before sharing. Native execution calls real application handlers and can change development data.

Endpoint statuses record manual progress. The published **0.1 backend beta series**, available on [PyPI](https://pypi.org/project/relay-backend/) and [npm](https://www.npmjs.com/package/relay-backend), includes recent request history, checks against captured responses, and reviewed exports with redaction. See the [backend release notes](../guides/release-0.1.0/) for scope and [release history](https://github.com/nibir-ai/relay/releases) for the latest patch. The standalone Windows client remains in development on its own release track.

## Next steps

[Try a complete FastAPI request](../fastapi-api-testing/) · [Understand offline testing](../offline-api-testing/) · [Read the export guide](../guides/exports/) · [View the source](https://github.com/nibir-ai/relay)
