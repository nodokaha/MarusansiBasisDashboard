# MarusansiBasisDashboard

A lightweight Rust/Axum dashboard for monitoring and managing a Basis Server,
with an AccountServ web face: sign-in, my page, user search and friends,
default-library upload, equivalence credential approvals, and Authentik
(OIDC) sign-in.

## Features

- Live server health monitor with player count, capacity, version, traffic counters, and timestamps.
- Admin panel for connected-player lookup, direct announcements, world loading/unloading, synchronized world switching, and broadcast announcements. **See the security note below: `/admin` has no visitor authentication.**
- AccountServ sign-in (`/login`) separated from upload (`/upload`): sign in once with an AccountServ account, then upload `.bee` bundles (avatar / world / prop) into the server's default library. The password never leaves the browser; it computes the AccountServ proof with WebCrypto. The session lasts 12 hours (bridge-side, HttpOnly cookie).
- My page (`/mypage`, sign-in required): account name, sign-in status, links to upload and approvals, user search by account name, and friend add/list/remove. Friends are stored on the AccountServ account.
- Equivalence credential approvals (`/approvals`): review, approve, or reject pending requests, manage Authentik account linking, and revoke issued credentials.
- Authentik sign-in (`/login/authentik`, OIDC authorization code + PKCE) alongside password sign-in. Disabled (503) until the `AUTHENTIK_*` variables are set. Verify the Authentik connection in your own deployment before relying on it.
- Public relay of the bridge's `/.well-known/jwks.json` and `/.well-known/basis-equivalence.json`.
- Japanese and English interface. The first visit follows the browser language; choose a language from the selector to save the preference in that browser.
- Player search, responsive tables, optional five-second auto-refresh, URL/delay validation, and visible request-error feedback.
- Docker image and Docker Compose deployment support.

The AccountServ-backed pages (`/login`, `/upload`, `/approvals`, Authentik
sign-in, `/.well-known/*`) need the AccountServ web bridge on the Basis
Server (see the Basis-AccountServ README). Without a reachable bridge they
fail closed: sign-in cannot complete and uploads are refused. In the
Marusankakusikaku deployment only the sankaku world runs AccountServ and the
bridge; the other worlds' dashboards show the pages but cannot sign anyone
in.

## Live Demo

https://maru-dash.marusankakusikakuonline.com/ (health monitor) and
https://sankaku-dash.marusankakusikakuonline.com/ (AccountServ pages enabled)

## Endpoints

- `/` — health dashboard
- `/api/health` — HTML health card
- `/api/health/json` — JSON health data
- `/admin` — administrative panel (**no visitor authentication**, see Security)
- `/login` — AccountServ sign-in (account name + password)
- `/logout` — end the web session
- `/mypage` — account, sign-in status, upload/approvals links, user search, friends (sign-in required)
- `/lang/ja`, `/lang/en` — switch the interface language and save it in a cookie
- `/upload` — default-library upload (sign-in required)
- `/approvals` — equivalence credential approvals and Authentik linking (sign-in required)
- `/login/authentik` — Authentik OIDC sign-in entry (503 until configured)
- `/.well-known/jwks.json`, `/.well-known/basis-equivalence.json` — equivalence credential public keys and metadata, relayed from the bridge

## Configuration

| Variable | Default | Purpose |
| --- | --- | --- |
| `PORT` | `4000` | Dashboard HTTP port |
| `HEALTH_HOST` | `localhost` | Basis health endpoint host |
| `HEALTH_PORT` | `10666` | Basis health endpoint port |
| `API_URL_BASE` | `http://localhost:10667` | Basis admin API base URL |
| `API_BEARER_TOKEN` | `default_token` | Bearer token for dashboard-to-Basis API requests. **Always set a real secret**: with the built-in default, anyone who knows the default can call the Basis admin API wherever it is reachable. |
| `BRIDGE_URL` | *(unset)* | AccountServ web bridge base URL (e.g. `http://basis:18080`). Required for sign-in, upload, approvals, and well-known relay. |
| `BRIDGE_SECRET` | *(unset)* | Shared secret sent to the bridge as `X-Bridge-Secret`. Must match the server's `ACCOUNTSERV_WEB_INTERNAL_SECRET`. |
| `ZIPLINE_URL` | *(unset)* | Zipline base URL used to store uploaded bundles. Required for upload. |
| `ZIPLINE_TOKEN` | *(unset)* | Zipline user token. Required for upload. |
| `UPLOAD_MAX_FILE_MB` | `100` | Maximum accepted `.bee` size in MiB |
| `SESSION_COOKIE_SECURE` | *(unset)* | Set to `true` behind HTTPS so the session cookie carries the `Secure` attribute |
| `AUTHENTIK_AUTHORIZE_URL` | *(unset)* | Authentik OIDC authorization endpoint. All four `AUTHENTIK_*` variables are required to enable Authentik sign-in. |
| `AUTHENTIK_TOKEN_URL` | *(unset)* | Authentik OIDC token endpoint |
| `AUTHENTIK_CLIENT_ID` | *(unset)* | OIDC client ID |
| `AUTHENTIK_CLIENT_SECRET` | *(unset)* | OIDC client secret |
| `DASHBOARD_PUBLIC_URL` | *(unset)* | Public base URL of this dashboard, used to build the OIDC redirect URI (`<base>/login/authentik/callback`), which must match the Authentik provider registration exactly |
| `RUST_LOG` | `info` | Rust tracing filter |

Wiring for the AccountServ pages: the Basis Server runs AccountServ with
its web bridge enabled on the private container network; this dashboard
holds `BRIDGE_URL`/`BRIDGE_SECRET`; uploads are relayed to Zipline
(`ZIPLINE_URL`/`ZIPLINE_TOKEN`) only after the bridge has authenticated the
account and issued a single-use ticket, so a failed sign-in leaves no file
in storage.

## Docker Compose

See [compose.yaml](./compose.yaml) for an example. The dashboard shares the Basis Server network namespace so it can reach the health and admin API ports on localhost. The example requires `API_BEARER_TOKEN` from the environment; never commit a real token.

```bash
API_BEARER_TOKEN='<a-long-random-secret>' docker compose up -d --build
docker compose logs -f marusansi-basis-dashboard
```

## Security

**`/admin` has no visitor authentication.** Anyone who can reach
the dashboard can open the admin panel and issue commands to the Basis
Server (announcements, world load/switch/clear). Do not expose the
dashboard to the public internet without an authentication layer and HTTPS
(for example, an authenticated reverse proxy or private VPN). `API_BEARER_TOKEN` only authenticates
dashboard-to-Basis API requests; it does **not** authenticate visitors, and
its built-in default (`default_token`) must always be overridden.

The AccountServ pages are separate: `/upload` and `/approvals` require a
live AccountServ web session, state-changing requests need the CSRF token
and a same-site Origin, and the bridge secret alone cannot mint sessions,
tickets, links, or equivalence credentials — a user proof or an existing
session is always required.

## Development

```bash
cargo test
cargo run
```

End-to-end coverage for the AccountServ pages (login/upload separation:
18 cases; equivalence credentials and Authentik stub: 35 cases) runs
against a stub Authentik. Verify a live Authentik connection,
real-browser operation, and in-server identified/role reflection in your
own deployment.
