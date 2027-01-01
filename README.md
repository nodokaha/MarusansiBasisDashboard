# MarusansiBasisDashboard

A lightweight Rust/Axum dashboard for monitoring and managing a Basis Server,
with an AccountServ web face: sign-in, my page, user search and friends with
online presence, world invites, notifications, profiles, blocking and
reporting, world list and events, default-library upload, equivalence
credential approvals, and Authentik (OIDC) sign-in.

## Features

- Live server health monitor with player count, capacity, version, traffic counters, and timestamps.
- Server Actions page (`/admin/permissions`, sign-in required): every signed-in user sees only the actions available to them. Members see library items and events: they can hide, republish, and delete the library items the server allows them to act on, and every signed-in user, members included, can create events, join or leave events, and delete events they created, and post an event announcement to X with an invite link. Moderators and admins also see reports, announcements, connected players (with a kick button), loaded worlds, suspensions, roles grouped by whole server and by world into admins, moderators, and members (members are checked with account search, up to 20 results, instead of listing every account), and the audit log. Admins also get role grants, MOTD changes, and world loading/unloading, synchronized world switching, and clearing worlds. The old `/admin` page is removed; `/admin` redirects to `/admin/permissions`.
- AccountServ sign-in (`/login`) separated from upload (`/upload`): sign in once with an AccountServ account, then upload `.bee` bundles (avatar / world / prop) into the server's default library. The password never leaves the browser; it computes the AccountServ proof with WebCrypto. The session lasts 12 hours (bridge-side, HttpOnly cookie).
- My page (`/mypage`, sign-in required): account name, sign-in status, links to upload and approvals, user search by account name, and friend add/list/remove. Friends are stored on the AccountServ account.
- Friend presence and invites: with `INVITE_WORLDS` set, the friend list shows which world each friend is in (or offline; a world whose player API cannot be reached is shown as status unknown, not offline). Create an invite link for a chosen world, addressed to a friend or open to anyone with the link; list invites you received (with the server address to copy) and invites you created, and revoke your invites. The invite link opens a public page (`/invite/<token>`) showing who invited you, the world, the server address with a copy button, the expiry, and how to join; an expired, revoked, or unknown link shows an explanation instead.
- Notifications on my page: unread count, per-notification and mark-all-as-read buttons.
- Profile on my page: edit your display name, bio, and avatar name, choose who can see it (public, friends only, or private), copy your shareable profile link (`/u/<account>`), and view a friend's profile from the friend list. The shared page shows the display name, bio, and avatar name, with an add-friend button (sign-in returns to the profile page) and invite-link creation for signed-in visitors.
- Blocking and reporting: block or report users from the friend list and search results, and review or undo your blocks on my page.
- World list on my page (with `INVITE_WORLDS` set): each world's server address and current player count, with address copy and invite-link creation. A world whose player API cannot be reached shows status unknown instead of a count.
- Events on my page: scheduled events with time, world, address, and attendees; join or leave an event, create an event for a world from `INVITE_WORLDS`, and delete events you created.
- Equivalence credential approvals (`/approvals`): review, approve, or reject pending requests, manage Authentik account linking, and end equivalence-credential sessions from the session list.
- Authentik sign-in (`/login/authentik`, OIDC authorization code + PKCE) alongside password sign-in. Disabled (503) until the `AUTHENTIK_*` variables are set. Verify the Authentik connection in your own deployment before relying on it.
- Public relay of the bridge's `/.well-known/jwks.json` and `/.well-known/basis-equivalence.json`.
- Japanese and English interface. The language follows the browser language automatically.
- Player search, responsive tables, optional five-second auto-refresh, URL/delay validation, and visible request-error feedback.
- Docker image and Docker Compose deployment support.
- Post to X: each event has a button that creates an invite link and opens a post with the event name, time, and link.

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
- `/admin` — redirects to `/admin/permissions`
- `/admin/permissions` — Server Actions page (sign-in required; only permitted actions are shown, role grants and world operations are admin only)
- `/api/admin/roles`, `/api/admin/roles/set` — role list and role grant/change (moderator or above to view, admin to change, CSRF)
- `/api/admin/reports`, `/api/admin/reports/resolve` — report list and mark resolved (moderator or above; resolve needs CSRF and a reason)
- `/api/admin/suspensions`, `/api/admin/suspensions/set`, `/api/admin/suspensions/remove` — suspension list, suspend, and remove (moderator or above; changes need CSRF and a reason)
- `/api/admin/audit` — audit log (moderator or above; moderators see their own actions)
- `/api/admin/players/kick` — kick a connected player by UUID (moderator or above; CSRF and a reason)
- `/api/admin/motd` — read (`GET`) and change (`POST`, CSRF and a reason; up to 256 characters, empty clears it) the world MOTD (admin only)
- `/api/library/items`, `/api/library/hide`, `/api/library/republish`, `/api/library/delete` — library items and hiding, republishing, or deleting an item (sign-in required; changes need CSRF and a reason. Each item carries `canHide`, `canRepublish`, and `canDelete` flags, and the page shows a button only where the flag allows it)
- `/api/me/roles` — your roles (sign-in required)
- `/login` — AccountServ sign-in (account name + password)
- `/logout` — end the web session
- `/mypage` — account, sign-in status, upload/approvals links, notifications, user search, friends with presence, invites, profile, blocks, world list, events (sign-in required)
- `/invite/<token>` — public invite page: inviter, world, server address, expiry, and how to join
- `/u/<account>` — shareable profile page, shown according to the owner's visibility setting
- `/api/friends/presence` — friend online presence per world (sign-in required)
- `/api/invites` — list your invites and invites for you (`GET`); create an invite (`POST`, CSRF)
- `/api/invites/revoke` — revoke one of your invites (`POST`, CSRF)
- `/api/notifications`, `/api/notifications/read` — notifications and mark-as-read (sign-in required; read needs CSRF)
- `/api/profile` — your profile or `?account=<name>` (`GET`); update your profile (`POST`, CSRF)
- `/api/blocks`, `/api/blocks/add`, `/api/blocks/remove` — blocked users (sign-in required; changes need CSRF)
- `/api/reports` — report a user with a reason (`POST`, CSRF)
- `/api/worlds/list` — worlds from `INVITE_WORLDS` with player counts (sign-in required)
- `/api/events`, `/api/events/delete`, `/api/events/rsvp` — events, deletion, and join/leave (sign-in required; changes need CSRF)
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
| `DASHBOARD_PUBLIC_URL` | *(unset)* | Public base URL of this dashboard, used to build the OIDC redirect URI (`<base>/login/authentik/callback`), which must match the Authentik provider registration exactly, and invite links (`<base>/invite/<token>`). Without it, invite links are built from the request `Host` header. |
| `INVITE_WORLDS` | *(unset)* | JSON array of worlds offered for presence, invites, the world list, and events, e.g. `[{"slug":"sankaku","name":"Sankaku","address":"host.example:4297","apiBase":"http://basis:10677","apiKey":"<secret>"}]`. `address` is the server address shown to invitees; `apiBase`/`apiKey` are used server-side only to read `{apiBase}/api/players` with a Bearer token and are never sent to the browser. When unset or invalid, the invite and world-list UI is hidden and presence, invite creation, world list, and event creation return 503. |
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

The Server Actions page requires a live AccountServ web session and shows
only the actions the signed-in user's role allows. Its moderation APIs
require a moderator or admin role. Kicking a player requires a moderator or admin role. Role grants, MOTD
changes, and world operations (load, switch, clear, unload) require an
admin role. State-changing requests
need the CSRF token and a same-site Origin. The bridge decides the final
permission for every action and returns 403 when permission is insufficient;
the dashboard shows that as an insufficient-permission message.
`API_BEARER_TOKEN` authenticates dashboard-to-Basis API requests and its
built-in default (`default_token`) must always be overridden. Serve the
dashboard over HTTPS.

The AccountServ pages are separate: `/upload` and `/approvals` require a
live AccountServ web session, state-changing requests need the CSRF token
and a same-site Origin, and the bridge secret alone cannot mint sessions,
tickets, links, or equivalence credentials — a user proof or an existing
session is always required.

Invite links are bearer links: anyone who opens `/invite/<token>` sees the
inviter, world, and server address until the invite expires or is revoked.
Share them only with the people you mean to invite. The `apiKey` values in
`INVITE_WORLDS` stay on the server; the browser only receives account
names, online state, world names, and addresses.

## Development

```bash
cargo test
cargo run
```

The Server Actions page uses these bridge endpoints, all
`POST` with the `X-Bridge-Secret` header. `actor` is the signed-in account.
`scope` is `*` for the whole server or a world slug. `role` is `admin`,
`moderator`, or `member`.

- `/internal/roles/get` — `{account}` returns `{global, worlds}` where `worlds` maps a world slug to a role
- `/internal/roles/list` — `{actor}`
- `/internal/roles/set` — `{actor, target, scope, role, reason}`
- `/internal/reports/list` — `{actor}`; `/internal/reports/resolve` — `{actor, id, reason}`
- `/internal/audit/list` — `{actor}`
- `/internal/suspensions/list` — `{actor}`; `/internal/suspensions/set` — `{actor, target, scope, hours, reason}` where `hours` is `1`, `24`, `168`, `720`, or `null` for no expiry; `/internal/suspensions/remove` — `{actor, target, scope, reason}`
- `/internal/library/list` — `{actor}` returns `{items: [{id, name, owner, mode, hidden, canHide, canRepublish, canDelete}]}`
- `/internal/library/hide` — `{actor, id, reason}` hides the item and records the reason in the audit log
- `/internal/library/republish` — `{actor, id, reason}` republishes a hidden item
- `/internal/library/delete` — `{actor, id, reason}` deletes the item
- `/internal/players/kick` — `{actor, uuid, reason}` kicks the connected player with that UUID
- `/internal/motd/get` — `{actor}` returns `{motd}`; `/internal/motd/set` — `{actor, motd, reason}` changes the world MOTD

Announcements from the page use the Basis admin API (`/api/announce`).
