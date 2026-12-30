//! The engine as plain C functions, for Swift (warren.h). All of it runs on the main thread.
use serde::Serialize;
use std::ffi::{CStr, CString, c_char, c_void};
use warren_core::app::{Ask, Field, House};
use warren_host::{Host, instance};

type H = *mut Host;
/// # Safety: `p` is a string Swift keeps alive for the call.
unsafe fn word<'a>(p: *const c_char) -> &'a str { unsafe { CStr::from_ptr(p) }.to_str().unwrap_or("") }
unsafe fn bytes<'a>(p: *const u8, n: usize) -> &'a [u8] { unsafe { std::slice::from_raw_parts(p, n) } }
fn give(s: String) -> *mut c_char { CString::new(s.replace('\0', "")).unwrap_or_default().into_raw() }

static NOTES: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
/// Writes down what went wrong, beside the saved room and nowhere else: read when somebody says that the app closed by itself. The last tenth of a megabyte of it.
fn note(t: &str) {
    use std::io::Write; eprintln!("warren: {t}"); let Some(p) = NOTES.get() else { return }; if std::fs::metadata(p).is_ok_and(|m| m.len() > 100_000) { let _ = std::fs::rename(p, p.with_extension("old.txt")); }
    if let Ok(mut f) = std::fs::File::options().create(true).append(true).open(p) { let _ = writeln!(f, "{} {}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()), t.replace('\n', " ")); }
}
/// Where that is. Said once, before anything else.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_notes(path: *const c_char) { if NOTES.set(unsafe { word(path) }.into()).is_ok() { let then = std::panic::take_hook(); std::panic::set_hook(Box::new(move |i| { note(&format!("it ended: {i}")); then(i) })); } }

/// `house` is what was saved (may be empty), `sample` what came with the app: newer neighbours replace the saved ones, your own
/// room stays (House::renew). Null when this machine cannot paint, or neither can be read.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_new(layer: *mut c_void, w: f32, h: f32, px: f32, house: *const c_char, sample: *const c_char) -> H {
    let read = |p| serde_json::from_str::<House>(unsafe { word(p) }).ok().filter(|h| !h.rooms.is_empty());
    let Some(house) = (match (read(house), read(sample)) { (Some(h), Some(s)) => Some(h.renew(s)), (h, s) => h.or(s) }) else { return std::ptr::null_mut() };
    let i = instance(wgpu::Backends::METAL);
    let Ok(s) = (unsafe { i.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(layer)) }) else { return std::ptr::null_mut() };
    match pollster::block_on(Host::new(i, Some(s), house, w, h, px)) { Ok(mut h) => { h.forgive(note); h.app.ticks = Some(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)); Box::into_raw(Box::new(h)) } Err(e) => { eprintln!("warren: {e}"); WHY.with(|w| *w.borrow_mut() = e); std::ptr::null_mut() } }
}
thread_local! { static WHY: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) }; }
/// Why `warren_new` gave nothing.
#[unsafe(no_mangle)] pub extern "C" fn warren_why() -> *mut c_char { give(WHY.with(|w| w.borrow().clone())) }
/// How many pictures have reached the window so far.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_shown(h: H) -> u32 { unsafe { &*h }.shown() }
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_resize(h: H, w: f32, height: f32, px: f32, top: f32, bottom: f32) { unsafe { &mut *h }.resize(w, height, px, [top, bottom]) }
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_frame(h: H, dt: f32) -> bool { unsafe { &mut *h }.frame(dt) }
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_down(h: H, x: f32, y: f32) { unsafe { &mut *h }.app.down(x, y) }
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_move(h: H, x: f32, y: f32) { unsafe { &mut *h }.app.moved(x, y) }
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_up(h: H) { unsafe { &mut *h }.app.up() }
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_wheel(h: H, x: f32, y: f32, dx: f32, dy: f32, phase: u32) { unsafe { &mut *h }.app.wheel(x, y, dx, dy, phase) }
/// What time it is: unix milliseconds, and how many minutes the wall is ahead of Greenwich.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_clock(h: H, ms: i64, tz: i32) { unsafe { &mut *h }.app.clock(ms, tz) }
/// And where that is, by the name everybody has for it ("Asia/Bangkok"): it knows by itself when summer time begins there.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_zone(h: H, name: *const c_char) { unsafe { (*h).app.zone(word(name)) } }
/// Is the window the one being looked at?
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_front(h: H, on: bool) { unsafe { &mut *h }.app.front(on) }
/// The mouse's other button.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_second(h: H, x: f32, y: f32) { unsafe { &mut *h }.app.second(x, y) }
/// The machine's language ("th", "en-US") and whether it is set to dark: for what the app itself says and shows.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_manner(h: H, lang: *const c_char, dark: bool) { unsafe { (*h).app.manner(word(lang), dark) } }
/// Did whoever uses the machine ask it for less that moves?
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_still(h: H, on: bool) { unsafe { &mut *h }.app.still(on) }
/// Is there something to press here? (the pointing hand)
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_points(h: H, x: f32, y: f32) -> bool { unsafe { &mut *h }.app.points(x, y) }
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_key(h: H, k: *const c_char) { unsafe { (*h).app.key(word(k)) } }
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_typed(h: H, t: *const c_char, done: bool) { unsafe { (*h).app.typed(word(t), done) } }
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_typing(h: H, on: bool) { unsafe { &mut *h }.app.is_typing(on) }
/// Names are offered over the field: up, down and escape are for them, and the field does not get them.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_names_open(h: H) -> bool { unsafe { &*h }.app.names_open() }
/// The arrow up, in a field with nothing in it. Did it do anything?
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_mend_last(h: H) -> bool { unsafe { &mut *h }.app.mend_last() }
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_keyboard(h: H, height: f32) { unsafe { &mut *h }.app.keyboard(height) }
/// May this device tell of what comes in? 0: no such question, 1: not asked yet, 2: yes, 3: no.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_bell(h: H, may: u8) { unsafe { &mut *h }.app.may_notify(may.into()) }
/// `p` stays where it is for as long as the app runs (a file mapped by the system).
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_font(h: H, id: *const c_char, p: *const u8, n: usize) { unsafe { (*h).font(word(id), bytes::<'static>(p, n)) } }
/// How many bytes the pictures nobody is looking at may take up.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_room(h: H, bytes: u64) { unsafe { &mut *h }.room(bytes) }
/// The system is short of memory, or nobody is looking: lets go of everything that is not on the window now.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_ease(h: H) { unsafe { &mut *h }.ease() }
/// For how many seconds nothing has moved and nothing new was painted.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_quiet(h: H) -> f32 { unsafe { &*h }.quiet() }
/// This is touched with fingers: they throw, pull past the end, and sweep a screen aside.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_fingers(h: H, on: bool) { unsafe { &mut *h }.app.fingers(on) }
/// The system took the touch away: whatever it was doing did not happen.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_closer(h: H, k: f32) -> bool { unsafe { &mut *h }.app.closer(k) }
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_pinch(h: H, ax: f32, ay: f32, bx: f32, by: f32) -> bool { unsafe { &mut *h }.app.pinch([ax, ay], [bx, by]) }
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_cancel(h: H) { unsafe { &mut *h }.app.cancel() }
/// Must the clock at the top be white?
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_top_dark(h: H) -> bool { unsafe { &*h }.app.top_is_dark() }
/// What Apple calls this phone: notifications go there.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_device(h: H, token: *const c_char) { unsafe { (*h).app.device(word(token)) } }
/// The window in words, for whoever listens to it: a list of `Said` (core/src/app/spoken.rs).
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_spoken(h: H) -> *mut c_char { give(serde_json::to_string(&unsafe { &mut *h }.app.spoken()).unwrap_or_default()) }
/// The picture for links to your page: 1200 by 630, RGBA. False when `n` bytes are too few for it.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_card(h: H, which: u32, out: *mut u8, n: usize) -> bool { let px = unsafe { &mut *h }.card(which); if px.is_empty() || px.len() > n { return false; } unsafe { std::ptr::copy_nonoverlapping(px.as_ptr(), out, px.len()) }; true }
/// The picture with this number did not come.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_missed(h: H, id: u32) { unsafe { (*h).app.missed(id) } }
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_photo(h: H, id: u32, w: u32, height: u32, rgba: *const u8) { unsafe { (*h).photo(id, w, height, bytes(rgba, (w * height * 4) as usize)) } }
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_poster(h: H, world: u32, w: u32, height: u32, rgba: *const u8) { unsafe { (*h).poster(world, w, height, bytes(rgba, (w * height * 4) as usize)) } }
/// One picture of a world's film, as the decoder gives it: BGRA, `row` bytes a line.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_film(h: H, world: u32, w: u32, height: u32, bgra: *const u8, row: u32) { unsafe { (*h).painter.film_bytes(world, w, height, bytes(bgra, (row * height) as usize), row, wgpu::TextureFormat::Bgra8Unorm) } }
/// The next picture of the clip that plays where photo `id` hangs: BGRA, `row` bytes a line.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_clip(h: H, id: u32, w: u32, height: u32, bgra: *const u8, row: u32) { unsafe { (*h).clip(id, w, height, bytes(bgra, (row * height) as usize), row, wgpu::TextureFormat::Bgra8Unorm) } }
/// A clip, or a GIF (`film` is `key` again), was made ready here (core/src/app/clip.rs). An empty key: one is being made ready.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_add_clip(h: H, key: *const c_char, shape: f32, seconds: f32, film: *const c_char, cut: bool) { let a = &mut unsafe { &mut *h }.app; let (k, f) = unsafe { (word(key), word(film)) }; if k.is_empty() { a.clip_coming() } else { a.add_clip(k, shape, seconds, f, cut) } }
/// How many seconds of a film are taken for where the next one goes.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_film_long(h: H) -> f32 { unsafe { &*h }.app.film_long() }
/// A file that is no picture was made ready (core/src/app/papers.rs). An empty key: it was too large to be read at all.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_add_paper(h: H, key: *const c_char, name: *const c_char, kind: *const c_char, size: u64) { let a = &mut unsafe { &mut *h }.app; let (k, n, t) = unsafe { (word(key), word(name), word(kind)) }; if k.is_empty() { a.paper_too_large() } else { a.add_paper(k, n, t, size) } }
/// How an `ask` for a file went (`App::paper_is`).
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_paper_is(h: H, how: u32) { unsafe { &mut *h }.app.paper_is(how) }
/// Something else took the sound the clip had.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_clip_hushed(h: H) { unsafe { &mut *h }.app.clip_hushed() }
/// What the page said that plays what is on together. Other people's players are in it, so it has a way in of its own.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_show_said(h: H, text: *const c_char) { unsafe { (*h).app.show_said(word(text)) } }
/// This app has the page that carries sound: people can talk out loud in it.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_carries(h: H, on: bool) { unsafe { &mut *h }.app.carries(on) }
/// How the keys are called that lead to the field where one looks for somebody. Not told: this machine has none.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_keyed(h: H, seek: *const c_char) { unsafe { (*h).app.keyed(word(seek)) } }
/// What that page said (wire.ts, `Said`).
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_live_said(h: H, text: *const c_char) { unsafe { (*h).app.live_said(word(text)) } }
/// Photos were let go here: the next one that is added is meant for this spot.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_dropped(h: H, x: f32, y: f32) { unsafe { (*h).app.dropped(x, y) } }
/// So many were chosen and are being made ready; each ends in warren_add_photo, warren_add_clip or warren_no_photo, in that order. 0: none was.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_photos_coming(h: H, n: u32) { unsafe { (*h).app.photos_coming(n) } }
/// Pictures are held over the window, or are not any more.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_drags(h: H, on: bool) { unsafe { (*h).app.drags(on) } }
/// Where the caret stands in the field that is typed in, from the top of it.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_caret(h: H, up: f32, down: f32) { unsafe { (*h).app.caret_at(up, down) } }
/// The system has glass that bends what lies under it, and can show the five keys in it.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_glass(h: H, on: bool) { unsafe { (*h).app.has_glass(on) } }
/// The app can stand under another picture on this machine.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_icons(h: H, on: bool) { unsafe { (*h).app.has_icons(on) } }
/// One of our own signs, as `Ask::Bar` names it: `px` by `px`, how much of each point it covers.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_sign(path: *const c_char, px: u32, out: *mut u8) { let v = warren_core::text::icon(unsafe { word(path) }, px as usize); unsafe { std::ptr::copy_nonoverlapping(v.as_ptr(), out, v.len()) } }
/// This machine can take photos.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_lens(h: H, on: bool) { unsafe { (*h).app.camera(on) } }
/// So much of upload `id` is there: 0 to 1.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_climbs(h: H, id: u32, part: f32) { unsafe { (*h).app.climbs(id, part) } }
/// The song somebody chose for their page: "my-<name>.m4a", what it is called and by whom; or "coming", "bad", "long".
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_add_song(h: H, key: *const c_char, title: *const c_char, by: *const c_char) { unsafe { (*h).app.add_song(word(key), word(title), word(by)) } }
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_no_photo(h: H) { unsafe { (*h).app.no_photo() } }
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_add_photo(h: H, key: *const c_char) { unsafe { (*h).app.add_photo(word(key)) } }
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_said(h: H, room: *const c_char, text: *const c_char) { unsafe { (*h).app.said(word(room), word(text).to_string(), None) } }

#[derive(Serialize)]
struct News { asks: Vec<Ask>, field: Option<Field>, clip: Option<warren_core::app::Clip>, /// small ones that go round without a sound
    flicks: Vec<warren_core::app::Clip>, /// how the page that carries sound and moving pictures should be, when it is another than last time (engine/live/src/wire.ts, `Want`): JSON, as it is handed on
    live: Option<String>, /// the same for the page that plays what is on together (`Show` there)
    show: Option<String>, films: Vec<usize>, wants: Vec<(u32, String)> }
/// What the shell should do now. Give the string back to `warren_drop`.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_news(h: H) -> *mut c_char {
    let a = &mut unsafe { &mut *h }.app;
    give(serde_json::to_string(&News { asks: a.asks(), field: a.field(), clip: a.clip(), flicks: a.flicks(), live: a.live().and_then(|l| serde_json::to_string(&l).ok()), show: a.on_show().and_then(|l| serde_json::to_string(&l).ok()), films: a.films(), wants: a.wants() }).unwrap_or_default())
}
/// Every room as it is now, for saving.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_house(h: H) -> *mut c_char { give(unsafe { &*h }.app.saved()) }
/// The answer to an `ask` that was a call or an upload: its number, the server's status (0: none came), what it said.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_answer(h: H, id: u32, status: u32, body: *const c_char) { unsafe { (*h).app.answer(id, status, word(body)) } }
/// The open line to the server came up, or went down by itself.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_socket(h: H, on: bool) { unsafe { &mut *h }.app.socket(on) }
/// The server closed the line because the session is over (4001).
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_ended(h: H) { unsafe { &mut *h }.app.ended() }
/// Something the server said without being asked.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_heard(h: H, text: *const c_char) { unsafe { (*h).app.heard(word(text)) } }
/// Opens what an address of ours leads to: "/@name", "/chat/<id>", "/settings"… (a link, a notification)
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_go(h: H, path: *const c_char) { unsafe { (*h).app.go(word(path)) } }
/// How the song goes: seconds into it, its length (0: unknown), whether it can be heard.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_song(h: H, at: f32, length: f32, playing: bool) { unsafe { &mut *h }.app.song(at, length, playing) }
/// What the check that somebody is a person gave; empty when it did not.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_human(h: H, token: *const c_char) { unsafe { (*h).app.human(word(token)) } }
/// Time goes by while nobody can see the window: nothing is painted.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_idle(h: H, dt: f32) { unsafe { &mut *h }.idle(dt) }
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_drop(s: *mut c_char) { if !s.is_null() { drop(unsafe { CString::from_raw(s) }) } }
/// The names of the worlds, in the order their numbers mean.
#[unsafe(no_mangle)] pub extern "C" fn warren_worlds() -> *mut c_char { give(serde_json::to_string(&Host::worlds()).unwrap_or_default()) }
/// The same picture as bytes, for a test to look at: `out` holds w x h x 4 at the size last given to `warren_resize`.
#[unsafe(no_mangle)] pub unsafe extern "C" fn warren_pixels(h: H, out: *mut u8, n: usize) -> bool {
    let (_, _, px) = unsafe { &mut *h }.pixels();
    if px.len() != n { return false; }
    unsafe { std::ptr::copy_nonoverlapping(px.as_ptr(), out, n) };
    true
}
