# Warren

**The open source Discord alternative written in Rust.**

| | |
|---|---|
| ![Raven's page, in the style of 1998](docs/raven.jpg) | ![luna2k's page, in the style of 2001](docs/luna.jpg) |
| ![kittie's page, in the style of 2007](docs/kittie.jpg) | ![vin's page, in the style of 2021](docs/vin.jpg) |

One Rust program painted every pixel of these four pages. There is no HTML or CSS in them.

Chat, rooms you enter with a six digit number, crews, voice and video calls, screen sharing, watching together, and a page of your own that
looks like the year you pick. Nobody needs an email to try it: [warren.watsocial.net](https://warren.watsocial.net).

This is the app itself. The same Rust runs in the browser, on the Mac and on the iPhone, and paints every pixel of the interface on the graphics card.

## Why Rust, and how far we took it

- **One app, not five.** Layout, text, animation, state and painting are written once, in Rust. A system gets a thin shell around it.
  [The smallest one](engine/shell/src/main.rs) is under 200 lines and opens the whole app.
- **No Electron, and no web page drawing the interface.** A browser tab gets a canvas and 2.6 MB of compressed WebAssembly with the
  whole app in it, and then the typefaces and pictures a page needs.
- **`#![forbid(unsafe_code)]`** in the engine, the app and the painter. It is not a promise: the compiler refuses to build it otherwise. What is
  unsafe is in the shells, where Rust has to talk to a system.
- **The app never calls the operating system.** No files, no clock, no threads, no network of its own. It is handed what happened and says what it
  wants. It builds for a target that has no operating system at all, and that is why it can go anywhere.
- **A page opens inside a frame.** Opening somebody's page in the app, the slowest frame took 3 to 7 ms in Chrome on an M5 Mac. A 120 Hz screen
  allows 8.3. Coming straight from a link, the heaviest looks take up to 11.
- **The same picture everywhere.** One shaper, one set of typefaces and one shader. On the Mac, the iPhone simulator and in Chrome, more than 99 % of
  the pixels are the same to the eye (3 steps of 255 or fewer).
- **A thousand tests.** Most of them press, type and scroll through the real app without a window, a graphics card or a server. They take about a minute.

AI agents write and maintain this code. Rust is why that works: the compiler reads every line they write.

## Take it to your own system

Warren is made to be taken along. If you have a system, a device or a desktop of your own, give this to your agent:

```
Clone https://github.com/nitiszaza27/warren-rs, read AGENTS.md and docs/porting.md,
and make Warren run on my system.
```

Fork it, change how it looks, keep only the engine and build something else. You do not have to ask.

## Run it

You need [Rust](https://rustup.rs) and [Node](https://nodejs.org) 22 or newer.

```sh
git clone https://github.com/nitiszaza27/warren-rs
cd warren-rs
node engine/art.mjs                                       # the pictures the sample people use
cd engine
cargo run --profile fast -p warren-shell                  # a window with Warren in it
```

| Where | How it stands |
|---|---|
| Web | live at [warren.watsocial.net](https://warren.watsocial.net) |
| Mac | works, built from the source |
| iPhone and iPad | works, built from the source. Not in the App Store yet |
| Windows | builds and passes its tests, but has never been opened on a real PC. Yours could be the first |
| Anything else | nobody has done it yet: [docs/porting.md](docs/porting.md) |

Sound and video in a call, and players such as YouTube, run in a web view that the app carries. That part is not Rust.
How each of these is built is in [AGENTS.md](AGENTS.md).

## What is in here

| | |
|---|---|
| [`engine/draw`](engine/draw) | words, shapes, icons and laid out pages in, a list of quads out |
| [`engine/paint`](engine/paint) | paints that list with wgpu: Metal, Direct3D 12, Vulkan, WebGL |
| [`engine/page`](engine/page) | somebody's page as a document that people and AIs can edit |
| [`engine/face`](engine/face) | turns a photo into a profile picture with a style |
| [`engine/core`](engine/core) | Warren itself |
| [`engine/host`](engine/host) | the app and its painter, joined: what a shell talks to |
| [`engine/shell`](engine/shell) | the smallest shell. Start here |
| `engine/apple`, `engine/windows`, `engine/web` | the shells we use |

**What is not in here:** our server. Apps built from this code may use it, on the same terms as everybody ([docs/server.md](docs/server.md)).

## Licence

- `engine/draw`, `engine/paint`, `engine/page`, `engine/face`, `engine/shell` and `docs`: [Apache-2.0](LICENSE-APACHE). Build anything with them.
- Everything else, the app itself: [GPL-3.0](LICENSE). Change it and share it, and share your changes under the same licence.
- The name Warren, its sign and the sample pictures are not under these licences: [NOTICE.md](NOTICE.md).

Made by [Coldter](https://warren.watsocial.net/open-source). Write to warren@coldter.com.
