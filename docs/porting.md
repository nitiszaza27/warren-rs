# Warren on a system of your own

The app is a Rust library that calls nothing of a system. To take it somewhere you write a shell: a program that opens a window, passes on what a person
does, and does what the app asks for. `engine/shell/src/main.rs` is one that runs, in about 200 lines. Copy it, get it on your screen, then go down this list.

## 1. A window with something in it

What your system has to have:

- the Rust standard library, or enough of it for `alloc`, `HashMap`, `Arc` and `OnceLock`
- a way to paint. Three of them, from the least work to the most:
  1. **wgpu runs there** (Metal, Direct3D 12, Vulkan, OpenGL ES). Use `warren-host` as it is. A software Vulkan such as Mesa's Lavapipe counts.
  2. **There is a GPU, but no wgpu.** Take `App::frame()`, which gives a list of `pen::Scene`, and `App::kit().puts`, the letters to copy into the two sheets.
     Then write what `engine/paint` does: 345 lines of Rust and one shader, `painter.wgsl`.
  3. **There is no GPU.** The same list, painted by the processor. Every kind of quad is one function in `painter.wgsl`. Nobody has written this one yet.
- the files in `engine/fonts`, `engine/house.json`, and the pictures `engine/art.mjs` fetches

On Linux, turn on the `x11` and `wayland` features of winit and `vulkan` of wgpu in your shell. We have not tried it.

## 2. The loop

Every frame, in this order:

| Call | What for |
|---|---|
| `app.clock(ms, minutes)` | now and then: unix milliseconds, and how far the wall clock is ahead of Greenwich |
| `app.moved`, `down`, `up`, `wheel`, `pinch`, `key` | what the person did, in points. `app.fingers(true)` when it is a touch screen |
| `app.wants()` | pictures it needs, as a number and a name. Answer each with `host.photo(id, w, h, rgba)`, or `app.missed(id)` |
| `app.asks()` | what it wants done: the next list |
| `host.frame(dt)` | time goes by, and the window is painted. `host.quiet()` says how long nothing has moved: stop asking for frames then |

Names in `wants()`: `era/…` and `scene/…` are sample pictures, `/kit/…` and `/media/…` are on the server, `emoji:…` is one for you to draw with the system's own font.
Colours in a picture must be multiplied by their alpha.

## 3. What it asks for

`app::Ask` in `engine/core/src/app.rs` is the whole list, each with a line about what it means. These come first:

| Ask | Do |
|---|---|
| `Call { id, method, path, body }` | send it to the server, give the answer to `app.answer(id, status, body)`. Status 0: nothing came back |
| `Socket { on }` | keep a web socket to `/gateway` open. What comes in goes to `app.heard(text)` |
| `Human` | open `/human?app=1` in a browser. It ends at `warren://human?token=…`: give the token to `app.human(token)` |
| `Focus`, `Blur` | a text field was entered or left. Tell `app.is_typing(true)` or `false` |
| `Save` | write `app.house` to disk as JSON, and read it back at the next start |
| `Upload`, `Pick` | send a file, let somebody choose one |
| `Song`, `Tick` | play a song, a short click |
| `Open`, `Copy`, `Share` | the system's own |

What you leave out does nothing. The rest of the app goes on.

**Typing.** Call `app.words_own(…)` once, and the engine draws the caret and what is selected. Letters go to `words_in`, keys to `words_key`, and what an input
method is composing to `words_draft`. If your system has a text field worth using, `app.field()` says where to lay it.

**A login** comes in a header, not in the body: [server.md](server.md).

## 4. Calls, and watching together

Sound between people and players such as YouTube are carried by one web page, `engine/live`, that the app moves and hides. The shell needs a web view for it:
`engine/apple/shell/Live.swift` shows how. Without a web view everything else works.

## 5. For everybody

`app.spoken()` is every button and text on the screen, with its place and its name. Give it to your system's screen reader. `engine/windows/src/ears.rs` does it with AccessKit.

## Show it

If it runs somewhere new, write to warren@coldter.com. We would like to see it.
