//! Warren on Windows: a window, a mouse, a keyboard, the network. Everything seen in it is painted by the engine; what the Mac's shell
//! is in Swift (apple/), this is in Rust. It runs on a Mac too, which is where it is written: what only Windows has is in `win.rs`,
//! and what stands in for it here in `here.rs`.
#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
mod apart;
mod avif;
mod carry;
mod drive;
mod ears;
mod line;
mod one;
mod pics;
mod place;
mod reel;
mod shell;
mod sound;
#[cfg(windows)] #[path = "win.rs"] mod sys;
#[cfg(not(windows))] #[path = "here.rs"] mod sys;

use pics::Pic;
use std::{env, fs, hash::{BuildHasher, Hasher}, io::Write, path::{Path, PathBuf}, sync::OnceLock};
use winit::event_loop::EventLoop;

/// What comes back to the main thread from everywhere else.
pub enum Back {
    Answer { id: u32, status: u32, body: String }, Socket { turn: u64, on: bool }, Heard { turn: u64, text: String }, /// the login is over: signed out somewhere else, another password
    Ended { turn: u64 }, /// this person has too many lines open: this one waits until somebody uses the window
    Crowded { turn: u64 },
    Photo { id: u32, key: String, pic: Option<Pic> }, /// what a page that carries a call, or a player, has to say (carry.rs)
    Page { which: carry::Which, text: String }, /// a film or a GIF that is to go round
    Clip(reel::Came), Files(Vec<PathBuf>), Added(shell::Made), /// how it went with a file somebody wanted (`App::paper_is`)
    Paper(u32), /// the song of their page: its name here, what it is called and by whom; or why there is none
    Tape(Result<[String; 3], &'static str>), Song { at: f32, length: f32, playing: bool }, /// opened from outside: a link, a notification
    Go(String), /// there is a new picture of a film, or the window's own buttons changed (win.rs)
    Wake, /// the window has its button on the taskbar now, or has it anew: what stands on it was not taken before
    Button, /// there is something to paint with, or this way of painting cannot be had (its number in `sys::ways`)
    Brush { way: usize, slow: bool, made: Box<Result<(warren_host::Brush, String), String>> }, /// the icon by the clock
    Clock(Clock), /// a screen reader asks what is on the window, or presses something on it (ears.rs)
    Ears(accesskit_winit::WindowEvent),
}
/// What happens to the icon by the clock: pressed, pressed with the other button, or it has to be put there anew.
pub enum Clock { Open, Menu, Again }
impl From<accesskit_winit::Event> for Back { fn from(e: accesskit_winit::Event) -> Back { Back::Ears(e.window_event) } }

/// How this Warren was started. All of `WARREN_…` is for tests; nobody has to set anything.
pub struct Set { pub home: PathBuf, pub things: PathBuf, pub base: reqwest::Url, /// somebody else is signed in here for a test: nothing of it is kept outside `home`
    pub apart: bool, pub drive: Option<String>, pub still: Option<i64>, pub size: Option<[f64; 2]>, /// pixels to a point whatever the screen has: pictures to compare are 2940 wide on every machine
    pub scale: Option<f32>, /// no buttons of our own, and room for a Mac's: for comparing with one
    pub bare: bool }
impl Set {
    fn new() -> Set {
        let v = |k: &str| env::var(k).ok().filter(|v| !v.is_empty()); let home = v("WARREN_HOME").map_or_else(sys::home, PathBuf::from); let _ = fs::create_dir_all(&home);
        let own = env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("things"))).filter(|d| d.join("house.json").exists()); let things = v("WARREN_THINGS").map(PathBuf::from).or(own).unwrap_or_else(sys::things);
        let base = v("WARREN_URL").and_then(|u| u.parse().ok()).unwrap_or_else(|| "https://warren.watsocial.net".parse().expect("an address"));
        Set { home, things, base, apart: v("WARREN_HOME").is_some(), drive: v("WARREN_DRIVE"), still: v("WARREN_NOW").and_then(|n| n.parse().ok()), size: v("WARREN_SIZE").and_then(|s| { let (w, h) = s.split_once('x')?; Some([w.parse().ok()?, h.parse().ok()?]) }), scale: v("WARREN_SCALE").and_then(|s| s.parse().ok()), bare: v("WARREN_BARE").is_some() }
    }
    pub fn safe(&self) -> Safe { Safe { file: (self.apart || !sys::SAFE).then(|| self.home.join("signed-in")), who: self.base.host_str().unwrap_or("warren").into() } }
}
/// Where the token of whoever is signed in is kept: Windows' Credential Manager; in a test (and on the Mac this is written on) a file in its own home.
pub struct Safe { file: Option<PathBuf>, who: String }
impl Safe {
    pub fn look(&self) -> Option<String> { match &self.file { Some(f) => fs::read_to_string(f).ok(), None => sys::safe_look(&self.who) } }
    pub fn keep(&self, t: &str) { match &self.file { Some(f) => { if let Err(e) = write_own(f, t.as_bytes()) { note(&format!("who is signed in was not kept: {e}")); } } None => sys::safe_keep(&self.who, t) } }
}

/// All of a file or none of it, whatever happens on the way.
pub fn write(p: &Path, d: &[u8]) -> std::io::Result<()> { put(p, d, false) }
/// The same, and it is on the disk before it takes the old one's place: the power may go the moment after.
pub fn write_sure(p: &Path, d: &[u8]) -> std::io::Result<()> { put(p, d, true) }
fn put(p: &Path, d: &[u8], sure: bool) -> std::io::Result<()> { let part = p.with_extension(format!("{}.part", &random()[..8])); let done = fs::File::create(&part).and_then(|mut f| { f.write_all(d)?; if sure { f.sync_all()?; } Ok(()) }).and_then(|()| fs::rename(&part, p)); if done.is_err() { let _ = fs::remove_file(&part); } done }
fn write_own(p: &Path, d: &[u8]) -> std::io::Result<()> { let mut o = fs::File::options(); o.create(true).truncate(true).write(true); #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; o.mode(0o600); } o.open(p)?.write_all(d) }
/// A name nobody else has, nor can guess.
pub fn random() -> String { let one = || std::collections::hash_map::RandomState::new().build_hasher().finish(); let mut h = std::collections::hash_map::RandomState::new().build_hasher(); h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos())); format!("{:016x}{:016x}", one(), h.finish()) }

static NOTES: OnceLock<PathBuf> = OnceLock::new();
/// What went wrong, for whoever is asked about it later: there is no console on Windows. Never who somebody is, or what they said.
pub fn note(t: &str) {
    eprintln!("warren: {t}"); let Some(p) = NOTES.get() else { return }; if fs::metadata(p).is_ok_and(|m| m.len() > 200_000) { let _ = fs::rename(p, p.with_extension("old.txt")); }
    if let Ok(mut f) = fs::File::options().create(true).append(true).open(p) { let _ = writeln!(f, "{} {t}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())); }
}

fn main() {
    let begun = std::time::Instant::now(); if env::args().nth(1).as_deref() == Some(apart::WORD) { sys::unheard(); apart::serve(|b| sys::decode(b).or_else(|| avif::read(b))); }
    let set = Set::new(); let _ = NOTES.set(set.home.join("notes.txt")); as_chosen(std::fs::read_to_string(set.home.join("lang.txt")).unwrap_or_default().trim());
    note(&format!("Warren {} on {}", env!("CARGO_PKG_VERSION"), sys::system()));
    std::panic::set_hook(Box::new(|p| { if pics::is_careful() { return note(&format!("a damaged file: {p}")); } note(&format!("fell: {p}")); if env::var_os("WARREN_DRIVE").is_none() { sys::say_so(&say("Warren หยุดทำงาน ลองเปิดใหม่อีกครั้ง", "Warren stopped working. Try opening it again.")); } std::process::abort() }));
    if !shell::Shell::whole(&set.things) { let at = set.things.display(); note(&format!("letters or pictures are missing in {at}")); sys::say_so(&format!("{}\n\n{at}", say("ตัวหนังสือหรือรูปที่มากับ Warren หายไป ลองติดตั้งใหม่อีกครั้ง", "The letters or pictures that come with Warren are missing. Try installing it again."))); std::process::exit(1); }
    let with = env::args().skip(1).find(|a| !a.starts_with('-')).unwrap_or_default();
    let mut make = EventLoop::<Back>::with_user_event(); sys::before(&mut make); let Ok(lp) = make.build() else { return note("no window can be opened here") }; let back = lp.create_proxy();
    let told = back.clone(); let Some(_one) = one::first(&set.home, &with, move |t| { let _ = told.send_event(Back::Go(t)); }) else { return };
    if !set.apart { sys::register(); } if !with.is_empty() { let _ = back.send_event(Back::Go(with)); }
    let mut s = shell::Shell::new(set, back, begun); if let Err(e) = lp.run_app(&mut s) { note(&e.to_string()); }
}
/// Thai for anybody who reads it, whichever place it has in their list; English for the rest.
pub fn speaks() -> &'static str { static L: OnceLock<bool> = OnceLock::new(); if *L.get_or_init(|| env::var("WARREN_LANG").map_or_else(|_| sys::reads_thai(), |l| l.starts_with("th"))) { "th" } else { "en" } }
/// What somebody chose in the settings instead (0: nothing), for the few words the shell says itself. It is kept in a file of its own, for these are said before the house is read.
static CHOSE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
fn as_chosen(l: &str) { CHOSE.store(match l { "th" => 1, "en" => 2, _ => 0 }, std::sync::atomic::Ordering::Relaxed); }
pub fn chose(home: &std::path::Path, l: &str) { as_chosen(l); let _ = write(&home.join("lang.txt"), l.as_bytes()); }
pub fn say(th: &str, en: &str) -> String { if match CHOSE.load(std::sync::atomic::Ordering::Relaxed) { 1 => true, 2 => false, _ => speaks() == "th" } { th } else { en }.into() }
