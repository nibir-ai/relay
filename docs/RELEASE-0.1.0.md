# Relay 0.1.0 beta

Relay 0.1.0 is the first beta after 0.0.5. It carries forward the repeatable testing and reviewed exports originally planned for 0.0.6. The [backend acceptance checklist](RELEASE-0.0.6.md) still applies to the beta. The Windows release uses the separate `desktop/v0.1.0` tag.

The native Windows workspace uses Rust and Rune. It sends standalone HTTP and HTTPS requests with explicit methods, parameters, headers, bodies and per-tab Bearer, Basic or header-based API key authentication. It has a request rail, method and theme dropdowns, a wide response pane and session-only result summaries. It imports literal HTTP request methods and URLs from Postman Collection v2 into editable drafts for review. It requires no account or service.

The Windows release checklist applies to the Rust and Rune build in `apps/desktop-native`. The renderer, IPC and Chromium checks in the [Windows roadmap](WINDOWS.md) document the separate Electron alpha preview.

- [x] Complete the backend checks on candidate Python and Node artifacts. Verify fresh installs, 0.0.5 upgrades, framework compatibility, auth isolation, request execution, response inspection and both reviewed exports in the browser.
- [ ] Complete the Windows checks on the exact candidate. Verify clean install, launch, upgrade, uninstall, request and auth workflows, failure and cancellation, storage, both exports, all themes, keyboard access and supported display scaling.
- [x] Review backend licensing, provenance, dependency audits and shipping artifacts.
- [ ] Verify Windows dependency and font licensing and provenance, audit the candidate and inspect shipping artifacts for private files.
- [x] Publish the backend release and verify fresh public PyPI and npm installations.
- [ ] Publish Windows after its gates pass and verify the public download.

The Windows preview has local collections, environments and optional Windows-protected auth profiles. Reviewed desktop exports and broader Postman import remain on the [Windows roadmap](WINDOWS.md).

## Backend release files

The [GitHub prerelease](https://github.com/nibir-ai/relay/releases/tag/v0.1.0) contains the accepted wheel, source archive, npm tarball and checksum manifest. See the [release verification](VERIFICATION.md#published-backend-010-beta) for the exact checks.

The Python 3.12 and Node 24 compatibility jobs produce the candidate wheel, source archive and npm tarball. Complete the backend acceptance checks against those exact files from the accepted source tree. Attach those files and their SHA256SUMS manifest to the draft GitHub release. Verify the uploaded digests before publishing.

The GitHub release v0.1.0 starts PyPI publication. The npm-v0.1.0 tag at the same commit starts npm publication. Both workflows verify the checksums of the accepted files before uploading them. The desktop release uses its own tag and acceptance checks.
