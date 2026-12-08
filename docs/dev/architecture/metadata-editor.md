# Metadata editor

Edits the tags, covers and file names of the music in `AGRO_LIBRARY_ROOT`, the folder the
Subsonic-compatible server scans. Code: `src/edit/` (routes, planning, running), `src/db_edits.rs`
(journal), migration 56.

## Why Agro writes the files

The Subsonic and OpenSubsonic APIs cannot change tags: they read the library and write only stars,
ratings, playlists and scan requests. Navidrome and Gonic never write to the music folder, by design.
So the editor uses the same path as uploads: Agro changes the files, then the archive hook asks the
server to look again.

## Who may edit

Signed in to Agro is not enough. The editor is unlocked per browser tab by signing in to the music
server with an account that administers it:

- `AGRO_SUBSONIC_URL` names the server. Only the operator sets it, never a request: the unlock call
  sends a password there, and a client-chosen address would make that a probe of the server's
  network and a way to hand the password to someone else's server.
- `POST /api/v1/edit/unlock` calls `getUser.view` for the account, signed with token authentication
  (`t = md5(password + salt)`, fresh salt). One call answers both questions: error 40 means a wrong
  password, and `adminRole` says whether the account administers the server.
- The password is used for that call only and is never stored or logged. Agro hands back a random
  grant, keeps only its SHA-256, in memory. A restart forgets every grant.
- A grant is bound to the Agro account it was issued to. It lapses after 30 minutes unused and after
  12 hours whatever happens. `POST /api/v1/edit/lock` forgets it at once.
- Five unlock attempts per Agro account per 15 minutes.
- Every batch records the Agro account and the music-server account behind it.

## A batch

`POST /api/v1/edit/preview` and `POST /api/v1/edit/batches` take the same body: files by path, a
tag patch for each (a field left out stays, an empty string or 0 removes it), and `organize`, which
moves each file to `Album Artist/Album/01 - Title.ext`.

Planning reads every file and turns the request into an exact list of `Change`s before anything is
touched: moves (lyrics `.lrc` files follow their track; covers and booklets follow when a whole
folder moves to one place), then tag rewrites. Organizing refuses a file with no title or no artist
rather than filing it under a made-up name. A free name is found with ` (2)`, ` (3)`… instead of
overwriting.

The batch is journaled, then run in the background (the response is `202`):

1. moves, each marked done in the journal as it happens, and emptied folders removed;
2. the rescan hook, awaited;
3. tag and cover rewrites, each checked first against the journaled "before" so a file changed by
   someone else in the meantime is refused, not clobbered;
4. the rescan hook again.

Moves and tags are separate because Navidrome keeps plays, stars and ratings across a rename and
across a tag change, but not across both at once: a file that moved and changed looks like one
deleted and another added. A batch with both is refused when no hook is set.

The upload index (`library_tracks`) follows moved and retagged files. A file's content hash there
still names the bytes that were uploaded; fetch serves the edited file under it.

The dashboard hears the outcome as `EDIT_BATCH` on its socket, or reads `GET /api/v1/edit/batches`.

## Covers

`PUT /api/v1/edit/cover?folder=…` with a JPEG or PNG body (8 MiB at most) replaces the front cover
embedded in every track of the folder and writes `cover.jpg`/`cover.png` beside them. Any
`cover.*`, `folder.*`, `front.*` or `album.*` image already there is set aside, since servers show
those before an embedded cover. Replaced images are kept in `.agro-edits/` under the library root,
named by their SHA-256, so undo restores the exact bytes. The dashboard's own cover cache is
refreshed from the result.

## Undo

`POST /api/v1/edit/batches/{id}/undo` reverses whichever changes of the batch are in effect, tags
first, then moves, with a rescan after each. Only the newest batch not yet undone can be undone, so
batches always unwind in reverse order. A batch that stopped halfway undoes only what it did.

## The rescan hook

`AGRO_ARCHIVE_HOOK` runs with `AGRO_ARCHIVED_PATH` (the first folder the step touched),
`AGRO_ARCHIVED_ABS` and `AGRO_EDIT_PHASE` (`moves` or `tags`). For an edit, Agro waits for it, up to
ten minutes, so the hook should return only once the scan is over. For Navidrome, start a scan and
poll `getScanStatus` until `scanning` is false. Keep the hook's own credentials (a dedicated admin
account) in a file only the service user can read:

```sh
#!/bin/sh
# /etc/agro/rescan.sh, mode 0700. Reads ND_URL, ND_USER, ND_PASS from /etc/agro/navidrome.env (0600).
. /etc/agro/navidrome.env
salt=$(head -c 6 /dev/urandom | od -An -tx1 | tr -d ' \n')
token=$(printf '%s%s' "$ND_PASS" "$salt" | md5sum | cut -d' ' -f1)
q="u=$ND_USER&t=$token&s=$salt&v=1.16.1&c=agro-hook&f=json"
curl -fsS "$ND_URL/rest/startScan.view?$q" >/dev/null
while curl -fsS "$ND_URL/rest/getScanStatus.view?$q" | grep -q '"scanning":true'; do
  sleep 2
done
```

A hook that fails or times out does not undo anything: the files are already right, and the batch
records a note saying the rescan was not confirmed.
