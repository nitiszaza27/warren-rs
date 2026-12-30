//! Clips and GIFs: what apple/shell/Reel.swift is on a Mac. The engine says which one is looked at (core/src/app/clip.rs); it goes round here, without
//! a sound until somebody asks for it, and its pictures go to where its still hung. Beside it small ones go round that never have a sound.
//! A film is Windows' to play (`sys::Film`); a GIF is taken apart here, and so is what is heard of a film.
use crate::{Back, line::Line, pics::careful, sound, sys};
use image::{AnimationDecoder, codecs::gif::GifDecoder};
use rodio::{DeviceSinkBuilder, MixerDeviceSink, Player};
use std::{collections::HashMap, fs, io::Cursor, path::{Path, PathBuf}, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering::Relaxed}}, thread::Thread, time::{Duration, Instant}};
use warren_core::app::Clip;
use warren_host::Host;
use winit::event_loop::EventLoopProxy;

/// What came of one: its bytes, and for a film the file they lie in, which is what Windows plays.
pub struct Came { turn: u64, bytes: Arc<[u8]>, file: Option<PathBuf> }
enum Runs { Waits, Film(sys::Film), Gif(Flip) }
struct Roll { clip: Clip, turn: u64, from: f32, runs: Runs, bytes: Arc<[u8]>, file: Option<PathBuf>, voice: Option<(MixerDeviceSink, Player)>, /// nothing can be heard of it, or here: not tried again
    dumb: bool }
// (Windows holds a file for as long as somebody reads it, and its player lets go a moment after it is told to)
impl Drop for Roll { fn drop(&mut self) { self.runs = Runs::Waits; if let Some(f) = self.file.take() { std::thread::spawn(move || for _ in 0..20 { std::thread::sleep(Duration::from_millis(250)); if fs::remove_file(&f).is_ok() { return; } }); } } }

#[derive(Default)]
pub struct Reel { now: Option<Roll>, few: HashMap<u32, Roll>, /// how far each was when it was left
    left: HashMap<String, f32>, turn: u64 }
fn same(a: &Clip, b: &Clip) -> bool { a.id == b.id && a.url == b.url }
fn is_film(url: &str) -> bool { url.split(['?', '#']).next().unwrap_or("").to_ascii_lowercase().ends_with(".mp4") }

impl Reel {
    fn begin(&mut self, clip: Clip, from: f32, line: &Line, back: &EventLoopProxy<Back>, home: &Path) -> Roll {
        self.turn += 1; let (turn, film, back, to) = (self.turn, is_film(&clip.url), back.clone(), home.to_path_buf());
        let came = move |d: Option<Vec<u8>>| { let Some(d) = d else { return }; let mut file = None; if film { let f = to.join(format!("clip-{}.mp4", crate::random())); if crate::write(&f, &d).is_err() { return; } file = Some(f); } let _ = back.send_event(Back::Clip(Came { turn, bytes: d.into(), file })); };
        // (one made here lies in a file of its own, a GIF beside its first picture)
        if clip.url.starts_with("my-") { let f = home.join(if film { clip.url.clone() } else { format!("{}.gif", clip.url) }); std::thread::spawn(move || came(fs::read(f).ok())); } else { line.get(&clip.url, came); }
        Roll { clip, turn, from, runs: Runs::Waits, bytes: Arc::default(), file: None, voice: None, dumb: false }
    }
    /// What should be playing now.
    pub fn take(&mut self, one: Option<Clip>, small: Vec<Clip>, line: &Line, back: &EventLoopProxy<Back>, home: &Path) {
        match (one, self.now.take()) {
            (Some(c), Some(mut n)) if same(&c, &n.clip) => { n.clip.loud = c.loud; self.now = Some(n); }
            (c, was) => {
                if let Some(n) = was { if self.left.len() > 40 { self.left.clear(); } self.left.insert(n.clip.url.clone(), if let Runs::Film(f) = &n.runs { f.at() } else { 0.0 }); }
                if let Some(c) = c { let from = c.at.or_else(|| self.left.get(&c.url).copied()).unwrap_or(0.0); self.now = Some(self.begin(c, from, line, back, home)); }
            }
        }
        self.few.retain(|_, r| small.iter().any(|c| same(c, &r.clip))); for c in small { if !self.few.contains_key(&c.id) { let r = self.begin(c, 0.0, line, back, home); self.few.insert(r.clip.id, r); } }
    }
    pub fn came(&mut self, c: Came, back: &EventLoopProxy<Back>) {
        let Some(r) = self.now.iter_mut().chain(self.few.values_mut()).find(|r| r.turn == c.turn) else { if let Some(f) = c.file { let _ = fs::remove_file(f); } return };
        r.runs = match &c.file { Some(f) => sys::Film::open(f, back, r.from).map_or(Runs::Waits, |mut f| { f.run(true); Runs::Film(f) }), None => Runs::Gif(Flip::open(c.bytes.clone(), back.clone())) }; (r.bytes, r.file) = (c.bytes, c.file);
    }
    /// Hands over the pictures that are due, and keeps what is heard beside what is seen.
    pub fn turn(&mut self, h: &mut Host, mute: bool) {
        for r in self.now.iter_mut().chain(self.few.values_mut()) {
            let id = r.clip.id; match &mut r.runs {
                Runs::Film(f) => { f.take(|w, hi, row, px| h.clip(id, w, hi, px, row, wgpu::TextureFormat::Bgra8Unorm)); let at = f.at(); if r.clip.loud { r.speak(at, mute); } else if let Some((_, p)) = &r.voice { p.pause(); } }
                Runs::Gif(g) => if let Some(p) = g.take() { h.clip(id, p.w, p.h, &p.px, p.w * 4, wgpu::TextureFormat::Rgba8Unorm); }, Runs::Waits => {}
            }
        }
    }
}
impl Roll {
    fn speak(&mut self, at: f32, mute: bool) {
        if self.dumb { return; } let go = Duration::from_secs_f32(at.max(0.0));
        if self.voice.is_none() { let Ok(mut o) = DeviceSinkBuilder::open_default_sink() else { self.dumb = true; return }; o.log_on_drop(false); let p = Player::connect_new(o.mixer()); p.set_volume(if mute { 0.0 } else { 1.0 }); self.voice = Some((o, p)); }
        let Some((_, p)) = &self.voice else { return };
        // it went round again, or the sound is over a little before the film is
        if p.empty() { if at > 0.5 && p.get_pos().as_secs_f32() > at { return; } let Some(s) = sound::read(&self.bytes) else { self.dumb = true; return }; p.append(s); let _ = p.try_seek(go); } else if (p.get_pos().as_secs_f32() - at).abs() > 0.3 { let _ = p.try_seek(go); }
        if p.is_paused() { p.play(); }
    }
}

struct Shot { w: u32, h: u32, px: Vec<u8> }
/// A GIF that goes round, on a thread that sleeps between its pictures.
struct Flip { over: Arc<AtomicBool>, slot: Arc<Mutex<Option<Shot>>>, hand: Thread }
impl Flip {
    fn open(bytes: Arc<[u8]>, back: EventLoopProxy<Back>) -> Flip {
        let (over, slot) = (Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(None))); let (o, s) = (over.clone(), slot.clone());
        let run = std::thread::spawn(move || careful(|| { flip(&bytes, || o.load(Relaxed), |p| { if s.lock().unwrap_or_else(|e| e.into_inner()).replace(p).is_none() { let _ = back.send_event(Back::Wake); } }); Some(()) })); Flip { over, slot, hand: run.thread().clone() }
    }
    fn take(&self) -> Option<Shot> { self.slot.lock().unwrap_or_else(|e| e.into_inner()).take() }
}
impl Drop for Flip { fn drop(&mut self) { self.over.store(true, Relaxed); self.hand.unpark(); } }
fn flip(bytes: &[u8], over: impl Fn() -> bool, mut put: impl FnMut(Shot)) {
    let mut due = Instant::now(); loop {
        let Ok(d) = GifDecoder::new(Cursor::new(bytes)) else { return }; let mut n = 0;
        for f in d.into_frames() {
            let Ok(f) = f else { break }; n += 1; let (a, b) = f.delay().numer_denom_ms(); let stays = Duration::from_millis(u64::from(a / b.max(1)).max(20)); let i = f.into_buffer(); let (w, h) = i.dimensions(); let mut px = i.into_raw();
            for p in px.chunks_exact_mut(4) { let a = u16::from(p[3]); if a < 255 { for c in &mut p[..3] { *c = ((u16::from(*c) * a + 127) / 255) as u8; } } }
            while !over() { let now = Instant::now(); if now >= due { break; } std::thread::park_timeout(due - now); } if over() { return; } put(Shot { w, h, px }); due = Instant::now().max(due) + stays;
        }
        if n < 2 { return; }
    }
}

#[cfg(test)] mod tests {
    use super::*; use image::{Delay, Frame, RgbaImage, codecs::gif::{GifEncoder, Repeat}};
    #[test] fn a_gif_goes_round_at_its_own_pace() {
        let mut b = vec![]; { let mut g = GifEncoder::new(&mut b); g.set_repeat(Repeat::Infinite).unwrap(); for n in 0..3u8 { g.encode_frame(Frame::from_parts(RgbaImage::from_pixel(8, 6, image::Rgba([n * 100, 0, 0, 255])), 0, 0, Delay::from_numer_denom_ms(40, 1))).unwrap(); } }
        let (begun, seen) = (Instant::now(), std::cell::RefCell::new(vec![])); flip(&b, || seen.borrow().len() == 7, |p| { assert_eq!((p.w, p.h), (8, 6)); seen.borrow_mut().push(p.px[0]); });
        let s = seen.borrow(); assert!(s[0] < 20 && s[1] > 80 && s[2] > 180 && s[3] < 20, "{s:?}"); assert!(begun.elapsed() >= Duration::from_millis(230), "{:?}", begun.elapsed());
        flip(b"no gif", || false, |_| panic!("nothing is shown"));
    }
    #[test] fn what_is_a_film_says_so_in_its_name() { assert!(is_film("/media/a.MP4?w=1") && is_film("https://media1.giphy.com/media/x/giphy.mp4?cid=1") && !is_film("/media/a.gif")); }
}
