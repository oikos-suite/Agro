# Security

Agro is a sync daemon that holds a listening history, a social graph, and the credentials to a
music library. This document is what the code assumes about attackers, what it defends, and what it
deliberately does not.

## Reporting a vulnerability

Email **security@kolbxyz.xyz** with `SECURITY` in the subject. Please include what you did, what
happened, and what you expected. There is no bounty; there is a fast reply and credit in the
changelog if you want it.

Do not open a public issue for anything that would let someone else reach an account that is not
theirs.

## Supported versions

`main` is the only supported branch. Agro is self-hosted and unreleased; run the current commit.

## The threat model

Agro assumes:

- **The network is hostile.** The server speaks plain HTTP and expects a reverse proxy to terminate
  TLS. On a public bind without one, every device token is readable in transit.
- **The database file is exfiltratable.** Backups get copied, disks get resold. Nothing in
  `agro_data.db`, or in the [copies the server keeps of it](#copies-of-the-database), may be a usable
  credential on its own.
- **Any authenticated account may be hostile.** A member is not trusted with anything belonging to
  another member. This is what `src/guest_boundary_tests.rs` and `src/social_boundary_tests.rs`
  exist to hold — they are the security contract, more than any prose here.
- **The dashboard's origin may be attacked.** The token lives in `localStorage`, so a script running
  on this origin has it.

Agro does **not** defend against an attacker who already has the server's environment — that
includes `AGRO_SECRET_KEY` — or root on the host. Someone with both the database and the environment
has everything.

## What the credentials are

| Credential | Stored as | Notes |
|---|---|---|
| Account passphrase | Argon2id hash | Generated, not chosen. Shown once. |
| Device token | SHA-256 hash + 8-char clear prefix | The prefix is an index, not a secret. |
| TOTP secret | AES-256-GCM under `AGRO_SECRET_KEY` | The server must be able to read it to verify a code. |
| Recovery codes | SHA-256 | Generated and high-entropy, so no dictionary applies. |
| Vault key | **Not stored.** Only a client-sealed blob | The server cannot open it. See below. |
| Setup token | In memory only | Minted for an empty database, printed once, burned on use. |

Passphrases use Argon2id because a human-memorable secret has little entropy and the only defence is
making each guess expensive. Tokens use SHA-256 because 256 bits from the OS CSPRNG has no
dictionary to run against it, and this runs on **every** authenticated request — a memory-hard hash
there is a denial of service the server performs on itself.

## Why device tokens "bypass" two-factor authentication

This looks like a bug and is not.

A device token is issued *after* every factor has been satisfied. It is the outcome of
authentication, not a way around it — the same shape as an app password. Wanda and Wander hold one
each and never see a passphrase or a TOTP code again, which is the point: a sync daemon cannot
prompt for a code at 3am.

What makes this safe is that the tokens are **revocable and scoped**, and that anything which
invalidates the passphrase invalidates them too:

- Enrolling a second factor revokes every other token on the account.
- Changing the passphrase revokes every token, including the caller's.
- Disabling the second factor requires a current code.
- Tokens expire after `AGRO_TOKEN_IDLE_DAYS` (default 180) without use.

Without that revocation, enrolling 2FA would change nothing for an attacker who already traded a
leaked passphrase for a token. That is the property to preserve if this code is changed.

A request proves its token every time; an open WebSocket proved it once. So every socket checks the
token that opened it again: immediately after a suspension, a deletion, a sign-out, a passphrase
change or a second factor being enrolled, and every 30 seconds in any case. Code that takes access
away should call `WsHub::recheck_credentials`, and is caught within 30 seconds if it does not.

## What one account can use

A member may be hostile, and some of what Agro does for a member costs the operator bandwidth, disk
or reputation. Each is bounded per account:

| What | Bound |
|---|---|
| Audio relay | `AGRO_RELAY_DAILY_GB` a day (default 20), spent by whoever asks for the bytes. `AGRO_NEW_RELAY_DAILY_GB` (default 1) for somebody who came through kolbxyz by themselves, until an administrator lifts it. |
| Privacy proxy | 300 lookups per five minutes, 60 for such a newcomer; 5 MB and 30 seconds per answer. |
| Privacy proxy cache | 16 MB an hour per account, 128 MB in total, a day at most. |
| Public links | 20 for such a newcomer. |
| Storage | The account's quota. |

The privacy proxy only reaches the hosts in `ALLOWED_PROXY_DOMAINS`, and that is checked at every
redirect. It names the headers it passes in each direction rather than the ones it removes, so a new
kind of identifying header does not go through by default.

## The settings vault is zero-knowledge

The client generates a 32-byte key, seals it under Argon2id(passphrase), and sends only the sealed
blob and its salt. The server stores `vault_salt` and `vault_key_wrapped` and **cannot unwrap
either** — it holds a hash of the passphrase, not the passphrase.

The envelope is handed out at exactly one moment: the `/api/v1/login` response, because that is the
only instant the client holds the passphrase. A device paired by QR never receives it.

People who come through SSO or kolbxyz have no passphrase, so they seal the same key under a separate
**vault PIN** the user sets once. The server never learns that either. `db/identity.rs`'s
`the_server_stores_nothing_that_unwraps_the_vault` is the test that pins this.

## What is playing is sealed too

The vault key derives per-purpose subkeys (HKDF-SHA256, contexts `agro/v1/settings`,
`agro/v1/presence`, `agro/v1/p2p-relay`), and a client holding one seals its now-playing metadata
before sending it. `handoff_state.track_title` and `artist_name` then carry a placeholder and the
real values live in `encrypted_payload`, which the server stores and relays without being able to
open.

That envelope is sealed to the account's *own* vault key, so only its other devices can read it —
which is what a handoff is for. Friends are served separately: the same metadata is sealed once per
friend device public key from `user_device_keys`, the way a drop note is, and those copies live in
`handoff_presence_ciphertexts`. Each viewer is handed only the copy addressed to the device it is
asking from. The server holds N ciphertexts and no key to any of them.

**This changes what the server can read, never who is allowed to look.** `show_now_playing` and
incognito are enforced exactly as before, on rows the server cannot decrypt; a friend who has not
been opted into sees nothing whether or not a copy was sealed for them. The boundary suites in
`social_boundary_tests.rs` assert both halves.

Copies are dropped when the session goes stale, when a device withdraws its key, when a friendship
ends, and when an account is deleted — a ciphertext sealed to a key nobody holds is unreadable by
everyone, so keeping it stores a secret on nobody's behalf.

What is still in clear, deliberately: cross-account popularity (`db/popularity.rs`) aggregates
across accounts and no per-recipient sealing permits that. It is opt-in.

## Federated identity

An unauthenticated SSO callback can sign into an **already-linked** account or create a **brand-new**
one. It can never attach itself to an existing account.

Linking to an existing account happens from inside a signed-in session and nowhere else. The join
key is `(issuer, subject)`; `email` and `preferred_username` are display hints an IdP administrator
can edit, so neither is ever identity. A `preferred_username` that collides with an existing account
produces a suffixed *new* account — never the existing one.

A flow can only be finished by the browser that started it. A single-use `state` shows that a flow
was started here, not by whom, so a cookie set on the way out has to come back with it. Otherwise
someone could have another person open the last step of their own sign-in.

**No address says who somebody is.** The one a browser lands on says that a sign-in ended, and the
page asks for its session with a cookie no script can read, once. Where an account is tied to a
person or proved to be theirs, a token in the address counts for nothing either.

## Signing in with a kolbxyz account

Off unless the operator sets it. Where it is on, the kolbxyz account decides who somebody is and
this server decides what they may do. [How it works](docs/dev/architecture/kolbxyz-sign-in.md).

- **Nothing here is ever given to somebody because the names match.** Claiming what was here before
  takes its passphrase and second factor, or, where there is no passphrase, a signed-in device and
  the passkey used at that moment.
- **Nothing that lets anyone in is written in an address.** Whoever came back is known by an
  `HttpOnly` cookie, as after single sign-on. The code Wanda is opened with is worth nothing without
  the secret Wanda kept.
- **A device token does not administer.** Acting on somebody else wants the
  administrator's passkey, used in the last five minutes.
- **A suspension there reaches every device here** within 30 seconds, open sockets included. A
  service that does not answer signs nobody out.
- The token that asks about a sign-in is sealed under `AGRO_SECRET_KEY`. It opens nothing here, and
  there it only says whether that sign-in still stands.

`agro admin-link` and `agro unlink-kolbxyz` go round all of this. They have no address: whoever can
run them already reads the database.

## Copies of the database

The server copies its own database before an update changes it, and once a day. A copy holds what the
database held, so whatever is deleted afterwards is still in it for a while. This is how long:

| What was deleted | Daily copies | Copies from before an update |
|---|---|---|
| An account | Gone within an hour | Up to 14 days |
| Anything else: listening history, a playlist, a friendship, a revoked device token | Up to 7 days | Up to 14 days |

- **Deleting an account removes the daily copies that have it.** A new one is made first, so there is
  always one to go back to.
- **While no new copy can be made**, because the database is damaged or the disk is full, no daily
  copy is removed at all: they may be the only good ones left. The log says so every hour.
- **The copies from before an update are not removed with it.** They are the only way back from an
  update that went wrong, and on a server where people come and go they would never last until
  somebody needs one. Remove them by hand to be done sooner.
- The 7 days are `AGRO_SNAPSHOT_KEEP`. Switching the daily copies off stops new ones, and the old
  ones run out. `0` removes them within an hour.
- A copy is written afresh rather than byte for byte, so it leaves out rows that had already been
  deleted and whose bytes SQLite had not yet reused.
- **Going back to a copy undoes what was deleted since**: a device that was signed out can sign in
  again, and an account that was deleted is back. Both have to be done again.
- Only the user Agro runs as can read them (0600, in a 0700 folder). No address serves them, and a
  folder inside the music library is refused, because other programs read it.
- `agro_secret.key` is never copied. A copy alone does not open two-factor secrets.

Copies you take yourself, `deploy.sh`'s included, are yours to delete.

## Configuration that matters

| Variable | Default | Why you care |
|---|---|---|
| `AGRO_SECRET_KEY` | unset | Required for TOTP. Without it, enrolment refuses rather than storing secrets in the clear. |
| `AGRO_REQUIRE_TOTP_ADMIN` | off | `1` makes administrators enrol a second factor before using the API. Recommended; set it back to `0` to recover from a lockout. |
| `AGRO_ALLOWED_ORIGIN` | unset (no CORS) | A wildcard here would let any page make authenticated requests from a visitor's browser. |
| `AGRO_TRUSTED_PROXY` | private ranges | Who may set `X-Forwarded-For`. Wrong value = rate-limit evasion. |
| `AGRO_SIGNUP` | `approval` | `invite` or `closed` on a public bind. Also governs SSO account creation. |
| `AGRO_TOKEN_IDLE_DAYS` | 180 | `0` disables idle expiry. |
| `AGRO_RELAY_DAILY_GB` | 20 | `0` lets any member use the server's connection without end. |
| `AGRO_AUDIT_RETENTION_DAYS` | 180 | An unbounded audit log is its own liability. |
| `AGRO_SNAPSHOT_KEEP` | 7 | Also how many days something deleted stays in the daily copies. |
| `AGRO_SCROBBLE_RETENTION_DAYS` | unset | Opt-in. Listening history is kept forever unless you say otherwise. |

## Known limitations

These are understood and accepted, not overlooked.

- **The token is in `localStorage`.** An httpOnly cookie would resist XSS better but drags in CSRF
  protection the header-based design currently does not need. Mitigated with a strict CSP.
- **The WebSocket accepts a token in the query string.** Browsers cannot set headers on a handshake.
  It lands in access logs. Clients that can send a header should.
- **The server speaks plain HTTP.** TLS is the reverse proxy's job. HSTS is only sent when the
  request arrived over TLS.
- **Rate limiting is per-process and in memory.** Two instances behind a load balancer each keep
  their own counters.
- **Failed logins are slowed, not blocked.** A hard per-account lockout would let anyone lock a
  known account out on purpose; the delay is capped and the correct passphrase always works.
