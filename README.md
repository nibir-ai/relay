<picture>

  <source media="(prefers-color-scheme: dark)" srcset="apps/web/public/brand/relay-logo.svg" />
  <img src="apps/web/public/brand/relay-logo-light.svg" width="210" height="60" alt="Relay" />
</picture>

[API testing workflow](docs/API-TESTING.md) covers discovery, authorization, requests, responses and exports.

Relay is a **free, open-source API testing workspace** for FastAPI, Express and Fastify. Test your API where it runs: Relay adds a workspace at **`/relay`** on your backend, with generated OpenAPI endpoints, explicit authorization, readable responses and manual endpoint statuses.

Looking for a [Swagger UI alternative](https://relay-backend.pages.dev/swagger-ui-alternative/) or a [free Postman alternative for local APIs](https://relay-backend.pages.dev/postman-alternative/)? Compare the supported workflows and limits, or follow the [FastAPI API testing walkthrough](https://relay-backend.pages.dev/fastapi-api-testing/).

[![npm](https://img.shields.io/npm/v/relay-backend?label=npm&color=5442c8)](https://www.npmjs.com/package/relay-backend)
[![PyPI](https://img.shields.io/pypi/v/relay-backend?label=PyPI&color=8ccf7e)](https://pypi.org/project/relay-backend/)
[![Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-e5c76b)](LICENSE)

[**Documentation ↗**](https://relay-backend.pages.dev/) · [Repository docs](docs/README.md) · [FastAPI](#add-relay-to-fastapi) · [Node](#add-relay-to-node) · [Roadmap](#release-roadmap)

[![Open the Relay documentation — integration guides, API testing, and team workflows](docs/assets/relay-documentation.svg)](https://relay-backend.pages.dev/)

## Choose your backend

| Backend | Install | Native integration |
| --- | --- | --- |
| FastAPI / Python 3.11+ | `pip install relay-backend` | `install_relay(app)` |
| Express / JavaScript or TypeScript | `npm install relay-backend` | `app.use(relay())` with existing OpenAPI |
| Fastify / JavaScript or TypeScript | `npm install relay-backend` | `app.register(relayFastify)` with a schema generator |

Both distributions include the UI, fonts and branding. **No repository clone, frontend build or CDN.** Node 22.13+ is required.

## Add Relay to FastAPI

![Install Relay, mount it on your FastAPI app, and open /relay on the existing backend port.](docs/assets/fastapi-quickstart.png)

### 1. Install

In your backend's Python environment (Python 3.11+):

```sh
python -m pip install relay-backend
```

A fresh installation gets the latest stable release. To update an existing installation:

```sh
python -m pip install --upgrade relay-backend
```

Restart the backend after upgrading. The browser title uses your application's name: `FastAPI(title="Ludo Portal")` becomes `Relay - Ludo Portal`. Any application's title works.

### 2. Add two lines

In the file where you create `app = FastAPI()`:

```python
from relay_backend import install_relay
install_relay(app)
```

### 3. Open `/relay`

Restart your backend with its usual command. Open `/relay` on that backend's port. For example, a backend at `http://localhost:8000` gets Relay at `http://localhost:8000/relay`.

That's the setup. Relay includes the UI, fonts and assets, discovers your APIs from OpenAPI, and executes through your app's middleware and dependencies.

<details>
<summary>Optional settings and integration details</summary>

Use your development setting to control installation:

```python
install_relay(app, enabled=settings.DEBUG)
```

Install before wrapping FastAPI with Socket.IO. Application factories, custom OpenAPI generators, lifespan and proxy prefixes are covered in the [FastAPI integration guide](docs/FASTAPI.md). Alternatively, install the wheel attached to the [v0.1.0 release](https://github.com/nibir-ai/relay/releases/tag/v0.1.0).

The distribution name is **relay-backend**. The import is **relay_backend** and the CLI is **relay**. Existing `from relay_agent import install_relay` integrations remain compatible. The `relay-agent` project on PyPI is unrelated.

</details>

## Add Relay to Node

![Relay for Node: install relay-backend, connect Express or Fastify to /relay, then execute an API and inspect its response.](docs/assets/node-quickstart.png)

```sh
npm install relay-backend
```

For **Express** with an existing `/openapi.json` route, add before your body parsers:

```js
import { relay } from 'relay-backend';
app.use(relay());
```

For **Fastify** with `@fastify/swagger` registered:

```js
import { relayFastify } from 'relay-backend';
await app.register(relayFastify);
```

Restart the backend and open `/relay` on its existing port. CommonJS, ES modules and TypeScript work with the same package. If your schema generator exposes a document instead of `/openapi.json`, pass it as `openapi`. Relay reads generated OpenAPI; it cannot infer undocumented request types.

[Full Node setup](docs/NODE.md) covers schema generators, development flags, lifecycle and Node HTTP. For a separate tester, use `npx relay-backend --target http://127.0.0.1:3000`.

## Realtime team statuses

Keep the existing integration. Python users add `python -m pip install --upgrade "relay-backend[realtime]"`; Node users run `npm install relay-backend@latest`. Set `RELAY_TEAM_URL`, `RELAY_TEAM_PROJECT` and your private `RELAY_TEAM_TOKEN`, then restart the backend. Statuses and verified updater names appear in the same `/relay/` page. API testing stays local and works during a service outage.

One administrator runs the optional shared service using the same Python package. Existing Git statuses have a reviewed, create-only import in `/relay/`. See the [illustrated team setup and upgrade guide](docs/REALTIME.md).

## What Relay includes

- Inline APIs grouped by OpenAPI tags, method colors, search and editable request inputs. Endpoint definitions remain code-generated.
- Shared or per-endpoint authorization with explicit Authorize actions; advanced bearer, Basic and header API key settings.
- Request execution, response inspection, copy controls, response focus, optional line wrapping and code snippets.
- Manual statuses defaulting to Done, Git-shared status updates and native FastAPI handler attribution.
- Everblush, One Dark, Gruvbox, Nord and a light theme with Relay branding.
- Per-endpoint `.relay` browser reports and structured JSON exports, plus a local report opener and Windows file association.
- A standalone CLI for loopback OpenAPI backends.

Relay 0.1.0 is the first public beta for local development. Multipart uploads, OAuth browser flows, YAML/external references and public hosting are outside its scope. A successful request does not automatically change status. Optional realtime team statuses use one shared service and three backend environment variables. Existing Git sharing remains supported. See [team setup and upgrades](docs/REALTIME.md).

Tokens and drafts stay in browser session memory. Explicit exports include request bodies, parameters and captured responses, which may contain secrets; inspect them before sharing. See the [export format and handling guide](docs/EXPORTS.md).

## Release roadmap

| Version | Status / target | Focus |
| --- | --- | --- |
| **0.0.3** | Published on PyPI and npm | Native backend testing, auth, reports and opt-in Git status sharing. |
| **0.0.4** | Published on PyPI and GitHub · 12 October 2026 | Guided setup, diagnostics, local handoff notes, contract-change explanations and reliable refresh. |
| **0.0.5** | Published on PyPI and npm · 27 October 2026 | Authenticated realtime team statuses through an optional shared service. |
| **0.1.0** | [Backend beta](https://github.com/nibir-ai/relay/releases/tag/v0.1.0) · 3 December 2026 | Repeatable backend testing and reviewed exports. Windows follows a separate release track. |

### 0.1.2 web/backend candidate

The endpoint board and navigation run in Rust compiled to WebAssembly and ship inside the Python and Node packages. New sessions open in Midnight Glass. Method filters use the same colors as their endpoint cards, and keyboard focus follows the field edge in all six themes.

### 0.1.1 workbench upgrade

The 0.1.1 web release puts the endpoint catalog beside a dedicated inspector. Select an operation to read its parameters and documented responses, send a request or bookmark its reference. The light Cobalt Glass theme is the default for new sessions. Existing browser theme choices are retained. FastAPI applications can [open Relay from /docs](docs/FASTAPI.md#use-relay-at-docs-in-011).

On the development branch, the web overview offers board and list views of the discovered endpoints. Open a card to inspect its contract and prepare a request. In the native desktop preview, **Collections** opens a board of local drafts grouped by collection. Selecting a draft returns to its editor. New sessions on this branch use Midnight Glass. Both workspaces use the [plug-and-cable identity](docs/BRAND.md). The browser catalog and navigation run in Rust compiled to WebAssembly. The request editor, authentication and report review still use React. Packaged installations include the compiled frontend.

To build the web UI from source, install the Rust WebAssembly target with `rustup target add wasm32-unknown-unknown` and the matching bindings tool with `cargo install wasm-bindgen-cli --version 0.2.130 --locked`. Then run `pnpm install --frozen-lockfile` and `pnpm --dir apps/web build`.

The Relay mark depicts two plugs connected by a cable in the shape of an R. The web and desktop workspaces share this identity.

The Rust desktop preview adds an expandable response pane and places the collection environment next to the theme selector. Windows, Debian, Fedora and Arch are desktop release targets. Installer lifecycle checks, secure Linux persistence, reviewed desktop exports and protocol coverage remain open. PyPI and npm distribute the 0.1.1 web/backend beta.

### 0.1.0: first beta

Relay moves from the 0.0.x alpha series to 0.1.0 beta. The Windows beta workspace uses Rust and [Rune](https://github.com/anomalyco/rune) to send standalone requests without an account or a backend integration. Native FastAPI and Node integrations keep discovering endpoint definitions from backend code.

- [ ] Verify the native workspace, request tabs, method and theme dropdowns, parameters, headers, body, per-tab auth, cancellation and response inspection in the Windows distribution.
- [ ] Verify Postman v2 collection import. This first importer opens editable method and URL drafts for review. Parameters, headers, bodies, scripts and credentials require separate handling.
- [x] Add standalone Windows auth profiles with separate per-tab selection and optional Windows-protected storage.
- [ ] Verify clean Windows installation, upgrade and uninstall, keyboard access, display scaling, local storage boundaries and reviewed exports before distributing an installer.

- [x] Add bounded, session-only request history with explicit restore and clear actions; never replay automatically or persist credentials.
- [x] Add lightweight response checks for expected HTTP status, JSON field existence/equality and optional response-time limits; keep results separate from manual endpoint status.
- [x] Preview both export formats and support reviewed redaction of credentials and selected request/response fields.
- [x] Extend Python/Node diagnostics for realtime configuration, project access and connectivity without exposing tokens or changing setup.
- [x] Bound team-service REST inputs before JSON parsing, with streamed-body rejection and installed-wheel verification.
- [x] Patch audited Node framework test dependency chains and verify clean installed consumers.
- [x] Verify upgrades from public 0.0.5, native FastAPI/Express/Fastify/Node HTTP consumers, auth isolation, both exports, offline testing, themes and narrow layouts before publication.

See the [0.1.0 release gates](docs/RELEASE-0.1.0.md) and the [Windows roadmap](docs/WINDOWS.md). The beta absorbs the planned 0.0.6 work. Check off each item after its acceptance checks pass.

### 0.0.4 — easier setup and clearer handoffs

- [x] Add guided `init` commands for backend detection and reviewable integration setup.
- [x] Add `doctor` commands for actionable setup and Git configuration diagnostics.
- [x] Expose local endpoint notes and recent status/contract activity.
- [x] Explain contract changes and improve schema/Git sync feedback and recovery.
- [x] Refine request examples and accessible validation feedback.
- [x] Pass clean Python and Node package consumer checks, including current and minimum Python dependencies.
- [x] Pass the public Python 3.11–3.13 and Node 22.13/24/26 compatibility matrices.
- [x] Complete browser interaction checks across all five themes and desktop/mobile widths.

Python 0.0.4 is published on PyPI, with wheel, source and Node 0.0.4 tarball assets on [GitHub](https://github.com/nibir-ai/relay/releases/tag/v0.0.4). npm skipped 0.0.4 and next published 0.0.5. The 0.0.4 tarball remains available as a historical artifact. See [guided setup and diagnostics](docs/SETUP.md), the [v0.0.4 plan](docs/RELEASE-0.0.4.md) and [verification notes](docs/VERIFICATION.md).

### 0.0.5 — realtime team statuses

Published on **27 October 2026**. Developers using separate local backends see manual endpoint statuses and verified updater identity without a Git status branch.

- [x] Provide an optional shared status service with a documented self-hosted setup.
- [x] Authenticate developers and enforce project membership/read-write permissions.
- [x] Persist status, contract fingerprint, updater and timestamp across service restarts.
The [bundled shared service](apps/team-service/README.md) provides authenticated snapshots, durable revision-checked writes and project-scoped Socket.IO notifications. Published Python and Node integrations connect with three backend environment variables.

- [x] Verify authenticated Socket.IO transport with independent Python and Node clients.
- [x] Deliver live updates to both Python and Node integrations with explicit acknowledgements.
- [x] Reject stale revisions, resolve concurrent edits clearly and recover missed updates after reconnect.
- [x] Show connection/offline/conflict states and keep local API testing usable during service outages.
- [x] Make local, Git and realtime modes explicit; provide a reviewed migration path for existing Git statuses.
- [x] Verify two independent developer environments, unauthorized access, project isolation, restart recovery and clean package upgrades.

Only status metadata goes to the shared service. API requests, credentials, local notes, drafts and captured responses stay local. Realtime is opt-in; existing local and Git workflows remain available. See [team setup, migration and upgrades](docs/REALTIME.md).

### Next backend beta

- [x] Keep realtime status validation aligned across Python and Node. Verify that Unicode member names survive live updates, cached restarts and reconnects.
- [x] Guide manual setup for simple FastAPI factories after identifying the source file and returned app.

### Later candidates

Multipart/file uploads, richer schema inputs, named auth profiles, saved collections, environments and CI collection runs need separate scope and verification. Hosted collaboration, repository-provider sign-in and additional service deployment models remain future work.

<details>
<summary>Completed release milestones</summary>

## Roadmap: v0.0.2

- [x] Ship the refined Relay branding consistently across the tester, reports and documentation.
- [x] Harden request testing for nested bodies, optional fields, arrays, path/query parameters, validation errors and empty responses.
- [x] Clarify effective authentication and keep shared and endpoint credentials independent, with quick switching.
- [x] Improve large-response inspection, truncation feedback and accurate copying and exports.
- [x] Verify seamless FastAPI integration with routers, application factories and Socket.IO; provide a small runnable example.
- [x] Finish illustrated setup guides, the package README and troubleshooting documentation.

Release gate: fresh package installation, endpoint discovery, authentication, execution, response inspection and both export formats verified without frontend tooling. See [verification notes](docs/VERIFICATION.md). Additional frameworks, cloud collaboration and premium tools remain outside this release.

## Roadmap: v0.0.3

- [x] Use `pip install relay-backend` for the latest fresh installation and document upgrades.
- [x] Make `relay_backend` the public Python import while preserving existing integrations.
- [x] Display `Relay - <app name>` automatically from each application's OpenAPI title.
- [x] Verify bundled branding and asset refresh from a clean published-package installation.
- [x] Remove unused artwork and private development metadata from public source and packages.
- [x] Add opt-in automatic team status sync without manual Git commands or changing working files.
- [x] Migrate the Ludo backend to the tested published package and verify its native integration.
- [x] Pass package, frontend, Python, cross-environment sync and release checks before publication.

### Node package: v0.0.3

- [x] Native Express middleware, Fastify plugin and Node HTTP integration.
- [x] Bundle the UI without Python, a consumer build or a repository clone.
- [x] Support CommonJS, ES modules and TypeScript declarations.
- [x] Verify API execution, authentication, response limits and status persistence.
- [x] Verify automatic status sharing between independent Git peers.
- [x] Verify the tarball in clean consumer installations and CI on supported Node versions.
- [x] Publish the verified npm package and check a fresh registry installation.

</details>

## Documentation

Start with the [documentation index](docs/README.md).
The [documentation website](https://relay-backend.pages.dev/) includes local search across guides and reference sections. Search terms stay in your browser.

- [FastAPI setup and configuration](docs/FASTAPI.md)
- [JavaScript and TypeScript backends](docs/NODE.md)
- [Testing requests, authentication and responses](docs/TESTING.md)
- [Git status and source attribution](docs/GIT.md)
- [Exports and opening `.relay` files](docs/EXPORTS.md)
- [Troubleshooting](docs/TROUBLESHOOTING.md)
- [Security reporting and automated checks](SECURITY.md)
- [Contributing and verification](docs/CONTRIBUTING.md)
- [Release and registry publishing](docs/RELEASING.md)
- [Brand identity](docs/BRAND.md)

## License

Relay is [Apache-2.0](LICENSE). Bundled frontend dependencies and font licenses are included in [third-party notices](THIRD_PARTY_NOTICES.md).
