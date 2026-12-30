//! The engine for a browser: the same calls Swift makes (apple/src/lib.rs), as a JavaScript class.
#![cfg(target_arch = "wasm32")]
use serde::Serialize;
use warren_core::app::{Ask, Field, House};
use warren_paint::STILL;
use warren_host::Host;
use wasm_bindgen::prelude::*;

#[wasm_bindgen] pub struct Warren { host: Host }
/// A song as it may be sent (core/src/tape.rs). Nothing: it is none that plays everywhere.
#[wasm_bindgen] pub struct Tape(warren_core::tape::Tape);
#[wasm_bindgen] impl Tape { pub fn data(&self) -> Vec<u8> { self.0.data.clone() } pub fn kind(&self) -> String { self.0.kind.into() } pub fn title(&self) -> String { self.0.title.clone() } pub fn by(&self) -> String { self.0.by.clone() } }
#[wasm_bindgen] pub fn tape(d: &[u8], name: &str) -> Option<Tape> { warren_core::tape::clean(d, name).map(Tape) }
#[derive(Serialize)] struct News { asks: Vec<Ask>, field: Option<Field>, /// how talking, and what is on together, should be, when it is another than last time (engine/live/src/wire.ts, `Want` and `Show`)
    live: Option<String>, show: Option<String>, films: Vec<usize>, wants: Vec<(u32, String)>, files: Vec<String>, ahead: Vec<String>, clip: Option<warren_core::app::Clip>, /// small ones that go round without a sound
    flicks: Vec<warren_core::app::Clip> }
#[wasm_bindgen] extern "C" { #[wasm_bindgen(js_namespace = Date, js_name = now)] fn date_now() -> f64; }
fn no(e: impl ToString) -> JsValue { JsValue::from_str(&e.to_string()) }

#[wasm_bindgen] impl Warren {
    pub async fn open(canvas: web_sys::HtmlCanvasElement, w: f32, h: f32, px: f32, house: &str, sample: &str) -> Result<Warren, JsValue> {
        console_error_panic_hook::set_once();
        let sample: House = serde_json::from_str(sample).map_err(no)?;
        let house = match serde_json::from_str::<House>(house) { Ok(h) if !h.rooms.is_empty() => h.renew(sample), _ => sample };
        // `card` reads back what was painted, in one go. A browser never lets anybody wait for the graphics card, so wgpu would find nothing there
        // yet; told that all is done, it asks for the pixels themselves, and that is something a browser does wait for
        let mut d = wgpu::InstanceDescriptor::new_without_display_handle(); d.backends = wgpu::Backends::GL; d.backend_options.gl.fence_behavior = wgpu::GlFenceBehavior::AutoFinish;
        let i = wgpu::Instance::new(d);
        let s = i.create_surface(wgpu::SurfaceTarget::Canvas(canvas)).map_err(no)?;
        let mut host = Host::new(i, Some(s), house, w, h, px).await.map_err(no)?; host.app.ticks = Some(|| date_now() as i64);
        Ok(Warren { host })
    }
    /// The picture for links to your page: 1200 by 630, RGBA. Empty when this browser cannot read back what it painted.
    pub fn card(&mut self, n: u32) -> Vec<u8> { self.host.card(n) }
    pub fn resize(&mut self, w: f32, h: f32, px: f32, top: f32, bottom: f32) { self.host.resize(w, h, px, [top, bottom]) }
    pub fn frame(&mut self, dt: f32) -> bool { self.host.frame(dt) }
    /// For how many seconds nothing changed on the window.
    pub fn quiet(&self) -> f32 { self.host.quiet() }
    /// Nobody can see the page: nothing is painted, but what the server says still arrives.
    pub fn idle(&mut self, dt: f32) { self.host.idle(dt) }
    /// The typefaces and lists of words the window itself needs. Asked before a frame, it tells them from those that only the small
    /// pictures of pages in it need, which come with that frame's news.
    pub fn need(&mut self) -> String { self.host.app.frame(); serde_json::to_string(&self.host.app.files()).unwrap_or_default() }
    pub fn down(&mut self, x: f32, y: f32) { self.host.app.down(x, y) }
    #[wasm_bindgen(js_name = move)] pub fn moved(&mut self, x: f32, y: f32) { self.host.app.moved(x, y) }
    pub fn up(&mut self) { self.host.app.up() }
    /// It is a finger, not a mouse: larger targets, a page that gives at its ends, going back by a sweep, and what is said about the keys.
    pub fn fingers(&mut self, on: bool) { self.host.app.fingers(on) }
    /// How many bytes the pictures nobody is looking at may take up.
    pub fn room(&mut self, bytes: u32) { self.host.room(bytes.into()) }
    /// Nobody is looking: every picture that is not on the window now is let go.
    pub fn ease(&mut self) { self.host.ease() }
    /// The system took the touch away: nothing was pressed.
    pub fn cancel(&mut self) { self.host.app.cancel() }
    pub fn pinch(&mut self, ax: f32, ay: f32, bx: f32, by: f32) -> bool { self.host.app.pinch([ax, ay], [bx, by]) }
    /// Two fingers on a trackpad: what is being laid comes `k` times closer. False: nothing is.
    pub fn closer(&mut self, k: f32) -> bool { self.host.app.closer(k) }
    pub fn wheel(&mut self, x: f32, y: f32, dx: f32, dy: f32, phase: u32) { self.host.app.wheel(x, y, dx, dy, phase) }
    /// What time it is: unix milliseconds, and how many minutes the wall is ahead of Greenwich.
    pub fn clock(&mut self, ms: f64, tz: i32) { self.host.app.clock(ms as i64, tz) }
    /// And where that is, by the name everybody has for it ("Asia/Bangkok"): it knows by itself when summer time begins there.
    pub fn zone(&mut self, name: &str) { self.host.app.zone(name) }
    /// Is the page the one being looked at?
    pub fn front(&mut self, on: bool) { self.host.app.front(on) }
    /// The mouse's other button.
    pub fn second(&mut self, x: f32, y: f32) { self.host.app.second(x, y) }
    pub fn manner(&mut self, lang: &str, dark: bool) { self.host.app.manner(lang, dark) }
    /// Less that moves, please.
    pub fn still(&mut self, on: bool) { self.host.app.still(on) }
    pub fn points(&mut self, x: f32, y: f32) -> bool { self.host.app.points(x, y) }
    pub fn key(&mut self, k: &str) { self.host.app.key(k) }
    /// Names are being offered for an @: up, down, tab and escape are for them.
    pub fn names(&self) -> bool { self.host.app.names_open() }
    /// Is it dark up there? A phone on its side has paper of the page beside the engine.
    pub fn top_dark(&self) -> bool { self.host.app.top_is_dark() }
    /// The arrow up, in a field with nothing in it. Did it do anything?
    pub fn mend_last(&mut self) -> bool { self.host.app.mend_last() }
    pub fn typed(&mut self, t: &str, done: bool) { self.host.app.typed(t, done) }
    pub fn typing(&mut self, on: bool) { self.host.app.is_typing(on) }
    pub fn keyboard(&mut self, h: f32) { self.host.app.keyboard(h) }
    pub fn bell(&mut self, may: u8) { self.host.app.may_notify(may.into()) }
    pub fn font(&mut self, id: &str, bytes: Vec<u8>) { self.host.font(id, bytes) }
    pub fn words(&mut self, id: &str, bytes: Vec<u8>) { self.host.app.kit().ty.words(id, bytes) }
    /// Typefaces or lists of words came that something already drawn was waiting for.
    pub fn came(&mut self) { self.host.app.came() }
    /// The picture with this number did not come.
    pub fn missed(&mut self, id: u32) { self.host.app.missed(id) }
    pub fn photo(&mut self, id: u32, w: u32, h: u32, rgba: &[u8]) { self.host.photo(id, w, h, rgba) }
    /// The same, with every smaller copy behind it (site/unpack.js).
    pub fn photo_part(&mut self, id: u32, w: u32, h: u32, from: usize, px: &[u8], solid: bool) { self.host.photo_part(id, w, h, from, px, solid) }
    pub fn poster(&mut self, world: u32, w: u32, h: u32, rgba: &[u8]) { self.host.poster(world, w, h, rgba) }
    /// So many were chosen and are being made ready: each ends in `add_photo` or `no_photo`, in that order. 0: none was.
    /// Somebody is signed in, and nothing of theirs is here yet.
    pub fn nothing_yet(&self) -> bool { self.host.app.nothing_yet() }
    pub fn photos_coming(&mut self, n: u32) { self.host.app.photos_coming(n) }
    /// (said before `add_photo`: it is a GIF)
    pub fn photo_moves(&mut self, key: &str) { self.host.app.photo_moves(key) }
    pub fn add_photo(&mut self, key: &str) { self.host.app.add_photo(key) }
    /// The song somebody chose for their page: "my-<name>", what it is called and by whom; or "coming", "bad", "long".
    pub fn add_song(&mut self, key: &str, title: &str, by: &str) { self.host.app.add_song(key, title, by) }
    pub fn no_photo(&mut self) { self.host.app.no_photo() }
    /// A clip, with its still (site/send.js). It is being looked at; it is here; it runs longer than it may there.
    pub fn clip_coming(&mut self) { self.host.app.clip_coming() }
    pub fn add_clip(&mut self, key: &str, shape: f32, seconds: f32, film: &str) { self.host.app.add_clip(key, shape, seconds, film, false) }
    pub fn clip_too_long(&mut self) { self.host.app.clip_too_long() }
    /// How many seconds of a film are taken for where the next one goes.
    pub fn film_long(&self) -> f32 { self.host.app.film_long() }
    /// Any other file, and one that is larger than any may be. `paper_is`: how it went with one somebody wanted to have.
    pub fn add_paper(&mut self, key: &str, name: &str, kind: &str, size: f64) { self.host.app.add_paper(key, name, kind, size as u64) }
    pub fn paper_too_large(&mut self) { self.host.app.paper_too_large() }
    pub fn paper_is(&mut self, how: u32) { self.host.app.paper_is(how) }
    /// Pictures are held over the window.
    pub fn drags(&mut self, on: bool) { self.host.app.drags(on) }
    /// The caret stands after so many letters of what is typed.
    pub fn caret_on(&mut self, n: usize) { self.host.app.caret_on(n) }
    /// Photos were let go here: the next one that is added is meant for this spot.
    pub fn dropped(&mut self, x: f32, y: f32) { self.host.app.dropped(x, y) }
    pub fn said(&mut self, room: &str, text: String) { self.host.app.said(room, text, None) }
    /// The picture a video is showing now, straight from the browser's decoder to the graphics card.
    pub fn film(&mut self, world: u32, v: web_sys::HtmlVideoElement) {
        let (w, h) = (v.video_width(), v.video_height());
        if w == 0 || h == 0 { return; }
        let p = &mut self.host.painter;
        let queue = p.queue.clone();
        let t = p.film(world, w, h, STILL);
        queue.copy_external_image_to_texture(
            &wgpu::CopyExternalImageSourceInfo { source: wgpu::ExternalImageSource::HTMLVideoElement(v), origin: wgpu::Origin2d::ZERO, flip_y: false },
            wgpu::CopyExternalImageDestInfo { texture: t, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All, color_space: wgpu::PredefinedColorSpace::Srgb, premultiplied_alpha: false },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 });
        p.film_ready(world);
    }
    /// The next picture of a clip or a GIF (`App::clip`, `App::flicks`): what a video shows now, or a picture taken out of a GIF.
    pub fn clip(&mut self, id: u32, from: JsValue, w: u32, h: u32) {
        use wasm_bindgen::JsCast; if w == 0 || h == 0 { return; }
        let source = match from.dyn_into::<web_sys::HtmlVideoElement>() { Ok(v) => wgpu::ExternalImageSource::HTMLVideoElement(v), Err(o) => match o.dyn_into::<web_sys::ImageBitmap>() { Ok(b) => wgpu::ExternalImageSource::ImageBitmap(b), Err(_) => return } };
        // (a bitmap has its light and its clearness worked into each other already; asked to do that again WebGL refuses it, and nobody hears of it)
        let apart = matches!(source, wgpu::ExternalImageSource::HTMLVideoElement(_));
        self.host.clip_with(id, w, h, |p, id| {
            let queue = p.queue.clone(); let t = p.reel(id, w, h, STILL);
            queue.copy_external_image_to_texture(
                &wgpu::CopyExternalImageSourceInfo { source, origin: wgpu::Origin2d::ZERO, flip_y: false },
                wgpu::CopyExternalImageDestInfo { texture: t, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All, color_space: wgpu::PredefinedColorSpace::Srgb, premultiplied_alpha: apart },
                wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 });
            p.reel_ready();
        });
    }
    pub fn news(&mut self) -> String { let a = &mut self.host.app; serde_json::to_string(&News { asks: a.asks(), field: a.field(), live: a.live().and_then(|l| serde_json::to_string(&l).ok()), show: a.on_show().and_then(|l| serde_json::to_string(&l).ok()), films: a.films(), wants: a.wants(), files: a.files(), ahead: a.ahead(), clip: a.clip(), flicks: a.flicks() }).unwrap_or_default() }
    /// Moving pictures stand still (proof/same.html).
    pub fn stand(&mut self, on: bool) { self.host.app.stand = on.then_some(0.0); }
    /// The window in words, for whoever listens to it: a list of `Said` (core/src/app/spoken.rs).
    pub fn spoken(&mut self) -> String { serde_json::to_string(&self.host.app.spoken()).unwrap_or_default() }
    pub fn house(&self) -> String { self.host.app.saved() }
    // the server: what it answered, whether the line to it is open, what it said by itself
    pub fn answer(&mut self, id: u32, status: u32, body: &str) { self.host.app.answer(id, status, body) }
    pub fn socket(&mut self, on: bool) { self.host.app.socket(on) }
    /// The login has ended somewhere else: nothing of whoever was here stays on the window.
    pub fn ended(&mut self) { self.host.app.ended() }
    /// They are gone, and so is how their page looked and what had not been sent yet. An app on somebody's own machine keeps that for
    /// them; a browser may be anybody's, and the next one to sign in here takes nothing of it along.
    pub fn left(&mut self) { let h = &mut self.host.app.house; h.wore.clear(); h.left.clear() }
    /// Opens what an address of ours leads to: "/@name", "/app/chat/<id>", "/settings"…
    pub fn go(&mut self, path: &str) { self.host.app.go(path) }
    /// Where the app is now, as `Ask::At` would say it.
    pub fn at(&self) -> String { self.host.app.at() }
    /// How the song goes: seconds into it, its length (0: unknown), whether it can be heard.
    pub fn song(&mut self, at: f32, length: f32, playing: bool) { self.host.app.song(at, length, playing) }
    /// What the check that somebody is a person gave; empty when it did not.
    pub fn human(&mut self, token: &str) { self.host.app.human(token) }
    /// People can talk out loud in this browser.
    pub fn carries(&mut self, on: bool) { self.host.app.carries(on) }
    /// How the keys are called that lead to the field where one looks for somebody.
    pub fn keyed(&mut self, seek: &str) { self.host.app.keyed(seek) }
    pub fn live_said(&mut self, text: &str) { self.host.app.live_said(text) }
    pub fn show_said(&mut self, text: &str) { self.host.app.show_said(text) }
    pub fn heard(&mut self, text: &str) { self.host.app.heard(text) }
}
#[wasm_bindgen] pub fn worlds() -> String { serde_json::to_string(&Host::worlds()).unwrap_or_default() }

/// Only words: where their lines break here, for comparing a browser with an app (proof/lines.html, examples/lines.rs).
#[cfg(feature = "proof")] #[wasm_bindgen] #[derive(Default)] pub struct Words { ty: warren_core::text::Type }
#[cfg(feature = "proof")] #[wasm_bindgen] impl Words {
    #[wasm_bindgen(constructor)] pub fn new() -> Words { Words::default() }
    pub fn font(&mut self, id: &str, bytes: Vec<u8>) { self.ty.add(id, bytes) }
    pub fn list(&mut self, id: &str, bytes: Vec<u8>) { self.ty.words(id, bytes) }
    pub fn lines(&mut self, text: &str, face: &str, size: f32, max: f32) -> Vec<String> { self.ty.lines(text, Some(face).filter(|f| !f.is_empty()), warren_core::text::Look { size, max, hard: !face.is_empty(), ..Default::default() }) }
    pub fn wants(&mut self) -> Vec<String> { std::mem::take(&mut self.ty.wants) }
}
