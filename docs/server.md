# What a client has to know about the server

One server answers every client. `engine/core/src/app/net.rs` already speaks to it: a shell only carries the requests (`Ask::Call`, `Ask::Socket`, `Ask::Upload`)
and the answers. This page is what the shell itself has to get right. The types are in `shared/api.ts` and `shared/events.ts`.

## Using our server

Your build may talk to `https://warren.watsocial.net`. The people in it are real, so:

- Say what you are: `X-Warren-App: other` on every request.
- A person signs in and a person writes. No bots, no scraping, no sending what nobody typed.
- Do not hide what the app tells people: who can see something, that something was deleted, that somebody is a guest.
- When the answer is no, or "wait", take it. Never try again sooner than `Retry-After`.
- Give it a name of its own ([NOTICE.md](../NOTICE.md)). The [terms](https://warren.watsocial.net/terms) hold for whoever uses it.

We turn away what harms people here, and we may change the server without asking. If you need something to stay as it is, tell us.

## Requests

- Everything is under `/api`. Bodies and answers are JSON.
- Every request carries `X-Warren: 1` and `X-Warren-App`. Any other name than `ios`, `mac`, `windows` or `other` is answered 400 `unknown_app`.
- Send no `Origin` and no `Sec-Fetch-Site`: those are for web pages, which never get a token.
- `Accept-Language: en` or `th`, the language of the app.
- `/media/…` and `/kit/…` need no login.

## The login

`POST /api/auth/login { login, password }`, `/api/auth/register`, `/api/auth/guest`, `/api/auth/logout`. The app makes these requests itself.

**One rule for the shell, on every answer:** look for the header `X-Warren-Session`.

- It is there with a value: keep the value where the system keeps passwords.
- It is there and empty: forget the token.
- It is not there: nothing changes.

Send the token as `Authorization: Bearer <token>` with every request to `/api`, with uploads, and when the line at `/gateway` is opened. Never put it in an address.
It lasts 30 days from its last use. 401 `unauthorized` means that it is over. Forget it only if it is still the token that request was sent with.

**Is it a person.** `register` and `guest` need a token from a check in the browser, and `login` sometimes does. The app asks for it with `Ask::Human`: open
`/human?app=1` in a browser or a web view. It ends at `warren://human?token=<token>`. Hand the token to `App::human`. It works once, for a few minutes.

**A guest** has no password, so signing out deletes the account for good. The app warns about it.

## The line

A web socket to `/gateway`, with the token. What comes in goes to `App::heard` as it is. The heartbeat is the bare word `ping`, and `pong` comes back.

| Closed with | Do |
|---|---|
| 4001, 4004 | the login ended or the account is gone: forget the token, do not connect again |
| 4008 | too many lines of one person: wait until somebody uses this window |
| 4009 | this app signed in again: connect with the token you have now |
| anything else | connect again after 1 second, then 2, 4 and so on up to 30 |

If the line is refused with 429, wait as long as `Retry-After` says. That is not a sign-out.

## When the answer is no

`{ "error": { "code", "message", "fields"? } }`. `message` is English and may be shown. Go by `code`.

| Status | Means |
|---|---|
| 400 | something in it is wrong. `fields` says which |
| 401 | the login is over, or the password was wrong (`invalid_credentials`) |
| 403 | not allowed. Asking again changes nothing |
| 404 | it is gone, or was never there |
| 409 | somebody was quicker, or it is taken |
| 410 | it did arrive the first time, and was deleted since |
| 413, 415 | the file is too large, or cannot be read |
| 429 | too often: wait `Retry-After` seconds |
| 500, 503 | ours. Offer a button to try again |

## The same request sent again

When an answer is lost, nobody knows whether the request arrived. What makes something new (a message, a post, a comment) has a `nonce` in its body, up to 64 letters
that the app chose. The same nonce is the same thing: send it again with the same nonce, and nothing is made twice. It is remembered for thirty days.
