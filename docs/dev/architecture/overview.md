# Agro Architecture Overview

Agro is an open-source, self-hosted music synchronization daemon, social graph, and web dashboard written in Rust.

## 1. Directory Structure

One folder per module, with a file of the same name beside it that says what the module is for.
`src/main.rs` declares them in the same groups as this table.

| Group | Modules in `src/` | What it is |
| --- | --- | --- |
| Speaks | `schema/`, `ws/`, `routes`, `graphql_http`, `openapi`, `app_schema` | GraphQL (one file per subject), the `/ws/sync` WebSocket, the REST router and its document |
| Stores | `db/`, `library/`, `storage`, `snapshots/` | SQLite (one `impl Db` block per subject), music files, and copies of the database before a migration and once a day |
| Who is asking | `auth`, `login/`, `oidc/`, `kolbxyz/`, `totp/`, `credentials`, `passphrase`, `sealing`, `secret_key_file`, `trust`, `pending`, `rate_limit`, `security_headers`, `setup_status` | Signing in, device tokens, second factors, limits |
| Music | `norm`, `edit/`, `importer/`, `relay/`, `offers`, `cover_lookup` | Recognising a recording (mirrors Wanda's `TrackDeduplicator`), editing its tags, moving it between devices |
| Listening | `stats/`, `jam/`, `blend/`, `playlists/`, `listen/`, `share`, `popular` | Statistics, listening together, who may open or change a playlist, public links |
| Sealed copies | `vault_http` | A phone's backups, which the server keeps and cannot read |
| Running | `audit`, `command`, `embedded_dashboard`, `features`, `lock`, `plugins`, `proxy/`, `sweeper` | What an operator turns, reads and is told |
| Promises | `*_boundary_tests`, `*_contract_tests`, `feature_toggle_tests`, `layer_tests`, `property_tests` | What the server must never let through, tested through the API it serves |

`dashboard/` is the React and Vite dashboard, embedded in the binary by `rust-embed`.

A subject has the same name in each layer. Jams, for instance, are `schema::jam` (what clients ask
for), `jam` (the rules) and `db::jam` (the rows). The API calls the rules and the database, and never
the other way round: `src/layer_tests.rs` refuses a `db`, `jam`, `blend` or `playlists` file that
reaches into `schema`, and a `db_*` or `schema_*` file beside the folder it belongs in.

## 2. What Is Synced

| What | From, to | When | Can the server read it? |
| --- | --- | --- | --- |
| Name, look, language, friends | the kolbxyz account, to this server | within 30 seconds | yes |
| Plays, playlists, library index | each device, to the account's others | when a device reports or asks | yes |
| Now playing | a device, to its account's others and to the friends its owner chose | at once, over `/ws/sync` | no, once the account has a vault PIN |
| Handoff | one device, to another of the account | at once, over `/ws/sync` | no, once the account has a vault PIN |
| App backups and settings | a phone, to the vault | when the phone sends one | no |
| Music files | a device, to the library or to another device | when uploaded or asked for | yes, while they pass or are archived |

## 3. Core Architectural Invariants

- **Dashboard Embedded via `rust-embed`**: The web dashboard is built into static assets and embedded directly into the Rust binary. A fresh workspace requires `npm --prefix dashboard ci && npm --prefix dashboard run build` before `cargo build`.
- **The Dashboard Is Sent Once**: Files under `assets/` carry a hash in their name and are kept by the browser for good; everything else is asked about again and answered `304` when it has not changed. Text is sent compressed. See `src/embedded_dashboard.rs`.
- **Privacy by Default**: Every social feature defaults to disabled (`off`).
- **Realtime Synchronization**: WebSockets (`/ws/sync`) push cross-device playback handoff, peer presence, synchronized listening jams, and inbox notifications.
- **A Query Is Compiled Once**: Code in `db/` runs its SQL through `prepare_cached`, or `execute_cached` and `query_row_cached` from `src/db/cached.rs`, so that a connection keeps the compiled statement. A name compared with `COLLATE NOCASE` needs an index with that collation, and SQLite uses none across an `OR` of two such comparisons. `src/db/tests/query_cost.rs` checks both.
