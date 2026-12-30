//! Voices and pictures of a call, the browser everybody looks at, and what is on together: none of it is made here. As on a Mac (apple/shell/Live.swift) two pages carry it
//! (engine/live: `index.html` and `show.html`), which lie over the window and under nothing. This is the shell's side of the wire to them: what they are told, and what they say.
//!
//! **There is no page here yet.** On Windows that is the system's own web view, WebView2, and to speak to it takes a package from outside (`webview2-com` 0.39.1, which belongs to
//! `windows` 0.62), and whether that may come in is not ours to say. Until it is there `open` finds nothing, the shell says that it carries nothing, and the engine shows whoever
//! presses the way to the same place on the website. Whoever brings it in fills in `open`, and has these to do besides what `Pages` asks:
//!   - the first page has an address of its own and may ask for the microphone, the camera and the screen, and nothing else; the second stands at the website's address and is kept in no store;
//!   - a hand goes through both, but where the player lies (`cut` in what `show` is told): there it is the player's, and `warren.touched()` is said first;
//!   - what the second one says is believed only from its own top frame.
use winit::window::Window;

/// Which of the two.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Which { Live, Show }
/// The two of them, whatever carries them. What they are told is JSON, as engine/live/src/wire.ts has it, and has to be handed on in this order.
pub trait Pages {
    /// `warren.want(…)`: how a call and its pictures should be. The page is made when it says `page`, and taken away when it does not.
    fn live(&mut self, want: &str);
    /// `warren.show(…)`: what is on, and where its player lies.
    fn show(&mut self, want: &str);
    /// `warren.hand(…)`: what somebody did to the browser they are in with others.
    fn hand(&mut self, all: &str);
    /// The window has another size now.
    fn fit(&mut self, w: f32, h: f32);
}
/// `say`: what they have to say, for the engine; from any thread. None: this machine has nothing to open them with.
pub fn open(_: &Window, say: impl Fn(Which, String) + Send + 'static) -> Option<Box<dyn Pages>> { let _ = say; None }
