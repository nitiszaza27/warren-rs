//! The window and what happens in it: touches, keys and words go to the engine, what it asks for is done. No layout, no looks.
use crate::{Back, Clock, Set, carry::{self, Pages, Which}, drive::{Drive, Step}, ears::{Ears, Wish}, line::Line, note, pics::{self, Hands, Pic}, place::Place, reel::Reel, say, sound::Sound, speaks, sys};
use std::{collections::{HashMap, VecDeque}, fs, path::{Path, PathBuf}, sync::Arc, thread::JoinHandle, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};
use warren_core::app::{App, Ask, House, bar, caption::{Caption, Knob}};
use warren_host::{Brush, Host, instance};
use winit::{application::ApplicationHandler, dpi::{LogicalPosition, LogicalSize, PhysicalPosition}, event::{ElementState, Ime, KeyEvent, MouseButton, MouseScrollDelta, StartCause, TouchPhase, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoopProxy}, keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey}, window::{CursorIcon, Fullscreen, Theme, UserAttentionType, Window, WindowId}};

/// How long the window is painted at full pace after the last thing that moved or was touched, and how often it is looked at after that.
const AWAKE: Duration = Duration::from_millis(400);
/// The house is written this long after the first change, not after the last: whoever goes on moving things loses no more than this.
const SOON: Duration = Duration::from_millis(250);
const DROWSY: Duration = Duration::from_millis(100);
const ASLEEP: Duration = Duration::from_millis(250);
/// Only the film behind a page moves, or its water: no more often than a film has pictures. (A new one asks to be painted at once.)
const FILM: Duration = Duration::from_millis(33);
/// Behind everything, or put away: nothing is painted, but what the server says still arrives.
const HIDDEN: Duration = Duration::from_millis(500);
/// What a song of theirs may be, as its name here ends.
const SONGS: [&str; 3] = [".mp3", ".m4a", ".wav"];
/// Reads a song they chose, keeps the sound of it, and says how that went.
fn tape(from: &Path, home: &Path, back: &EventLoopProxy<Back>) {
    let say = |r| { let _ = back.send_event(Back::Tape(r)); }; if fs::metadata(from).is_ok_and(|m| m.len() > 200 << 20) { return say(Err("long")); } say(Err("coming"));
    let name = from.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(); let Some(t) = fs::read(from).ok().and_then(|d| warren_core::tape::clean(&d, &name)) else { note("a file that is no song"); return say(Err("bad")) };
    if t.data.len() > warren_core::tape::MOST { return say(Err("long")); } let key = format!("my-{}.{}", crate::random(), t.kind); say(if crate::write(&home.join(&key), &t.data).is_ok() { Ok([key, t.title, t.by]) } else { Err("bad") });
}
const MAC: bool = cfg!(target_os = "macos");
/// A window that has nothing to show by then stands there all the same, so that nobody presses the icon again.
const EMPTY: Duration = Duration::from_millis(400);
/// A line of a menu.
pub struct Row { pub t: String, pub on: bool, pub tick: bool }

/// The typefaces as they lie on the disk: what nobody reads of them never comes into memory.
type Fonts = Vec<(String, memmap2::Mmap)>;
/// A picture on its way: what makes it ready, and gives its name.
type Making = Box<dyn FnOnce() -> Made + Send>;
/// What became of something that was chosen.
pub enum Made { Photo(String), /// its still, how that is shaped, how long it runs and the film itself
    Clip { key: String, shape: f32, seconds: f32, film: String }, Paper { key: String, name: String, kind: String, size: u64 }, Large, Nothing }
/// Nothing here makes a film smaller: it goes as it is, with its first picture as the still, and no larger than any other file.
fn made(p: &Path, home: &Path, back: &EventLoopProxy<Back>) -> Made {
    let size = fs::metadata(p).map_or(0, |m| m.len()); let photo = |d: &[u8]| pics::keep(d, home).map_or(Made::Nothing, |k| Made::Photo(pics::shaped(k, home))); let end = p.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).filter(|e| e.bytes().all(|b| b.is_ascii_alphanumeric())).unwrap_or("bin".into());
    if ["jpg", "jpeg", "png", "webp", "gif", "bmp", "avif", "heic", "heif", "tif", "tiff"].contains(&end.as_str()) { return fs::read(p).map_or(Made::Nothing, |d| photo(&d)); } if size > 25 << 20 { return Made::Large; } let Ok(d) = fs::read(p) else { return Made::Nothing }; if d.is_empty() { return Made::Nothing; }
    let key = format!("my-{}", crate::random());
    if let Some(seconds) = warren_core::app::runs(&d) && let Some(mut f) = sys::Film::open(p, back, 0.0) {
        f.run(true); let (mut one, till) = (None, Instant::now() + Duration::from_secs(4)); while one.is_none() && Instant::now() < till { std::thread::sleep(Duration::from_millis(20)); f.take(|w, h, row, px| one = Some((w as usize, h as usize, px.chunks_exact(row as usize).flat_map(|l| l[..w as usize * 4].chunks_exact(4).flat_map(|p| [p[2], p[1], p[0], 255])).collect::<Vec<u8>>()))); }
        if let Some((w, h, px)) = one && h > 0 && let Some(still) = pics::keep_raw(w, h, px, home) { let film = format!("{still}.mp4"); if crate::write(&home.join(&film), &d).is_ok() { return Made::Clip { key: still, shape: w as f32 / h as f32, seconds, film }; } }
    }
    let key = format!("{key}.{end}"); if crate::write(&home.join(&key), &d).is_err() { return Made::Nothing; } let kind = match end.as_str() { "mp3" => "audio/mpeg", "m4a" => "audio/mp4", "wav" => "audio/wav", "flac" => "audio/flac", "ogg" => "audio/ogg", "mp4" => "video/mp4", "webm" => "video/webm", "pdf" => "application/pdf", "txt" => "text/plain", "zip" => "application/zip", _ => "application/octet-stream" };
    Made::Paper { key, name: p.file_name().map_or("file".into(), |n| n.to_string_lossy().into_owned()), kind: kind.into(), size }
}
/// A name somebody gave a file, as one Windows can have: nothing that leads elsewhere, and none of its own words for things that are no files.
fn safe_name(n: &str) -> String {
    let t: String = n.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '-' } else { c }).collect(); let t = t.trim_matches(|c: char| c == '.' || c == ' '); let stem = t.split('.').next().unwrap_or("").to_ascii_uppercase(); let taken = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL") || stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")); if t.is_empty() { "file".into() } else if taken { format!("-{t}") } else { t.into() }
}
pub struct Shell {
    set: Set, back: EventLoopProxy<Back>, begun: Instant, window: Option<Arc<Window>>, host: Option<Host>, app: Option<App>, line: Line, hands: Hands, sound: Option<Sound>, films: HashMap<usize, sys::Film>, reel: Reel, fonts: Option<JoinHandle<Fonts>>, worlds: Vec<&'static str>, ears: Option<Ears>, pages: Option<Box<dyn Pages>>, clip: Option<arboard::Clipboard>, /// a test leaves the clipboard of whoever works on this machine alone: it has one of its own
    apart: String, /// pictures being made ready, the first of them now; files that were let go over the window, which are told of one by one
    adding: VecDeque<Option<Making>>, fallen: Vec<PathBuf>,
    // when: the last step, the last touch or change, the next step, what was put off
    last: Instant, awake: Instant, next: Instant, pace: Option<Duration>, told: Option<Instant>, ahead: Option<i32>, save: Option<Instant>, saving: Option<std::thread::JoinHandle<()>>, human: Option<Instant>, /// the window has the whole screen because of a film, and goes back with it
    grew: bool, crowded: bool, /// where it was when it was closed
    was: Option<Place>, /// there is nothing to paint with, since when; what came meanwhile; how often that happened lately
    lost: Option<Instant>, held: Vec<Back>, falls: Vec<Instant>, /// a test: so many tries to come back fail
    fails: u32, /// the processor paints: there is no card
    slow: bool, /// what paints is being made: may it be the processor, and what was wrong with the last one
    making: bool, any: bool, why: String, /// since when nobody can see the window
    gone: Option<Instant>, /// the window is there; it has had its first picture; it is minimised; it was closed, and Warren goes on by the clock
    stands: bool, shown: bool, hidden: bool, away: bool, /// does it, when the window is closed? Nothing: nobody has closed it yet, and it is said the first time
    stays: Option<bool>, front: bool,
    // the hand: where it is, what it holds, how often it pressed here in a row
    at: [f32; 2], holds: Hold, press: (Instant, [f32; 2], u32), finger: Option<u64>, fingers: bool, /// when a photo was last let go over the window
    fell: Option<Instant>, wheel: [f32; 2], rolls: Option<Instant>, mods: ModifiersState, over: Option<Knob>, down: Option<Knob>,
    ime: bool, /// a test that presses keys itself
    presses: bool, place: [f32; 4], badge: u32, inbox: VecDeque<(u32, String, Option<Pic>)>, drive: Option<Drive>, pub frames: u32 }
#[derive(Clone, Copy, PartialEq)]
enum Hold { Nothing, App, Words, /// a finger on the window's upper edge, and where on the window it is
    Bar([f32; 2]) }

impl Shell {
    pub fn new(set: Set, back: EventLoopProxy<Back>, begun: Instant) -> Shell {
        let d = set.things.join("fonts"); let fonts = std::thread::spawn(move || { let mut v: Fonts = fs::read_dir(d).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "ttf")).filter_map(|p| Some((p.file_stem()?.to_str()?.to_string(), unsafe { memmap2::Mmap::map(&fs::File::open(&p).ok()?) }.ok()?))).collect(); v.sort_by(|a, b| a.0.cmp(&b.0)); v });
        let line = Line::new(&set, back.clone()); let now = Instant::now(); let drive = set.drive.as_deref().map(Drive::new);
        Shell { line, back, begun, ahead: None, window: None, host: None, app: None, hands: Hands::new(), sound: None, films: HashMap::new(), reel: Reel::default(), fonts: Some(fonts), worlds: Host::worlds(), ears: None, pages: None, grew: false, clip: None, apart: String::new(), adding: VecDeque::new(), fallen: vec![], last: now, awake: now, next: now, pace: None, told: None, save: None, saving: None, human: None, crowded: false, was: None, lost: None, held: vec![], falls: vec![], fails: 0, slow: false, making: false, any: true, why: String::new(), gone: None, stands: false, shown: false, hidden: false, away: false, stays: fs::read_to_string(set.home.join("clock.txt")).ok().map(|t| t.trim() != "0"), front: drive.is_some(),
            at: [-1.0; 2], holds: Hold::Nothing, press: (now, [-99.0; 2], 0), finger: None, fingers: false, fell: None, wheel: [0.0; 2], rolls: None, mods: ModifiersState::empty(), over: None, down: None, ime: false, presses: false, place: [0.0; 4], badge: 0, inbox: VecDeque::new(), drive, frames: 0, set }
    }
    /// Is everything there that came with the app? Without its letters and pictures it is a black window that says nothing.
    pub fn whole(things: &Path) -> bool { ["house.json", "fonts/inter-400.ttf", "fonts/thai-400.ttf"].iter().all(|f| things.join(f).is_file()) && ["photos", "era", "worlds"].iter().all(|d| fs::read_dir(things.join(d)).is_ok_and(|mut d| d.next().is_some())) }
    fn house(&self) -> PathBuf { self.set.home.join("house.json") }
    /// The house as it was saved, with newer neighbours if there are any; the sample the first time.
    fn read_house(&self) -> Option<House> {
        let read = |p: &Path| fs::read_to_string(p).ok().and_then(|t| serde_json::from_str::<House>(&t).ok()).filter(|h| !h.rooms.is_empty()); let (mine, sample) = (read(&self.house()), read(&self.set.things.join("house.json")));
        // a house that cannot be read may still be the only copy of somebody's room
        if mine.is_none() && self.house().exists() { let _ = fs::copy(self.house(), self.set.home.join("house.unread.json")); }
        match (mine, sample) { (Some(h), Some(s)) => Some(h.renew(s)), (h, s) => h.or(s) }
    }

    // ---- opening
    /// WARREN_TIMES=1 says how long each part of opening took.
    fn mark(&self, what: &str) { if std::env::var_os("WARREN_TIMES").is_some() { println!("{:5} ms {what}", self.begun.elapsed().as_millis()); } }
    fn open(&mut self, lp: &ActiveEventLoop) -> Result<(), String> {
        self.mark("the loop"); let screen = lp.primary_monitor().or_else(|| lp.available_monitors().next()); let free = screen.map_or(LogicalSize::new(1280.0, 800.0), |m| m.size().to_logical::<f64>(m.scale_factor()));
        // the pages were made for a full screen: as much of it as there is
        let size = self.set.size.map_or(LogicalSize::new((free.width - 40.0).min(1470.0), (free.height - 90.0).min(920.0)), |[w, h]| LogicalSize::new(w, h)); let min = if self.drive.is_some() { LogicalSize::new(200.0, 200.0) } else { LogicalSize::new(380.0, 560.0) };
        let mut a = Window::default_attributes().with_title("Warren").with_inner_size(size).with_min_inner_size(min).with_visible(false).with_position(LogicalPosition::new(((free.width - size.width) / 2.0).max(0.0), ((free.height - size.height) / 2.5).max(0.0)));
        a = sys::attributes(a, self.drive.is_some()); let w = Arc::new(lp.create_window(a).map_err(|e| e.to_string())?); sys::dress(&w, &self.back, self.set.bare); self.ears = Some(Ears::new(lp, &w, &self.back));
        if self.set.size.is_none() && let Some(p) = fs::read_to_string(self.set.home.join("place.txt")).ok().and_then(|t| Place::read(&t)) { sys::put(&w, p); self.was = Some(p); }
        self.window = Some(w); self.mark("a window"); let house = self.read_house().ok_or("the app's own files are missing")?; self.mark("the house"); self.app = Some(App::new(house)); self.mark("the app"); self.line.tidy(); self.paint(0, true); Ok(())
    }
    /// There is something to paint with, for the first time.
    fn opened(&mut self, lp: &ActiveEventLoop) {
        self.mark("the graphics card");
        if let Some(h) = &mut self.host { if let Some(f) = self.fonts.take().and_then(|f| f.join().ok()) { for (id, d) in f { h.font(&id, d); } } if self.set.bare { h.app.corner = [86.0, 0.0]; } else { h.app.caption(Caption::default()); } h.app.words_own(sys::blink(), sys::accent()); }
        self.mark("the letters"); let back = self.back.clone(); self.pages = self.window.as_ref().and_then(|w| carry::open(w, move |which, text| { let _ = back.send_event(Back::Page { which, text }); })); if let Some(h) = &mut self.host { h.app.keyed(if MAC { "⌘K" } else { "Ctrl K" }); h.app.carries(self.pages.is_some()); } self.manner(None); self.clock(Instant::now());
        self.fit(); self.catch_up(lp); self.step(lp);
    }
    /// The window comes up, in the colour the app stands on while there is no picture yet.
    fn stand(&mut self) {
        if std::mem::replace(&mut self.stands, true) { return; } let Some(w) = &self.window else { return }; let full = self.was.is_some_and(|p| p.full); if self.host.is_none() { sys::ground(w, Some(bar::ground(self.dark(None)))); }
        if full { w.set_maximized(true); } w.set_visible(true); if let Some(p) = self.was.filter(|_| !full) { sys::put(w, p); } if self.host.is_none() { sys::ground(w, Some(bar::ground(self.dark(None)))); note(&format!("the window stands after {} ms", self.begun.elapsed().as_millis())); } if self.drive.is_none() { sys::come_forward(w); }
    }
    /// Finds something to paint with: the graphics card, the same one spoken to another way, and at last the processor itself.
    /// `any`: also the processor, which is there when no card is. It is made on a thread of its own, from the `from`th way on (`Back::Brush` says
    /// what came of it): a card's shaders may take a second, and a window that does not answer looks broken.
    fn paint(&mut self, from: usize, any: bool) {
        (self.making, self.any) = (true, any); if self.fails > 0 { self.fails -= 1; self.why = "a test".into(); return self.no_brush(); }
        let Some(w) = self.window.clone() else { return }; let (lw, lh, px) = self.measure().unwrap_or((380.0, 560.0, 1.0)); let late = std::env::var("WARREN_SLOW").ok().and_then(|t| t.parse().ok()).map(Duration::from_millis);
        for (n, (way, slow)) in sys::ways().into_iter().enumerate().skip(from).filter(|w| any || !w.1.1) {
            let i = instance(way); let surface = match i.create_surface(w.clone()) { Ok(s) => s, Err(e) => { self.why = e.to_string(); continue } }; let back = self.back.clone();
            std::thread::spawn(move || {
                if let Some(t) = late { std::thread::sleep(t); }
                let made = pollster::block_on(async {
                    let ask = wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::LowPower, force_fallback_adapter: slow, compatible_surface: Some(&surface), ..Default::default() };
                    let card = i.request_adapter(&ask).await.map_err(|e| e.to_string())?; let info = card.get_info(); if info.device_type == wgpu::DeviceType::Cpu && !slow { return Err("no card".into()); } let name = format!("{} ({:?})", info.name, info.backend);
                    Host::brush(card, Some(surface), lw, lh, px).await.map(|b| (b, name.clone())).map_err(|e| format!("{name}: {e}"))
                }); let _ = back.send_event(Back::Brush { way: n, slow, made: Box::new(made) });
            }); return;
        }
        self.no_brush();
    }
    fn brushed(&mut self, lp: &ActiveEventLoop, way: usize, slow: bool, made: Result<(Brush, String), String>) {
        let (w, h, px) = self.measure().unwrap_or((380.0, 560.0, 1.0)); let app = &mut self.app;
        match made.and_then(|(b, name)| pollster::block_on(b.take_up(|| app.take().expect("an app to paint"), w, h, px)).map(|h| (h, name.clone())).map_err(|e| format!("{name}: {e}"))) {
            Ok((h, name)) => { note(&format!("painting on {name}")); h.forgive(|e| note(&format!("the graphics card: {e}"))); (self.slow, self.making, self.host) = (slow, false, Some(h)); if let Some(h) = &mut self.host { h.app.front(self.front); h.app.ticks = Some(|| SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)); } match self.lost.take() { None => self.opened(lp), Some(since) => { self.last = Instant::now(); note(&format!("painting again after {} ms", since.elapsed().as_millis())); self.fit(); self.wake(); self.catch_up(lp); } } }
            Err(e) => { note(&e); self.why = e; self.paint(way + 1, self.any); }
        }
    }
    /// No way of painting is left: tried again in a while (`regain`), and said when there never was one.
    fn no_brush(&mut self) { self.making = false; self.next = Instant::now() + Duration::from_millis(400); }
    /// The graphics card went away: a new driver, a laptop that changed from one to the other, a machine that slept. The app is taken out of
    /// what painted it, and everything of the old card let go before anybody asks for another.
    fn lose(&mut self) {
        note("the graphics card went away"); self.save_now(false); let Some(h) = self.host.take() else { return }; self.app = Some(h.end()); let now = Instant::now(); self.lost = Some(now); self.next = now; self.falls.retain(|t| now - *t < Duration::from_secs(60)); self.falls.push(now);
        if let Some(n) = self.window.as_ref().map(Arc::strong_count).filter(|n| *n > 1) { note(&format!("{} still hold on to the window", n - 1)); }
    }
    /// Another card, or the same once it is back: asked for a few times a second, while the window stands there as it was. A driver takes its
    /// time to be put in; only after a while does the processor paint.
    fn regain(&mut self, lp: &ActiveEventLoop) {
        if self.making { return; }
        let Some(since) = self.lost else { note(&self.why); sys::say_so(&say("เครื่องนี้แสดงภาพไม่ได้ ลองอัปเดตไดรเวอร์การ์ดจอแล้วเปิดใหม่", "This PC cannot draw the pages. Update its graphics driver and open Warren again.")); return lp.exit(); };
        let out = since.elapsed(); let often = self.falls.len() > 5; if often || out > Duration::from_secs(90) { note(if often { "it goes away again and again" } else { &self.why }); sys::say_so(&say("การ์ดจอหายไป เปิด Warren ใหม่อีกครั้ง", "The graphics card went away. Open Warren again.")); return lp.exit(); }
        self.paint(0, self.slow || out > Duration::from_secs(8));
    }
    /// What came while there was nobody to tell.
    fn catch_up(&mut self, lp: &ActiveEventLoop) { for b in std::mem::take(&mut self.held) { self.user_event(lp, b); } }
    fn dark(&self, theme: Option<Theme>) -> bool { std::env::var("WARREN_DARK").map_or_else(|_| theme.or_else(|| self.window.as_ref().and_then(|w| w.theme())) == Some(Theme::Dark), |d| d == "1") }
    fn manner(&mut self, theme: Option<Theme>) {
        let dark = self.dark(theme); if let Some(h) = &mut self.host { h.app.manner(speaks(), dark); h.app.still(sys::still()); }
    }
    /// How big the window is, and how many pixels a point has on the screen it is on. Nothing: it is minimised.
    fn measure(&self) -> Option<(f32, f32, f32)> {
        if let (Some(px), Some([w, h])) = (self.set.scale, self.set.size) { return Some((w as f32, h as f32, px)); }
        let w = self.window.as_ref()?; let (s, px) = (w.inner_size(), w.scale_factor() as f32); (s.width > 0 && s.height > 0).then(|| (s.width as f32 / px, s.height as f32 / px, px))
    }
    fn fit(&mut self) {
        let Some((w, h, px)) = self.measure() else { self.hidden = true; return }; self.hidden = false; self.pace = None; if let Some(host) = &mut self.host { host.resize(w, h, px, [0.0; 2]); } if let Some(p) = &mut self.pages { p.fit(w, h); }
    }

    // ---- time
    fn wake(&mut self) { self.awake = Instant::now() + AWAKE; self.next = self.next.min(Instant::now()); }
    fn clock(&mut self, now: Instant) {
        if self.told.is_some_and(|t| now - t < Duration::from_millis(900)) { return; } self.told = Some(now); let Some(h) = &mut self.host else { return };
        match self.set.still { Some(ms) => h.app.clock(ms, 420), None => { let ahead = sys::minutes_ahead(); if self.ahead.replace(ahead) != Some(ahead) { h.app.zone(&sys::zone()); } h.app.clock(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64), ahead) } }
    }
    /// One picture, if anything moved, and what the engine wants after it.
    fn step(&mut self, lp: &ActiveEventLoop) {
        let now = Instant::now(); let dt = (now - self.last).as_secs_f32(); self.last = now; self.clock(now); if self.host.as_ref().is_some_and(Host::gone) { self.lose(); return self.regain(lp); }
        if !self.fallen.is_empty() { let all = std::mem::take(&mut self.fallen); self.add(all); } self.deliver(now); self.roll(dt); let (full, away) = self.window.as_ref().map_or((false, true), |w| (w.is_maximized(), sys::unseen(w))); let seen = !self.away && ((!self.hidden && !away) || self.drive.is_some()); let (over, held) = sys::knobs().unwrap_or((self.over, self.down.is_some() && self.down == self.over));
        let Some(h) = &mut self.host else { return }; if !self.set.bare { h.app.caption(Caption { over, held, full }); }
        let mut film = false; if seen { for (i, f) in &mut self.films { f.take(|w, hi, row, px| h.painter.film_bytes(*i as u32, w, hi, px, row, wgpu::TextureFormat::Bgra8Unorm)); } self.reel.turn(h, self.drive.is_some() || std::env::var_os("WARREN_MUTE").is_some()); if dt > 0.05 { h.idle(dt - 0.05); } let was = h.shown(); let moving = h.frame(dt.min(0.05)); let painted = h.shown() != was; if moving { self.awake = self.awake.max(now + AWAKE); } self.frames += u32::from(painted); film = painted && !moving; self.gone = None; if let Some(e) = &mut self.ears && let Some(h) = &mut self.host { let px = self.window.as_ref().map_or(1.0, |w| w.scale_factor()); e.tell(&mut h.app, painted, px); } } else {
            // out of sight for a while: what is not on the window is let go, and comes again when it is wanted
            h.idle(dt); if now - *self.gone.get_or_insert(now) > Duration::from_secs(20) { self.gone = Some(now + Duration::from_secs(1 << 30)); h.ease(); }
        }
        self.serve(now);
        if !self.shown && seen { self.shown = true; self.stand(); if let Some(w) = &self.window { sys::ground(w, None); sys::clock(w, Some(self.badge)); } self.mark("the first picture"); note(&format!("open after {} ms", self.begun.elapsed().as_millis())); }
        // when to look again: at the next picture of the screen while something moves, now and then when nothing does
        let window = &self.window; let pace = *self.pace.get_or_insert_with(|| window.as_ref().and_then(|w| w.current_monitor()).and_then(|m| m.refresh_rate_millihertz()).map_or(Duration::from_micros(16_666), |r| Duration::from_secs_f64(1000.0 / f64::from(r.max(30_000)))));
        self.next = if !seen { now + HIDDEN } else if now < self.awake { now + pace } else if film { now + FILM } else if now < self.awake + Duration::from_secs(8) { now + DROWSY } else { now + ASLEEP };
    }
    /// Pictures that came, as many as there is time for before the next one is due.
    fn deliver(&mut self, now: Instant) {
        let Some(h) = &mut self.host else { return }; while let Some((id, key, pic)) = self.inbox.pop_front() { match pic { Some(p) => { h.photo(id, p.w, p.h, &p.px); self.awake = now + AWAKE; } None if key.starts_with('/') || key.starts_with("https:") => h.app.missed(id), None => note(&format!("no picture: {key}")) } if now.elapsed() > Duration::from_millis(5) { break; } }
        if self.save.is_some_and(|t| now >= t) { self.save_now(false); } if self.human.is_some_and(|t| now >= t) { self.human = None; if let Some(h) = &mut self.host { h.app.human(""); } }
    }
    /// Written beside the painting, one after another; `wait` for it when the next thing is the end, or needs it.
    fn save_now(&mut self, wait: bool) {
        self.save = None; let Some(h) = &self.host else { return }; let (p, d) = (self.house(), h.app.saved()); if let Some(t) = self.saving.take() { let _ = t.join(); }
        let t = std::thread::spawn(move || if let Err(e) = crate::write_sure(&p, d.as_bytes()) { note(&format!("the house was not saved: {e}")); }); if wait { let _ = t.join(); } else { self.saving = Some(t); }
    }
    /// Looked at, or not any more: what is still to be written does not wait for whoever may not come back.
    fn facing(&mut self, on: bool) { self.front = on; if let Some(h) = &mut self.host { h.app.front(on); } if !on && self.save.is_some() { self.save_now(false); } }

    // ---- what the engine asks for
    fn serve(&mut self, now: Instant) {
        let Some(h) = &mut self.host else { return }; let (asks, films, wants, clip, flicks) = (h.app.asks(), h.app.films(), h.app.wants(), h.app.clip(), h.app.flicks()); self.reel.take(clip, flicks, &self.line, &self.back, &self.set.home); let any = !asks.is_empty() || !wants.is_empty();
        if let Some(p) = &mut self.pages { if let Some(t) = h.app.live().and_then(|l| serde_json::to_string(&l).ok()) { p.live(&t); } if let Some(t) = h.app.on_show().and_then(|l| serde_json::to_string(&l).ok()) { p.show(&t); } }
        for i in &films { if !self.films.contains_key(i) && let Some(f) = self.worlds.get(*i).and_then(|id| sys::Film::open(&self.set.things.join(format!("worlds/{id}.mp4")), &self.back, 0.0)) { self.films.insert(*i, f); } } for (i, f) in &mut self.films { f.run(films.contains(i) && !self.hidden && !self.away); }
        for (id, key) in wants { self.fetch(id, key); } for a in asks { self.ask(a, now); } if any { self.awake = now + AWAKE; }
        // the words being typed: may an input method help, and where does it show what it offers
        let (Some(h), Some(w)) = (&self.host, &self.window) else { return }; let f = h.app.field(); let ime = f.as_ref().is_some_and(|f| !f.secret && (h.app.words_held() || f.id != "word")); if ime != self.ime { self.ime = ime; w.set_ime_allowed(ime); }
        if ime && let Some(r) = h.app.words_caret().or(f.map(|f| [f.x, f.y, 1.0, f.h])) && r != self.place { self.place = r; w.set_ime_cursor_area(LogicalPosition::new(f64::from(r[0]), f64::from(r[1])), LogicalSize::new(f64::from(r[2]), f64::from(r[3]))); }
    }
    fn ask(&mut self, a: Ask, now: Instant) {
        let Some(h) = &mut self.host else { return };
        match a {
            Ask::Save => self.save = self.save.or(Some(now + SOON)),
            Ask::Forget => { self.save_now(true); self.line.forget(); if let Ok(kept) = fs::read_to_string(self.house()) { tidy(&self.set.home, &kept); } }
            Ask::Focus => h.app.words_hold(true), Ask::Blur => h.app.words_hold(false), Ask::Lang { lang } => crate::chose(&self.set.home, &lang), Ask::Pick { from: "song", .. } => self.pick_song(), Ask::Pick { most, files, .. } => self.pick(most, files), Ask::Paper { url, name, keep } => self.paper(url, name, keep),
            Ask::Ring { who, text, path } => if !self.front { if let Some(w) = self.window.as_ref().filter(|_| !self.away) { w.request_user_attention(Some(UserAttentionType::Informational)); } sys::toast(&who, &text, &format!("warren:/{path}")); },
            Ask::Badge { n } => { self.badge = n; if let Some(w) = &self.window { sys::badge(w, n); if self.shown { sys::clock(w, Some(n)); } } }
            Ask::Open { url } => if let Ok(u) = self.set.base.join(&url) { self.away(&u); },
            Ask::Call { id, method, path, body } => self.line.call(id, &method, &path, body),
            Ask::Upload { id, kind, key, name, cut } => { let f = self.file(&key); self.line.upload(id, kind, f, name, cut); }
            Ask::Socket { on } => self.line.socket(on), Ask::Tell { text } => self.line.tell(text),
            Ask::Song { url, play, at } => { let (line, back, things, home, mute) = (&self.line, &self.back, &self.set.things, &self.set.home, self.drive.is_some() || std::env::var_os("WARREN_MUTE").is_some()); self.sound.get_or_insert_with(|| Sound::new(line.clone(), back.clone(), things.clone(), home.clone(), mute)).play(url, play, at); }
            Ask::Copy { text } => self.copy(text),
            Ask::Share { url, text } => { let u = self.set.base.join(&url).map_or(url, String::from); if !self.window.as_ref().is_some_and(|w| sys::share(w, &u, &text)) { self.copy(u); } }
            // where this machine is the server nobody has to prove anything
            Ask::Human => if matches!(self.set.base.host_str(), Some("localhost" | "127.0.0.1")) { h.app.human("local"); } else if let Ok(u) = self.set.base.join("/human?app=1") { self.human = Some(now + Duration::from_secs(180)); self.away(&u); },
            Ask::Card { id, rev, good, n, path, w, h: high } => { let px = h.card(n); let line = self.line.clone(); self.hands.take(move || line.card(id, &path, rev, crate::pics::card(px, [w, high], good as u8))); }
            // Windows shows notifications without being asked first
            // (nothing here carries a voice yet, so nobody is sent to allow the microphone)
            Ask::Hand { text } => if let Some(p) = &mut self.pages { p.hand(&text); },
            Ask::Whole { on } => if let Some(w) = &self.window && on != w.fullscreen().is_some() && (on || self.grew) { self.grew = on; w.set_fullscreen(on.then_some(Fullscreen::Borderless(None))); },
            Ask::Tick | Ask::Notify | Ask::At { .. } | Ask::Allow { .. } | Ask::Route | Ask::Bar { .. } | Ask::Icon { .. } => {}
        }
    }
    /// Something for the browser, and nothing but a web page.
    fn away(&self, u: &reqwest::Url) { if matches!(u.scheme(), "http" | "https" | "mailto") { if self.drive.is_some() { println!("open {u}"); } else { sys::open(u.as_str()); } } }
    /// Where a picture is on this machine.
    /// (how it is shaped, behind the #, is not part of its name)
    fn file(&self, key: &str) -> PathBuf { let key = if key.starts_with("my-") { key.split('#').next().unwrap_or(key) } else { key }; if key.starts_with("my-") && SONGS.iter().any(|e| key.ends_with(e)) && !key.contains(['/', '\\', ':']) { return self.set.home.join(key); }
        let plain = !key.contains("..") && !key.contains('\\') && !key.contains(':'); let t = &self.set.things; if !plain { return PathBuf::new(); }
        if let Some(k) = key.strip_prefix("scene/") { t.join(format!("worlds/{k}.jpg")) } else if key.starts_with("era/") { t.join(key) } else if key.starts_with("my-") { self.set.home.join(if key.contains('.') { key.into() } else { format!("{key}.jpg") }) } else { t.join(format!("photos/{key}.jpg")) }
    }
    fn fetch(&self, id: u32, key: String) {
        let back = self.back.clone(); let give = move |key: String, pic| { let _ = back.send_event(Back::Photo { id, key, pic }); };
        if let Some((e, n)) = key.strip_prefix("emoji:").map(|e| (e, 96)).or_else(|| key.strip_prefix("emoji+:").map(|e| (e, 320))) { let e = e.to_string(); return self.hands.take(move || give(key, sys::emoji(&e, n))); }
        if key.starts_with('/') || key.starts_with("https://") { let hands = self.hands.clone(); let k = key.clone(); return self.line.get(&k, move |d| match d { Some(d) => hands.take(move || { let p = pics::read(&d, Some(1400)); if p.is_none() { note("a picture came that cannot be read"); } give(key, p.or(Some(Pic { w: 1, h: 1, px: vec![0; 4] }))); }), None => give(key, None) }); }
        let (f, max) = (self.file(&key), if key.starts_with("era/") { None } else if key.starts_with("scene/") { Some(1920) } else { Some(1400) }); self.hands.take(move || { let p = fs::read(f).ok().and_then(|d| pics::read(&d, max)); give(key, p); });
    }
    /// The song of their page. What is kept and sent has only the sound in it (engine/core/src/tape.rs).
    fn pick_song(&self) { let mut d = rfd::AsyncFileDialog::new().add_filter(say("เพลง", "Songs"), &["mp3", "m4a", "wav"]); if let Some(w) = &self.window { d = d.set_parent(&**w); } let (f, back, home) = (d.pick_file(), self.back.clone(), self.set.home.clone()); std::thread::spawn(move || if let Some(f) = pollster::block_on(f) { tape(f.path(), &home, &back); }); }
    fn pick(&self, most: u32, files: bool) {
        let mut d = rfd::AsyncFileDialog::new(); d = if files { d.add_filter(say("ทุกไฟล์", "All files"), &["*"]) } else { d.add_filter(say("รูปกับคลิป", "Pictures and clips"), &["jpg", "jpeg", "png", "webp", "gif", "bmp", "avif", "heic", "heif", "tif", "tiff", "mp4"]) }; if let Some(w) = &self.window { d = d.set_parent(&**w); }
        let (f, back) = (d.pick_files(), self.back.clone()); std::thread::spawn(move || { let v = pollster::block_on(f).unwrap_or_default(); let _ = back.send_event(Back::Files(v.iter().take(most as usize).map(|f| f.path().to_path_buf()).collect())); });
    }
    /// A file somebody sent, in Downloads. It is marked as one that came from somebody (Windows asks before anything in it runs), and what is only to be looked at or heard is opened.
    fn paper(&self, url: String, name: String, keep: bool) {
        let (back, driven) = (self.back.clone(), self.drive.is_some()); let to = if driven { self.set.home.clone() } else { sys::downloads() }; let put = move |d: Option<Vec<u8>>| { let how = d.and_then(|d| {
            let n = safe_name(&name); let (stem, end) = n.rsplit_once('.').map_or((n.clone(), String::new()), |(a, b)| (a.into(), format!(".{b}"))); let mut f = to.join(&n); let mut k = 2; while f.exists() { f = to.join(format!("{stem} ({k}){end}")); k += 1; } fs::write(&f, d).ok()?; #[cfg(windows)] { let mut m = f.clone().into_os_string(); m.push(":Zone.Identifier"); let _ = fs::write(m, "[ZoneTransfer]\r\nZoneId=3\r\n"); }
            let shows = [".pdf", ".txt", ".mp3", ".m4a", ".wav", ".flac", ".ogg", ".mp4", ".webm", ".jpg", ".jpeg", ".png", ".gif", ".webp"].contains(&end.to_ascii_lowercase().as_str()); if !keep && shows { if driven { println!("open {}", f.display()); } else { sys::open(&f.to_string_lossy()); } return Some(2); } Some(1) }).unwrap_or(0); let _ = back.send_event(Back::Paper(how)); };
        if url.starts_with("my-") { let f = self.file(&url); std::thread::spawn(move || put(fs::read(f).ok())); } else { self.line.get(&url, put); }
    }
    /// Pictures to be made ready. The app holds their places from now on, so they come one after the other, as they were given.
    fn add(&mut self, all: Vec<PathBuf>) { let home = self.set.home.clone(); self.line_up(all.into_iter().take(10).map(|p| { let home = home.clone(); let back = self.back.clone(); Box::new(move || made(&p, &home, &back)) as Making }).collect()); }
    fn line_up(&mut self, all: Vec<Making>) { if let Some(h) = &mut self.host { h.app.photos_coming(all.len() as u32); } let idle = self.adding.is_empty(); self.adding.extend(all.into_iter().map(Some)); if idle { self.next_photo(); } }
    fn next_photo(&mut self) { if let Some(f) = self.adding.front_mut().and_then(Option::take) { let back = self.back.clone(); self.hands.take(move || { let _ = back.send_event(Back::Added(f())); }); } }
    fn clip(&mut self) -> Option<&mut arboard::Clipboard> { if self.clip.is_none() { self.clip = arboard::Clipboard::new().ok(); } self.clip.as_mut() }
    fn copy(&mut self, t: String) { if self.drive.is_some() { self.apart = t; } else if let Some(c) = self.clip() { let _ = c.set_text(t); } }
    fn paste(&mut self) {
        if self.drive.is_some() { if let Ok(i) = image::open(&self.apart) { let i = i.into_rgba8(); return self.pasted(i.width() as usize, i.height() as usize, i.into_raw()); } if let Some(h) = &mut self.host { h.app.words_in(&self.apart); } return; }
        let Some(c) = self.clip() else { return }; let files: Vec<PathBuf> = c.get().file_list().unwrap_or_default().into_iter().filter(|p| p.is_file()).collect(); if !files.is_empty() { return self.add(files); }
        if let Some(t) = c.get_text().ok().filter(|t| !t.is_empty()) { if let Some(h) = &mut self.host { h.app.words_in(&t); } return; }
        if let Some(i) = pics::careful(|| c.get_image().ok()) { self.pasted(i.width, i.height, i.bytes.into_owned()); }
    }
    fn pasted(&mut self, w: usize, h: usize, px: Vec<u8>) { let home = self.set.home.clone(); self.line_up(vec![Box::new(move || pics::keep_raw(w, h, px, &home).map_or(Made::Nothing, |k| Made::Photo(pics::shaped(k, &home))))]); }
    /// A link of ours, or a notification that was pressed: `warren://human?token=…`, `warren://chat/12`, `warren://@name`.
    fn go(&mut self, t: &str) {
        self.come_back(); let Some(h) = &mut self.host else { return }; let Some(p) = t.strip_prefix("warren:") else { return }; let p = p.trim_start_matches('/');
        if p == "human" || p.starts_with("human?") || p.starts_with("human/") { self.human = None; let k = p.split_once("token=").map_or("", |k| k.1.split('&').next().unwrap_or("")); h.app.human(&unescape(k)); } else if !p.is_empty() { h.app.go(&format!("/{}", unescape(p))); }
    }

    // ---- by the clock
    /// The window is closed. Whoever is signed in is still written to, and wants to hear of it: Warren goes on as an icon by the clock, unless
    /// that was switched off there, or there is no such place. Nothing is painted then.
    fn close(&mut self, lp: &ActiveEventLoop) {
        let Some(w) = &self.window else { return lp.exit() }; let inside = self.host.as_ref().map(|h| &h.app).or(self.app.as_ref()).is_some_and(App::is_in); if !inside || self.stays == Some(false) || !sys::clock(w, Some(self.badge)) { return lp.exit(); }
        self.keep_place(); self.away = true; if let Some(w) = &self.window { w.set_visible(false); } self.facing(false); self.mods = ModifiersState::empty(); (self.holds, self.down, self.finger) = (Hold::Nothing, None, None); if let Some(s) = &self.sound { s.play(String::new(), false, 0.0); }
        if self.stays.is_none() { self.stay(true); sys::toast(&say("Warren ยังเปิดอยู่ตรงข้างนาฬิกา", "Warren is still running, next to the clock"), &say("มีใครทักมาจะบอกตรงนี้ ถ้าจะปิดจริงๆ คลิกขวาที่ไอคอนแล้วกดออก", "You will hear when somebody writes. To close it for good, right-click its icon and choose Quit."), "warren:/"); }
    }
    fn stay(&mut self, on: bool) { self.stays = Some(on); let _ = crate::write(&self.set.home.join("clock.txt"), if on { b"1" } else { b"0" }); }
    fn come_back(&mut self) {
        let Some(w) = self.window.clone() else { return }; if std::mem::take(&mut self.away) { self.last = Instant::now(); w.set_visible(true); self.wake(); }
        if w.is_minimized() == Some(true) { w.set_minimized(false); } if self.drive.is_none() { sys::come_forward(&w); }
        // (the icon's menu may have had the keyboard given to the window while nobody could see it: then nothing says so now)
        let on = self.drive.is_some() || w.has_focus(); if on && !self.front { self.facing(true); }
    }
    fn by_clock(&mut self, lp: &ActiveEventLoop, what: Clock) {
        let Some(w) = self.window.clone() else { return }; match what {
            Clock::Open => self.come_back(), Clock::Again => { sys::clock(&w, Some(self.badge)); }
            Clock::Menu => { let plain = |t: String| Row { t, on: true, tick: false }; let all = [plain(say("เปิด Warren", "Open Warren")), Row { tick: self.stays != Some(false), ..plain(say("ปิดหน้าต่างแล้วยังรับข้อความ", "Keep receiving messages when the window is closed")) }, Row { on: false, ..plain(format!("Warren {}", env!("CARGO_PKG_VERSION"))) }, plain(say("ออก", "Quit"))]; let i = sys::menu(&w, &all, true); self.chosen(lp, i); }
        }
    }
    fn chosen(&mut self, lp: &ActiveEventLoop, i: Option<usize>) { match i { Some(0) => self.come_back(), Some(1) => self.stay(self.stays == Some(false)), Some(3) => lp.exit(), _ => {} } }
    fn keep_place(&self) { if self.set.size.is_none() && let Some(p) = self.window.as_ref().filter(|_| self.stands && !self.away).and_then(|w| sys::place(w)) { let _ = crate::write(&self.set.home.join("place.txt"), p.write().as_bytes()); } }

    // ---- the hand
    /// A finger or a mouse? Either may come on the same PC; the engine presses and scrolls differently for each.
    fn hand(&mut self, finger: bool) { if self.fingers != finger { self.fingers = finger; if let Some(h) = &mut self.host { h.app.fingers(finger); } } }
    fn cursor(&mut self) {
        let [x, y] = self.at; let Some(h) = &mut self.host else { return }; self.over = h.app.caption_at(x, y); let c = if self.over.is_some() { h.app.points(-1.0, -1.0); CursorIcon::Default } else { let on = h.app.points(x, y); if h.app.words_here(x, y) { CursorIcon::Text } else if on { CursorIcon::Pointer } else { CursorIcon::Default } }; if let Some(w) = &self.window { w.set_cursor(c); }
    }
    fn moved(&mut self, x: f32, y: f32) { self.at = [x, y]; let Some(h) = &mut self.host else { return }; match self.holds { Hold::Words => { h.app.words_drag(x, y); } Hold::App => h.app.moved(x, y), Hold::Bar(at) => self.carry(at), Hold::Nothing => self.cursor() } }
    /// A finger takes the window along: Windows itself only follows a mouse. One that fills the screen comes loose under it.
    fn carry(&mut self, from: [f32; 2]) {
        let Some(w) = &self.window else { return }; let ([x, y], px) = (self.at, w.scale_factor()); let mut from = from;
        if w.is_maximized() { if (x - from[0]).hypot(y - from[1]) < 12.0 { return; } let was = w.inner_size().width.max(1); w.set_maximized(false); from[0] *= w.inner_size().width as f32 / was as f32; self.holds = Hold::Bar(from); }
        if let Ok(p) = w.outer_position() { let by = LogicalPosition::new(f64::from(x - from[0]), f64::from(y - from[1])).to_physical::<i32>(px); w.set_outer_position(PhysicalPosition::new(p.x + by.x, p.y + by.y)); }
    }
    fn pressed(&mut self, times: Option<u32>) {
        let (now, [x, y]) = (Instant::now(), self.at); let near = now - self.press.0 < Duration::from_millis(500) && (self.press.1[0] - x).hypot(self.press.1[1] - y) < 5.0; let n = times.unwrap_or(if near { self.press.2 + 1 } else { 1 }); self.press = (now, [x, y], n);
        let Some(h) = &mut self.host else { return }; if let Some(k) = h.app.caption_at(x, y) { self.down = Some(k); return; }
        if h.app.words_down(x, y, (n - 1) % 3 + 1, self.mods.shift_key()) { self.holds = Hold::Words; return; }
        // the window is held by its top edge, wherever the page has nothing to press there
        if y < bar::TOP && (self.drive.is_none() || self.fingers) && !h.app.points(x, y) { if let Some(w) = &self.window { if n == 2 { w.set_maximized(!w.is_maximized()); } else if self.fingers { self.holds = Hold::Bar([x, y]); } else { let _ = w.drag_window(); } } return; }
        self.holds = Hold::App; h.app.down(x, y);
    }
    fn released(&mut self, lp: &ActiveEventLoop) {
        let Some(h) = &mut self.host else { return }; if let Some(k) = self.down.take() { if self.over == Some(k) { self.knob(k, lp); } return; } match std::mem::replace(&mut self.holds, Hold::Nothing) { Hold::Words => { h.app.words_up(); } Hold::App => h.app.up(), Hold::Bar(_) | Hold::Nothing => {} }
    }
    fn knob(&mut self, k: Knob, lp: &ActiveEventLoop) { let Some(w) = &self.window else { return }; match k { Knob::Low => w.set_minimized(true), Knob::Full => w.set_maximized(!w.is_maximized()), Knob::Shut => self.close(lp) } }
    fn second(&mut self, lp: &ActiveEventLoop) {
        let [x, y] = self.at; let Some(h) = &mut self.host else { return }; if h.app.words_here(x, y) { if !h.app.words_held() { h.app.words_down(x, y, 1, false); h.app.down(x, y); h.app.up(); self.step(lp); } return self.menu(); }
        if y < bar::TOP && !h.app.points(x, y) { if let Some(w) = &self.window { w.show_window_menu(LogicalPosition::new(f64::from(x), f64::from(y))); } return; } h.app.second(x, y);
    }
    /// What the other button gives over words, as every field on Windows has it.
    fn menu(&mut self) {
        let has = if self.drive.is_some() { !self.apart.is_empty() } else { self.clip().is_some_and(|c| c.get_text().is_ok()) }; let chosen = self.host.as_mut().is_some_and(|h| h.app.words_take(false).is_some()); let all = [("undo", say("เลิกทำ", "Undo"), true), ("cut", say("ตัด", "Cut"), chosen), ("copy", say("คัดลอก", "Copy"), chosen), ("paste", say("วาง", "Paste"), has), ("all", say("เลือกทั้งหมด", "Select all"), true)];
        let Some(w) = &self.window else { return }; if let Some(k) = sys::menu(w, &all.map(|a| Row { t: a.1, on: a.2, tick: false }), false).and_then(|i| all_of(i)) { self.edit(k); }
    }
    fn edit(&mut self, k: &str) {
        let Some(h) = &mut self.host else { return }; match k { "cut" | "copy" => if let Some(t) = h.app.words_take(k == "cut") { self.copy(t); }, "paste" => self.paste(), k => if h.app.words_held() { h.app.words_key(k, false, false); } else if matches!(k, "undo" | "redo") { h.app.key(k); } }
    }
    /// A wheel's notch is a jump of a hundred points: it is given out over a tenth of a second.
    fn roll(&mut self, dt: f32) {
        let Some(h) = &mut self.host else { return }; if self.rolls.is_some_and(|t| t.elapsed() > Duration::from_millis(90)) { self.rolls = None; h.app.wheel(self.at[0], self.at[1], 0.0, 0.0, 2); }
        let k = 1.0 - (-dt.min(0.05) * 20.0).exp(); for i in 0..2 { let left = self.wheel[i]; if left == 0.0 { continue; } let by = if left.abs() < 1.5 { left } else { left * k }; self.wheel[i] -= by; h.app.wheel(self.at[0], self.at[1], if i == 0 { by } else { 0.0 }, if i == 1 { by } else { 0.0 }, 0); self.awake = Instant::now() + AWAKE; }
    }
    fn wheeled(&mut self, d: MouseScrollDelta, phase: TouchPhase) {
        let Some(h) = &mut self.host else { return }; let px = self.window.as_ref().map_or(1.0, |w| w.scale_factor());
        match d {
            MouseScrollDelta::LineDelta(x, y) => { let (x, y) = if self.mods.shift_key() && x == 0.0 { (y, 0.0) } else { (x, y) }; let step = sys::wheel_step();
                // a whole notch is a wheel, less than one is two fingers on a touchpad
                if x == 0.0 && y != 0.0 && y.fract() == 0.0 && h.app.by_notch(self.at[0], self.at[1]) { for _ in 0..y.abs().min(24.0) as u32 { h.app.wheel(self.at[0], self.at[1], 0.0, y.signum() * 100.0, 0); } self.awake = Instant::now() + AWAKE; }
                else if x.fract() == 0.0 && y.fract() == 0.0 { self.wheel[0] += x * step; self.wheel[1] += y * step; } else { h.app.wheel(self.at[0], self.at[1], x * step, y * step, 1); self.rolls = Some(Instant::now()); } }
            MouseScrollDelta::PixelDelta(p) => { let p = p.to_logical::<f32>(px); let k = match phase { TouchPhase::Ended | TouchPhase::Cancelled => 2, _ => 1 }; h.app.wheel(self.at[0], self.at[1], p.x, p.y, k); self.rolls = (k == 1).then(Instant::now); }
        }
    }

    // ---- keys
    fn key(&mut self, e: &KeyEvent, lp: &ActiveEventLoop) {
        if e.state != ElementState::Pressed { return; } let m = self.mods; let (keep, alt) = (m.shift_key(), m.alt_key()); let cmd = if MAC { m.super_key() } else { m.control_key() && !alt }; let far = if MAC { alt } else { m.control_key() };
        let Some(h) = &mut self.host else { return }; let held = h.app.words_held();
        if cmd && let Some(c) = letter(e) { match c { 'a' => self.edit("all"), 'c' => self.edit("copy"), 'x' => self.edit("cut"), 'v' => self.paste(), 'z' => self.edit(if keep { "redo" } else { "undo" }), 'y' => self.edit("redo"), '1'..='5' => h.app.key(&c.to_string()), 'k' | 'f' => h.app.key("find"), 'n' => h.app.key("new"), '[' => h.app.key("back"), 'w' => self.close(lp), 'q' => lp.exit(), _ => {} } return; }
        if let Key::Named(n) = &e.logical_key {
            let k = match n { NamedKey::ArrowLeft => "left", NamedKey::ArrowRight => "right", NamedKey::ArrowUp => "up", NamedKey::ArrowDown => "down", NamedKey::Home => "home", NamedKey::End => "end", NamedKey::Backspace => "back", NamedKey::Delete => "delete", NamedKey::Enter => "return", NamedKey::Tab => "tab", NamedKey::Escape => "escape",
                NamedKey::BrowserBack => return h.app.key("back"), NamedKey::Copy => return self.edit("copy"), NamedKey::Cut => return self.edit("cut"), NamedKey::Paste => return self.paste(), NamedKey::Insert if keep => return self.paste(), NamedKey::Insert if m.control_key() => return self.edit("copy"),
                NamedKey::F11 => { if self.grew { self.grew = false; h.app.key("small"); } if let Some(w) = &self.window { w.set_fullscreen(if w.fullscreen().is_some() { None } else { Some(Fullscreen::Borderless(None)) }); } return; }
                NamedKey::PageUp | NamedKey::PageDown => { let d = self.window.as_ref().map_or(600.0, |w| w.inner_size().to_logical::<f32>(w.scale_factor()).height * 0.8); self.wheel[1] += if *n == NamedKey::PageUp { d } else { -d }; return; }
                _ => "" };
            match k {
                "left" if alt && !MAC => return h.app.key("back"), "delete" if keep && held => return self.edit("cut"), "back" | "delete" if alt && !MAC => return self.edit("undo"),
                "left" | "right" | "up" | "down" if cmd && MAC && held => return h.app.words_key(match k { "left" => "home", "right" => "end", "up" => "home", _ => "end" }, keep, matches!(k, "up" | "down")),
                "" => {}
                k if held => return h.app.words_key(k, keep, far), "back" => return h.app.key("delete"), "left" | "right" | "up" | "down" | "escape" | "delete" => return h.app.key(k), _ => return }
        }
        // (Ctrl and Alt together are how many keyboards write @ and €; Alt alone writes nothing on Windows)
        if (m.control_key() && !alt) || (!MAC && alt && !m.control_key()) || (MAC && m.super_key()) { return; } if let Some(t) = e.text.as_ref().filter(|t| !t.chars().any(char::is_control)) { h.app.words_in(t); }
    }

    // ---- a test
    fn driven(&mut self, lp: &ActiveEventLoop) {
        let now = Instant::now(); while self.host.is_some() && let Some(s) = self.drive.as_mut().and_then(|d| d.next(now)) {
            self.wake(); match s {
                Step::Move(x, y) => self.moved(x, y), Step::Down(x, y, n) => { self.at = [x, y]; if self.holds == Hold::Nothing { self.cursor(); } self.pressed(Some(n)); } Step::Up => self.released(lp),
                Step::Do(a, r) => { let n: Vec<f32> = r.split(' ').filter_map(|n| n.parse().ok()).collect(); let Some(h) = &mut self.host else { return }; match (a.as_str(), n.as_slice()) {
                    ("wait", _) => {} ("type", _) => { for c in r.chars() { h.app.words_in(c.encode_utf8(&mut [0; 4])); } } ("paste", _) => h.app.words_in(&r), ("return", _) => h.app.words_key("return", false, false),
                    ("ime", _) => { if let Some(w) = &self.window && !sys::compose(w, &r) { h.app.words_draft(&r, None); } } ("commit", _) => if let Some(w) = &self.window && !sys::commit(w, &r) { h.app.words_draft("", None); h.app.words_in(&r); },
                    ("wheel", [x, y, d]) => { self.at = [*x, *y]; for _ in 0..10 { h.app.wheel(*x, *y, 0.0, d / 10.0, 1); } h.app.wheel(*x, *y, 0.0, 0.0, 2); } ("notch", [x, y, d]) => { self.at = [*x, *y]; self.wheeled(MouseScrollDelta::LineDelta(0.0, *d), TouchPhase::Moved); }
                    ("hover", [x, y]) => { self.moved(*x, *y); if let Some(h) = &mut self.host { println!("hover {r} {}", if h.app.words_here(*x, *y) { "text" } else if h.app.points(*x, *y) { "hand" } else { "arrow" }); } } ("right", [x, y]) => { self.at = [*x, *y]; self.second(lp); }
                    ("keys", _) => { let (mut k, mut keep, mut far) = (r.as_str(), false, false); while let Some((m, rest)) = k.split_once('+') { if m == "shift" { keep = true; } else { far = true; } k = rest; } match (k, far) { ("a", true) => self.edit("all"), ("c", true) => self.edit("copy"), ("x", true) => self.edit("cut"), ("v", true) => self.paste(), ("z", true) => self.edit("undo"), ("y", true) => self.edit("redo"), _ => h.app.words_key(k, keep, far) } }
                    ("key", _) => { let k = if r == "back" && h.app.words_held() { "back" } else { &r }; if h.app.words_held() && matches!(k, "left" | "right" | "up" | "down" | "escape" | "delete") { h.app.words_key(k, false, false); } else { h.app.key(k); } }
                    ("shot" | "look", _) => self.shot(Path::new(&r), a == "look"), ("photo", _) => self.add(vec![PathBuf::from(&r)]), ("song!", _) => { let (back, home, r) = (self.back.clone(), self.set.home.clone(), r.clone()); std::thread::spawn(move || tape(Path::new(&r), &home, &back)); } ("drop", [x, y]) => { h.app.dropped(*x, *y); self.add(r.splitn(3, ' ').skip(2).map(PathBuf::from).collect()); } ("go", _) => self.go(&r), ("size", _) => if let (Some(w), Some((a, b))) = (&self.window, r.split_once('x')) { let _ = w.request_inner_size(LogicalSize::new(a.parse().unwrap_or(900.0), b.parse().unwrap_or(700.0))); },
                    ("stats", _) => println!("stats {r} frames {} after {:.1}s, badge {}, field {:?}", self.frames, self.begun.elapsed().as_secs_f32(), self.badge, h.app.field().map(|f| (f.id, f.text))), ("song", _) => { let (u, at) = r.split_once(' ').unwrap_or((&r, "0")); let a = Ask::Song { url: u.into(), play: u != "off", at: at.parse().unwrap_or(0.0) }; self.ask(a, now); } ("tune", _) => println!("tune {:?}", h.app.tune),
                    ("front", _) => self.facing(r != "0"), ("press", _) => { self.presses = true; let k: Vec<&str> = r.splitn(3, ' ').collect(); let held = [("shift", 1 << 17), ("ctrl", 1 << 18), ("alt", 1 << 19), ("cmd", 1 << 20)].iter().filter(|m| k.get(1).is_some_and(|k| k.contains(m.0))).map(|m| m.1).sum(); if let Some(w) = &self.window { sys::press(w, k[0].parse().unwrap_or(0), held, k.get(2).unwrap_or(&"")); } } ("hear", _) => if let Some(w) = &self.window { sys::hear(w, &r); } ("lose", _) => { self.fails = r.parse().unwrap_or(0); self.lose(); } ("clip", _) => self.apart = r, ("close", _) => self.close(lp), ("clock", _) => match r.as_str() { "open" => self.by_clock(lp, Clock::Open), "menu" => self.by_clock(lp, Clock::Menu), k => self.chosen(lp, k.parse().ok()) }, ("finger", [x, y, a, b]) => { self.hand(true); self.at = [*x, *y]; let was = self.window.as_ref().and_then(|w| w.outer_position().ok()); self.pressed(Some(1)); self.moved(*a, *b); self.released(lp); self.hand(false); println!("finger {was:?} -> {:?}", self.window.as_ref().and_then(|w| w.outer_position().ok())); }
                    ("quit", _) => lp.exit(), _ => println!("drive: {a} {r}?") } }
            }
        }
    }
    /// What is on the window, without asking the system for the screen: to compare, or as it is at this moment with its caret.
    fn shot(&mut self, p: &Path, now: bool) {
        let Some(h) = &mut self.host else { return }; let (w, hi, px) = if now { h.moment() } else { h.pixels() }; let Some(i) = image::RgbaImage::from_raw(w, hi, px) else { return }; let i = image::DynamicImage::ImageRgba8(i).into_rgb8();
        match i.save(p) { Ok(()) => println!("{} frames {}", p.display(), self.frames), Err(e) => println!("no picture: {e}") }
    }
}

/// Whoever was here has signed out: the photos they chose go along (a JPEG, and the frames of one that moves), and the picture of their page.
/// What the house still speaks of belongs to whoever uses it without an account.
fn tidy(home: &Path, house: &str) {
    for f in fs::read_dir(home).into_iter().flatten().flatten() { let n = f.file_name().to_string_lossy().into_owned(); if n == "page.jpg" || n.split_once('.').is_some_and(|(k, e)| k.starts_with("my-") && !e.is_empty() && !house.contains(k)) { let _ = fs::remove_file(f.path()); } }
}
fn all_of(i: usize) -> Option<&'static str> { ["undo", "cut", "copy", "paste", "all"].get(i).copied() }
/// The letter a shortcut means: what the key gives, or, with a keyboard that writes Thai or Greek on it, what stands there in Latin.
fn letter(e: &KeyEvent) -> Option<char> {
    if let Key::Character(c) = &e.logical_key && let Some(c) = c.chars().next().filter(char::is_ascii) { return Some(c.to_ascii_lowercase()); }
    let PhysicalKey::Code(k) = e.physical_key else { return None }; Some(match k { KeyCode::KeyA => 'a', KeyCode::KeyC => 'c', KeyCode::KeyX => 'x', KeyCode::KeyV => 'v', KeyCode::KeyZ => 'z', KeyCode::KeyY => 'y', KeyCode::KeyK => 'k', KeyCode::KeyF => 'f', KeyCode::KeyN => 'n', KeyCode::KeyW => 'w', KeyCode::KeyQ => 'q', KeyCode::Digit1 => '1', KeyCode::Digit2 => '2', KeyCode::Digit3 => '3', KeyCode::Digit4 => '4', KeyCode::BracketLeft => '[', _ => return None })
}
/// %E0%B8%81 and the like, as they were.
fn unescape(t: &str) -> String {
    let b = t.as_bytes(); let (mut out, mut i) = (vec![], 0); while i < b.len() { if b[i] == b'%' && let Some(v) = t.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()) { out.push(v); i += 3; } else { out.push(b[i]); i += 1; } } String::from_utf8_lossy(&out).into_owned()
}

impl ApplicationHandler<Back> for Shell {
    fn resumed(&mut self, lp: &ActiveEventLoop) {
        if self.window.is_some() { return; }
        if let Err(e) = self.open(lp) { note(&e); sys::say_so(&say("เครื่องนี้แสดงภาพไม่ได้ ลองอัปเดตไดรเวอร์การ์ดจอแล้วเปิดใหม่", "This PC cannot draw the pages. Update its graphics driver and open Warren again.")); lp.exit(); }
    }
    fn new_events(&mut self, lp: &ActiveEventLoop, _: StartCause) { if self.drive.as_ref().and_then(Drive::due).is_some_and(|t| t <= Instant::now()) { self.driven(lp); } }
    fn about_to_wait(&mut self, lp: &ActiveEventLoop) {
        let now = Instant::now(); if self.host.is_none() {
            // (nothing to paint with yet, or not any more)
            let up = self.begun + EMPTY; if !self.stands && now >= up { self.stand(); } if !self.making && now >= self.next { self.regain(lp); } return lp.set_control_flow(match (self.stands, self.making) { (false, _) => ControlFlow::WaitUntil(up), (true, true) => ControlFlow::Wait, _ => ControlFlow::WaitUntil(self.next) });
        }
        if now >= self.next { if self.hidden || self.away || !self.shown || self.drive.is_some() || self.window.as_ref().is_some_and(|w| sys::unseen(w)) { self.step(lp); } else if let Some(w) = &self.window { w.request_redraw(); self.next = now + Duration::from_millis(100); } }
        let t = self.drive.as_ref().and_then(Drive::due).map_or(self.next, |d| d.min(self.next)); lp.set_control_flow(ControlFlow::WaitUntil(t));
    }
    fn user_event(&mut self, lp: &ActiveEventLoop, b: Back) {
        match b { Back::Wake => { self.next = self.next.min(Instant::now()); return; } Back::Brush { way, slow, made } => return self.brushed(lp, way, slow, *made), Back::Clock(c) => return self.by_clock(lp, c), _ => {} } self.wake(); let Some(h) = &mut self.host else { return self.held.push(b) };
        match b {
            Back::Answer { id, status, body } => h.app.answer(id, status, &body), Back::Heard { turn, text } => if self.line.current(turn) { h.app.heard(&text); },
            Back::Socket { turn, on } => if self.line.current(turn) { h.app.socket(on); },
            Back::Crowded { turn } => self.crowded = self.line.current(turn),
            Back::Ended { turn } => if self.line.current(turn) { h.app.ended(); },
            Back::Clip(c) => self.reel.came(c, &self.back),
            Back::Photo { id, key, pic } => self.inbox.push_back((id, key, pic)), Back::Page { which, text } => match which { Which::Live => h.app.live_said(&text), Which::Show => h.app.show_said(&text) },
            Back::Files(all) => self.add(all), Back::Paper(how) => h.app.paper_is(how), Back::Tape(t) => match t { Ok([k, title, by]) => h.app.add_song(&k, &title, &by), Err(why) => h.app.add_song(why, "", "") }, Back::Added(k) => { match k { Made::Photo(key) => { if self.set.home.join(format!("{}.gif", key.split('#').next().unwrap_or(""))).exists() { h.app.photo_moves(&key); } h.app.add_photo(&key) } Made::Clip { seconds, .. } if seconds > 30.5 && h.app.film_long() < 31.0 => h.app.clip_too_long(), Made::Clip { key, shape, seconds, film } => h.app.add_clip(&key, shape, seconds, &film, false), Made::Paper { key, name, kind, size } => h.app.add_paper(&key, &name, &kind, size), Made::Large => h.app.paper_too_large(), Made::Nothing => { note("a file that cannot be read"); h.app.no_photo(); } } self.adding.pop_front(); self.next_photo(); }
            Back::Ears(e) => if let Some(w) = self.ears.as_mut().and_then(|x| x.asked(e)) { match w {
                Wish::Press([x, y]) => { self.moved(x, y); self.pressed(Some(1)); self.released(lp); self.moved(-1.0, -1.0); } Wish::Write([x, y], t) => { self.moved(x, y); self.pressed(Some(1)); self.released(lp); self.moved(-1.0, -1.0); self.step(lp); if let Some(h) = &mut self.host { h.app.words_key("all", false, false); h.app.words_in(&t); } }
                Wish::Roll([x, y], d) => h.app.wheel(x, y, 0.0, d, 0) } },
            Back::Song { at, length, playing } => h.app.song(at, length, playing), Back::Go(t) => self.go(&t), Back::Button => if let Some(w) = &self.window { sys::badge(w, self.badge); }, Back::Wake | Back::Brush { .. } | Back::Clock(_) => {}
        }
    }
    fn window_event(&mut self, lp: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        if let (Some(x), Some(w)) = (&mut self.ears, &self.window) { x.see(w, &e); }
        // a window that is being tested takes nothing from the hand that happens to pass over it
        if self.drive.is_some() && matches!(e, WindowEvent::CursorMoved { .. } | WindowEvent::MouseInput { .. } | WindowEvent::MouseWheel { .. } | WindowEvent::CursorLeft { .. } | WindowEvent::Focused(_)) { return; }
        if self.drive.is_some() && !self.presses && matches!(e, WindowEvent::KeyboardInput { .. }) { return; }
        let px = self.window.as_ref().map_or(1.0, |w| w.scale_factor()); let flat = |p: PhysicalPosition<f64>| { let p = p.to_logical::<f32>(px); (p.x, p.y) }; if !matches!(e, WindowEvent::RedrawRequested) { self.wake(); }
        if self.crowded && matches!(e, WindowEvent::Focused(true) | WindowEvent::KeyboardInput { .. } | WindowEvent::MouseInput { .. } | WindowEvent::Touch(_)) { self.crowded = false; if let Some(h) = &mut self.host { h.app.socket(false); } }
        match e {
            WindowEvent::RedrawRequested => self.step(lp),
            WindowEvent::CloseRequested => self.close(lp), WindowEvent::Destroyed => lp.exit(),
            // while the edge is held the system keeps the loop to itself: painted here, or the page would lag behind it
            WindowEvent::Resized(_) => { self.fit(); if self.shown { self.step(lp); } } WindowEvent::ScaleFactorChanged { .. } => self.fit(), WindowEvent::Moved(_) => self.pace = None,
            WindowEvent::Occluded(o) => { self.hidden = o; if !o { self.last = Instant::now(); } } WindowEvent::ThemeChanged(t) => self.manner(Some(t)),
            WindowEvent::Focused(on) => { let on = on && !self.away; self.facing(on); if on { sys::hush(); } if !on { self.mods = ModifiersState::empty(); } }
            WindowEvent::ModifiersChanged(m) => self.mods = m.state(),
            WindowEvent::CursorMoved { position, .. } => { let (x, y) = flat(position); if self.finger.is_none() { self.hand(false); } self.moved(x, y); } WindowEvent::CursorLeft { .. } => if self.holds == Hold::Nothing { self.at = [-1.0; 2]; self.cursor(); },
            WindowEvent::MouseInput { state, button, .. } => match (button, state) { (MouseButton::Left, ElementState::Pressed) => self.pressed(None), (MouseButton::Left, ElementState::Released) => self.released(lp), (MouseButton::Right, ElementState::Pressed) => self.second(lp), (MouseButton::Back, ElementState::Pressed) => if let Some(h) = &mut self.host { h.app.key("back"); }, _ => {} },
            WindowEvent::MouseWheel { delta, phase, .. } => self.wheeled(delta, phase),
            WindowEvent::Touch(t) => { let (x, y) = flat(t.location); match t.phase { TouchPhase::Started if self.finger.is_none() => { self.hand(true); self.finger = Some(t.id); self.at = [x, y]; self.pressed(None); if let Some(w) = &self.window { sys::touch_keys(w, self.holds == Hold::Words); } } TouchPhase::Moved if self.finger == Some(t.id) => self.moved(x, y), TouchPhase::Cancelled if self.finger == Some(t.id) => { self.finger = None; self.holds = Hold::Nothing; self.down = None; if let Some(h) = &mut self.host { h.app.words_up(); h.app.cancel(); } } TouchPhase::Ended if self.finger == Some(t.id) => { self.finger = None; self.released(lp); self.at = [-1.0; 2]; self.cursor(); } _ => {} } }
            WindowEvent::KeyboardInput { event, is_synthetic: false, .. } => self.key(&event, lp),
            WindowEvent::Ime(i) => if let Some(h) = &mut self.host { match i { Ime::Preedit(t, part) => h.app.words_draft(&t, part), Ime::Commit(t) => h.app.words_in(&t), _ => {} } },
            // (several come one by one: the first says where)
            WindowEvent::DroppedFile(p) => { if let (Some(h), Some([x, y])) = (&mut self.host, self.window.as_ref().and_then(|w| sys::pointer(w))) && self.fell.is_none_or(|t| t.elapsed() > Duration::from_millis(300)) { h.app.dropped(x, y); } self.fell = Some(Instant::now()); self.fallen.push(p); }
            WindowEvent::HoveredFile(_) => if let Some(h) = &mut self.host { h.app.drags(true); }, WindowEvent::HoveredFileCancelled => if let Some(h) = &mut self.host { h.app.drags(false); }, _ => {}
        }
    }
    fn exiting(&mut self, _: &ActiveEventLoop) { self.save_now(true); self.keep_place(); if let Some(w) = &self.window { sys::clock(w, None); } self.films.clear(); }
}

#[cfg(test)] mod tests {
    #[test] fn an_address_is_read_as_it_was_meant() { assert_eq!(super::unescape("%40nn%20%E0%B8%81%zz%"), "@nn ก%zz%"); }
    #[test] fn no_photo_of_theirs_stays_after_signing_out() {
        let d = std::env::temp_dir().join(crate::random()); std::fs::create_dir_all(&d).unwrap(); for f in ["my-1.jpg", "my-1.gif", "my-2.jpg", "my-3.jpg", "my-3.gif", "page.jpg", "house.json", "place.txt", "notes.txt"] { std::fs::write(d.join(f), "x").unwrap(); }
        super::tidy(&d, r#"{"photo":"my-2"}"#); let mut left: Vec<String> = std::fs::read_dir(&d).unwrap().map(|f| f.unwrap().file_name().to_string_lossy().into_owned()).collect(); left.sort(); std::fs::remove_dir_all(d).unwrap(); assert_eq!(left, ["house.json", "my-2.jpg", "notes.txt", "place.txt"]);
    }
}
