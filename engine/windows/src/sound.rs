//! One song at a time. It is fetched whole (a few megabytes, and kept with the pictures) or came with the app, then played on a
//! thread of its own; how it goes is said four times a second.
use crate::{Back, line::Line, pics::careful};
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};
use std::{io::Cursor, path::PathBuf, sync::{Arc, mpsc::{self, RecvTimeoutError}}, time::Duration};
use winit::event_loop::EventLoopProxy;

/// The song as it is read while it plays: where the file is damaged it is over.
pub struct Careful(Option<Decoder<Cursor<Arc<[u8]>>>>);
impl Iterator for Careful { type Item = rodio::Sample; fn next(&mut self) -> Option<rodio::Sample> { let d = self.0.as_mut()?; let v = careful(|| Some(d.next())); if v.is_none() { self.0 = None; } v.flatten() } }
impl Source for Careful {
    fn current_span_len(&self) -> Option<usize> { self.0.as_ref().map_or(Some(0), Source::current_span_len) } fn channels(&self) -> rodio::ChannelCount { self.0.as_ref().map_or(std::num::NonZero::new(2).expect("two"), Source::channels) }
    fn sample_rate(&self) -> rodio::SampleRate { self.0.as_ref().map_or(std::num::NonZero::new(44_100).expect("a rate"), Source::sample_rate) } fn total_duration(&self) -> Option<Duration> { self.0.as_ref().and_then(Source::total_duration) }
    fn try_seek(&mut self, to: Duration) -> Result<(), rodio::source::SeekError> { let Some(d) = self.0.as_mut() else { return Ok(()) }; careful(|| Some(d.try_seek(to))).unwrap_or(Ok(())) }
}
pub fn read(d: &Arc<[u8]>) -> Option<Careful> { careful(|| match Decoder::builder().with_data(Cursor::new(d.clone())).with_byte_len(d.len() as u64).with_seekable(true).build() { Ok(d) => Some(Careful(Some(d))), Err(e) => { crate::note(&format!("this song cannot be read: {e}")); None } }) }

enum Do { Play { url: String, at: f32 }, Data { url: String, bytes: Option<Vec<u8>> }, Quiet }
pub struct Sound { to: mpsc::Sender<Do> }
struct Song { url: String, data: Option<Arc<[u8]>>, /// where to begin once it is here
    from: Option<f32>, long: f32 }

impl Sound {
    /// `mute`: everything is as it would be, and nobody hears it (a test).
    pub fn new(line: Line, back: EventLoopProxy<Back>, things: PathBuf, home: PathBuf, mute: bool) -> Sound {
        let (to, asked) = mpsc::channel(); let own = to.clone(); std::thread::spawn(move || run(&asked, &own, &line, &back, [&things, &home], mute)); Sound { to }
    }
    pub fn play(&self, url: String, play: bool, at: f32) { let _ = self.to.send(if play { Do::Play { url, at } } else { Do::Quiet }); }
}

/// A song of the sample house, `song/<name>`: it lies among the app's things.
fn came_with(url: &str, things: &std::path::Path) -> Option<PathBuf> { url.strip_prefix("song/").filter(|n| !n.contains(['/', '\\', ':'])).map(|n| things.join("songs").join(n)) }
/// What the engine is told when nothing can be heard and nothing will be.
const NOT: f32 = -1.0;

fn run(asked: &mpsc::Receiver<Do>, own: &mpsc::Sender<Do>, line: &Line, back: &EventLoopProxy<Back>, [things, home]: [&std::path::Path; 2], mute: bool) {
    let mut out: Option<(MixerDeviceSink, Player)> = None; let mut song: Option<Song> = None;
    let say = |at: f32, length: f32, playing: bool| { let _ = back.send_event(Back::Song { at, length, playing }); };
    loop {
        let on = out.as_ref().is_some_and(|o| !o.1.is_paused() && !o.1.empty());
        // with nothing to play the thread sleeps, and lets go of the loudspeaker after a minute
        let next = if on { asked.recv_timeout(Duration::from_millis(250)) } else if out.is_some() { asked.recv_timeout(Duration::from_secs(60)) } else { asked.recv().map_err(|_| RecvTimeoutError::Disconnected) };
        match next {
            Ok(Do::Play { url, at }) => {
                let same = song.as_ref().is_some_and(|s| s.url == url);
                if !same { if let Some((_, p)) = &out { p.stop(); } song = Some(Song { url: url.clone(), data: None, from: Some(at), long: 0.0 }); let own = own.clone(); if let Some(p) = came_with(&url, things).or_else(|| (url.starts_with("my-") && !url.contains(['/', '\\', ':'])).then(|| home.join(&url))) { let _ = own.send(Do::Data { bytes: std::fs::read(p).ok(), url }); } else { line.get(&url.clone(), move |bytes| { let _ = own.send(Do::Data { url, bytes }); }); } continue; }
                let Some(s) = &mut song else { continue }; s.from = Some(at); if s.data.is_some() { start(s, &mut out, mute, &say); }
            }
            Ok(Do::Data { url, bytes }) => { let Some(s) = song.as_mut().filter(|s| s.url == url) else { continue }; match bytes { Some(b) => { s.data = Some(b.into()); start(s, &mut out, mute, &say); } None => { song = None; say(NOT, 0.0, false); } } }
            Ok(Do::Quiet) => { if let Some(s) = &mut song { s.from = None; } if let Some((_, p)) = &out { p.pause(); say(p.get_pos().as_secs_f32(), song.as_ref().map_or(0.0, |s| s.long), false); } }
            Err(RecvTimeoutError::Timeout) => { let long = song.as_ref().map_or(0.0, |s| s.long); if let Some((_, p)) = &out { if !on { out = None; } else if p.empty() { say(long, long, false); } else { say(p.get_pos().as_secs_f32(), long, true); } } }
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}
/// Plays from where it was asked to, if it still is.
fn start(s: &mut Song, out: &mut Option<(MixerDeviceSink, Player)>, mute: bool, say: &impl Fn(f32, f32, bool)) {
    let (Some(at), Some(d)) = (s.from.take(), &s.data) else { return };
    if out.is_none() { let Ok(mut o) = DeviceSinkBuilder::open_default_sink() else { crate::note("nothing to play a song on"); return say(NOT, 0.0, false) }; o.log_on_drop(false); let p = Player::connect_new(o.mixer()); *out = Some((o, p)); }
    let Some((_, p)) = out else { return }; let go = Duration::from_secs_f32(at.max(0.0)); if !p.empty() && s.long > 0.0 { if (p.get_pos().as_secs_f32() - at).abs() > 0.8 { let _ = p.try_seek(go); } p.play(); return say(p.get_pos().as_secs_f32(), s.long, true); }
    match read(d) {
        Some(d) => { s.long = d.total_duration().map_or(0.0, |d| d.as_secs_f32()); p.clear(); p.set_volume(if mute { 0.0 } else { 1.0 }); p.append(d); if at > 0.2 { let _ = p.try_seek(go); } p.play(); say(at, s.long, true); }
        None => say(NOT, 0.0, false),
    }
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn the_songs_that_come_with_the_app_are_found_and_can_be_read() {
        let songs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../songs"); let house = include_str!("../../house.json"); let mut n = 0;
        for t in house.split("\"song/").skip(1) { let key = format!("song/{}", t.split('"').next().unwrap_or("")); let at = came_with(&key, std::path::Path::new("things")).expect("one of ours"); assert_eq!(at.parent(), Some(std::path::Path::new("things/songs"))); let d: Arc<[u8]> = std::fs::read(songs.join(at.file_name().unwrap())).expect("it is packed from there").into();
            if n == 0 { for k in 1..12usize { let mut b = d.to_vec(); for j in 0..40 { let at = (k * 7919 + j * 15_485_863) % b.len(); b[at] = b[at].wrapping_add(k as u8); } if let Some(mut s) = read(&b.into()) { let _ = s.by_ref().take(300_000).count(); let _ = s.try_seek(Duration::from_secs(9)); let _ = s.take(100_000).count(); } } } // damaged, it is over early
            let mut s = read(&d).expect("it can be read"); assert!(s.total_duration().is_some_and(|t| t.as_secs() > 20), "{key}"); assert!(s.by_ref().take(400_000).any(|v| v.abs() > 0.01), "{key} is silent"); s.try_seek(Duration::from_secs(10)).expect("to somewhere in it"); assert!(s.next().is_some()); n += 1; }
        assert!(n >= 5, "{n}"); assert!(came_with("/media/a.mp3", std::path::Path::new("t")).is_none() && came_with("song/../house.json", std::path::Path::new("t")).is_none());
    }
}
