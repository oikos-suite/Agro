# Signing in with a kolbxyz account

A server can hand signing in over to a kolbxyz account: one account, with a passkey, for several
services. It is off unless `AGRO_KOLBXYZ_URL` is set, and a server without it keeps its own
accounts, as it always has.

**There is one account, and it is the kolbxyz one.** Agro keeps what is Agro's: listening,
playlists, devices, backups, and what each person lets their friends see. Nobody is asked to make, name or look after an account here,
and no screen says that there are two.

| Who decides | What |
| --- | --- |
| The kolbxyz account | Who exists, what they are called, their animal and planet, their language, who is suspended everywhere, passkeys and recovery. Who is whose friend, and who blocked whom. |
| This server | Roles, quotas, limits, suspension from here, what friends see, and every device token. |

Being an administrator there gives nothing here, and the reverse.

## A name and a key

Nearly every table is filed under `users.username`, and devices send it back, so it cannot change
when a name does. For whoever has a kolbxyz account it is a key and nothing else:

- What is shown is the kolbxyz name and picture. `SHOWN_NAME` and `SHOWN_PICTURE`
  (`src/db/kolbxyz/people.rs`) are read wherever profiles are, so `displayName` and `avatarUrl` are
  right in every list, and `updateProfile` refuses to change them.
- `looks(usernames)` gives the name, animal and planet behind any username a page has, for the
  people the caller may look up.
- Somebody new gets the nearest free key to their name: `zoe9` for Zoë9, `kolb-2` when `kolb` is
  taken. Kolbxyz names hold no dash, so a key is never somebody else's name.

## The way in

```
browser                       Agro                                  kolbxyz account
GET /kolbxyz/start        ->  keeps a flow, marks the browser   ->  /connect?app&challenge&redirect&state
                                                                    passkey, "Continue to Agro?"
GET /kolbxyz/callback     <-  code + state  <----------------------
                              POST /v1/connect/finish  ---------->  who it is, a token to ask about them
/#kolbxyz                 <-  keeps the arrival, marks the browser
GET  /kolbxyz/arrival     ->  what is left to ask
POST /kolbxyz/link|create ->  only while something here is unclaimed
POST /kolbxyz/session     ->  a device token, like any other
```

- **Nothing that lets anyone in is ever in an address.** Whoever has come back is known by an
  `HttpOnly` cookie (`src/kolbxyz/browser.rs`), never by the fragment. The same cookie ties the flow
  to the browser it started in.
- **Somebody new is asked nothing.** Room is made for them on the way back (`arrival::make_room`).
- **Unless something here is unclaimed.** Then the page asks whether they used this Agro before. A
  name that is the same proves nothing: bringing it over takes the passphrase, and the second factor
  if there is one. It can also be done from a device that is signed in, but only by somebody who
  never had a passphrase (they came through OIDC), and with the passkey used at that moment.
  Whoever said they were new by mistake is asked again once an administrator has deleted them.
- **Coming in with the recovery code claims nothing and administers nobody**, for three days:
  whoever found the code of somebody else looks exactly the same.

## Afterwards

From then on, the passphrase and OIDC sign that person in no more.

What was here before keeps working for `AGRO_KOLBXYZ_LINK_DAYS`, counted from the first time this
server reached the kolbxyz account. Past that it is `unlinked`: every device is refused with
`LINK_FIRST` until its owner claims it, and nothing is deleted.

## The one thing that stays apart

The encrypted backups. They open with a passphrase, or a vault code for somebody who never had one,
because neither this server nor the kolbxyz account may ever have the key. A passkey only proves who
somebody is: it gives nothing to decrypt with, and handing the key to either server would be the end
of what these backups promise.

## Keeping up

Every 30 seconds `src/kolbxyz/watch.rs` asks what changed, then asks about each person and sign-in
concerned. One rule holds throughout: **only an answer about somebody changes anything for them.** A
service that is down, overloaded or not making sense signs nobody out.

| Over there | Here |
| --- | --- |
| Another name or look | Shown here, on the next page load. |
| Another language | The dashboard changes by itself, a few seconds after this server hears of it. |
| Suspended | Every device of theirs is refused, open sockets included. Lifted the same way. |
| Signed out of Agro | The devices that came from that sign-in, and any added from them, end. |
| Deleted | Refused at once, erased a month later. An administrator is not erased. |
| A friend asked, accepted, removed or blocked | The same here, and the devices of whoever it concerns are told. |

## Friends

They belong to the kolbxyz account, so they are the same in every service. `friendships` is a copy
(`src/db/kolbxyz/friends.rs`), and everything here that asks who is whose friend goes on reading it.

- **What is done here is done there first** (`src/kolbxyz/friends.rs`), and what the account answers
  is written down. When it does not answer, nothing has changed and the person is told so.
- **Friends from before come along.** Whatever was made here (`at_kolbxyz = 0`) is handed over as
  soon as both people have a kolbxyz account (`src/db/kolbxyz/hand_over.rs`): friendships, requests
  and blocks. A block made there since is the last word.
- **With somebody who has no kolbxyz account, it stays Agro's**, and works without the account.
- **It opens nothing.** Now playing, stats and the rest are each still closed until their owner opens
  them, here, and the account never hears of it.
- **It does not tell who is here.** Anybody can ask anybody at the account. A request made there is
  shown here to whoever was asked, never to whoever asked (`asked_elsewhere`): only `discoverable`
  people can be found here. Nobody learns that they were blocked.

An older kolbxyz account that keeps no friends does not say `friends: true`, and they all stay here
until it does. The two can be brought up to date in either order.

## The language

It belongs to the kolbxyz account, so it is the same in every service, and can be changed from any.

- **The account's, as soon as it has one.** `kolbxyzSignIn { language }` gives it: `en`, `fr`, or
  nothing while the person has never chosen. Then every device goes on in its own language, and
  nothing is guessed for the others.
- **Chosen here, it is chosen everywhere.** `chooseLanguage(language)` tells the account first
  (`src/kolbxyz/language.rs`). When it does not answer, nothing has changed and the person is told so.
- **Signed out**, it is the one chosen in this browser, or else the browser's own. It goes along to
  the account's page (`lang` on `/start` and `/wanda`), and becomes that of an account that has none.
- **A client keeps what it does not know.** The account may learn a language before the client does:
  it then stays in its own, and says nothing.

`kolbxyz_links.language` is a copy, kept up by the watch. An older kolbxyz account keeps no
language: a choice made here then stays on the device. The two can be brought up to date in
either order. The pages of shared links and `/listen` are for guests, and stay in English.

## Administering

Suspending, restoring, limits and deleting somebody else ask for the administrator's passkey, used
in the last five minutes (`require_present_admin`). Without it the mutation is refused with
`CONFIRM_FIRST`, and the dashboard goes to `GET /api/v1/kolbxyz/confirm` and comes back. A stolen
device token therefore administers nobody.

People who come by themselves start as `new`, with low limits (`src/trust.rs`) that only an
administrator lifts. Deleting somebody erases what is theirs here, and they can come back as someone
new: suspending is what keeps a person out.

When the kolbxyz account is out of reach, from the folder the server runs in:

```bash
agro admin-link [username]        # a link that signs an administrator in for an hour
agro unlink-kolbxyz <username>    # gives somebody's things back to their passphrase
```

## Wanda

Wanda has no entry of its own at the kolbxyz account. It opens `GET /api/v1/kolbxyz/wanda` in a
browser with the hash of a secret it keeps (PKCE, RFC 7636), the person says yes on this server's
page, and the page opens `wanda://agro?code=…&state=…`. Another app can claim that address, so what
it carries is worth nothing alone: `POST /api/v1/kolbxyz/wanda/token` wants the secret, once, within
a minute. An https address verified by Android would only work for one domain, and anyone can host
an Agro.

## Trying it

Run the account as its README says, with `AGRO_URL` set to this server, then:

```bash
AGRO_PUBLIC_URL=http://localhost:8700 AGRO_KOLBXYZ_URL=http://localhost:8090 \
AGRO_KOLBXYZ_KEY=… cargo run
```

Open both as `localhost`: a passkey refuses an IP address. The picture on the sign-in page stays a letter,
because the dashboard only loads pictures over https.

`src/kolbxyz/tests/contract.json` is what this server and the account agreed to say to each other,
word for word. The account's own tests write it from its real answers, and it is played twice here:
against the client, and against `src/kolbxyz/tests/fake.rs`, the stand-in the other tests use. When
the account changes an answer, the file is copied here anew and these tests say what that breaks.
