# Warren, for agents

Warren is a chat app in Rust, a Discord alternative. This repository is the whole client. The server is not here and is not needed to build or run it.
Everything is under `engine/`, a Cargo workspace. Run cargo there.

## Set up

```sh
node engine/art.mjs                # once, from the top: sample pictures, about 20 MB, not in git
cd engine
cargo run --profile fast -p warren-shell    # the whole app in a window, with sample people and no server
```

In the window, "Look around first" goes in without an account.

## What depends on what

```
page ──> draw ──> paint ──> host ──> shell, apple, windows, web
           └────> core ─────┘
face      (alone: nothing here depends on it)
```

- `draw`: type, shapes, icons, laid out pages. Gives a `pen::Scene`, a list of quads. Knows nothing of Warren or of a graphics card.
- `paint`: draws scenes with wgpu. `src/painter.wgsl` is every material there is.
- `core`: the app. `src/app.rs` is the way in, `src/app/net.rs` the server, `src/say.rs` every word it says (Thai is the key, English beside it).
- `host`: `Host` joins the two. It is the only thing a shell needs besides `app::Ask`.
- `shell`: a complete small example. Copy it to begin a port, then read `docs/porting.md`.

## Rules the code keeps

- `core`, `draw`, `page`, `face` and `paint` forbid `unsafe` and call nothing of an operating system. If something needs a file, a clock, a socket or
  a thread, the shell does it and hands the result in. Add a variant to `app::Ask` rather than a `cfg(target_os)`.
- Sizes are points, not pixels. The shell says how many pixels a point has.
- Everything somebody can press must be in `App::spoken()`, which is what screen readers and the tests go by.
- Words on the screen go through `self.tr("…")` and need a line in `say.rs`. A test fails when one is missing.
- Lines are long on purpose. Do not run `cargo fmt` on files you did not write: it would change every line.

## Check your work

```sh
cargo test -p warren-core -p warren-draw      # about 900 tests, no window, no graphics card, no server
cargo test -p warren-core tests_feed          # the tests of one part, by the name of their file
cargo test -p warren-host                     # paints: needs a graphics card or a software one
cargo check -p warren-web --target wasm32-unknown-unknown
cargo run --profile fast -p warren-host --example shots -- out 1470 849 front "press:Look around first" shot:feed    # pictures without a window
```

`shots` is how to see what you did without a screen: it writes PNG files into `engine/out`. `press:` takes the words on a button, `x,y` a place,
`wheel:x,y,dy` scrolls, `=hello` types. Set `WARREN_LANG=en` for English.

## Build the apps

From the top, once: `npm install`, and `node engine/art.mjs --films` for the films behind pages (50 MB more). Then, from `engine/`:

| | | Needs |
|---|---|---|
| Mac | `sh apple/mac/build.sh`, then `open build/Warren.app` | Xcode's command line tools |
| iPhone simulator | `sh apple/ios/build.sh` | Xcode, `xcodegen`, `rustup target add aarch64-apple-ios-sim` |
| Browser | `sh web/build.sh`, with `FAST=1` while you work | `rustup target add wasm32-unknown-unknown`, Python 3 |
| Windows | `node windows/pack.mjs`, on a PC | Visual Studio's build tools, the Windows SDK |

They sign in to our server. For another one see below.

## Making it yours

- **Another system:** `docs/porting.md`.
- **Another name:** a fork needs a name and a sign of its own (`NOTICE.md`). They are in `engine/apple/ios/project.yml`, `engine/apple/mac/build.sh`,
  `engine/windows/pack.mjs` and `MARK` in `engine/draw/src/icons.rs`.
- **Another server:** the address is `HOME` in `core/src/app/play.rs`, `SITE` in `core/src/app/more.rs`, and `WARREN_URL` for the shells.
- **Only the engine:** depend on `warren-draw` and `warren-paint`. They are Apache-2.0 and know nothing of Warren.

Comments that point to `docs/api.md`, `docs/engine.md` or `worker/` mean files of ours that are not in this repository.
Pull requests are not taken here (`CONTRIBUTING.md`). Fork it instead, and keep going.
