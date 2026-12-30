//! Pictures that move: clips in what somebody posted, and GIFs. The address of a picture says how it is shaped, and of one that moves also for how
//! long and where the rest of it is: "/media/x.jpg?w=960#0.5625~12.4~/media/y.mp4". Whoever has the address has all of it, wherever it is shown.
//! One of them moves at a time, the one that is looked at. The shell plays it and hands over its pictures; they take the still's place.
//! Beside it small ones may go round without a sound (`flick`): what is stuck on a story, a page of GIFs to choose from.
use super::*;

/// What the shell plays now: into which picture, from where, and whether it can be heard.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Clip { pub id: u32, pub url: String, pub loud: bool, /// from here on, in seconds; nothing: from where it was left
    pub at: Option<f32> }
#[derive(Default)]
pub(super) struct Reel { on: Option<u32>, /// the one that is looked at now and since when: one that is only scrolled past does not begin
    pub(super) eyed: Option<(u32, f32)>, loud: bool, /// the small ones in this picture of the window
    pub(super) few: Vec<Clip>, /// the last picture the shell brought of a clip: which, and when
    fed: Option<(u32, f32)> }
/// So many small ones move at once: a machine has only so many hands for it, and more is a flicker.
const FEW: usize = 12;
/// Smaller than this it is a sign for something, and stands still.
const LEAST: f32 = 88.0;
const RESTED: f32 = 0.22;

/// The address of a picture, with what it is the still of.
pub(super) fn moving(still: &str, seconds: f32, film: &str) -> String { format!("{still}{}~{seconds:.1}~{film}", if still.contains('#') { "" } else { "#" }) }
/// How it is shaped, how many dots it has when they are few ("#1.0000x16x16"), for how long it moves (0: nobody said), and where the film is.
pub(super) fn shape(key: &str) -> Option<f32> { key.rsplit_once('#')?.1.split(['~', 'x']).next()?.parse().ok() }
pub(super) fn grain(key: &str) -> Option<[f32; 2]> { let mut p = key.rsplit_once('#')?.1.split('~').next()?.split('x').skip(1); Some([p.next()?.parse().ok()?, p.next()?.parse().ok()?]) }
pub(super) fn film(key: &str) -> Option<(f32, &str)> { let mut p = key.split_once('#')?.1.splitn(3, '~'); p.next()?; Some((p.next()?.parse().ok()?, p.next()?)) }
/// The film of a clip that was made ready here, which goes up by itself. (A GIF is its own.)
pub(super) fn own_film(key: &str) -> Option<&str> { film(key).map(|f| f.1).filter(|f| f.starts_with("my-") && f.ends_with(".mp4")) }
/// A GIF of GIPHY's: its films have no sound, and are shown from where GIPHY keeps them.
pub(super) fn giphy(url: &str) -> bool { url.strip_prefix("https://").and_then(|u| u.split('/').next()).is_some_and(|h| h == "giphy.com" || h.ends_with(".giphy.com")) }
/// One that was chosen, as the address of a picture that moves.
pub(super) fn of_gif(g: &crate::data::Gif) -> String { moving(&format!("{}#{:.4}", g.still, g.w as f32 / g.h.max(1) as f32), 0.0, &g.url) }
/// A message that is a GIF and nothing else is the address of its film, with its size behind it (web/src/lib/fx/gifMessage.ts): "https://media2.giphy.com/media/x/giphy.mp4?cid=1#w=480&h=270".
pub(super) fn gif_in(said: &str) -> Option<String> {
    let t = said.trim(); if t.len() > 1000 || t.contains(char::is_whitespace) || t.contains('~') || !giphy(t) { return None; } let (url, size) = t.split_once('#').unwrap_or((t, "")); let (path, more) = url.split_once('?').map_or((url, String::new()), |(p, q)| (p, format!("?{q}"))); let name = path.rsplit('/').next()?; let first = name.strip_suffix(".mp4")?;
    let n = |k: &str| size.split('&').find_map(|p| p.strip_prefix(k)?.strip_prefix('=')?.parse::<f32>().ok()).filter(|n| *n > 0.0 && *n < 10_000.0); let ratio = n("w").zip(n("h")).map_or(1.0, |(w, h)| w / h); let still = format!("{}{first}_s.gif{more}", &path[..path.len() - name.len()]); Some(moving(&format!("{still}#{ratio:.4}"), 0.0, url))
}
/// The same the other way: what is said for a picture that is one.
pub(super) fn gif_out(key: &str) -> Option<String> { let (_, url) = film(key).filter(|f| giphy(f.1))?; let h = (480.0 / shape(key).unwrap_or(1.0).max(0.05)).round(); Some(format!("{url}#w=480&h={h}")) }
/// Only where it is: what was made here is a file with this name.
pub(super) fn place(key: &str) -> &str { key.split('#').next().unwrap_or(key) }

/// How long an MP4 says it runs. None: it is none, or it is QuickTime's, which not everybody can play.
pub fn runs(b: &[u8]) -> Option<f32> {
    if b.get(4..8)? != b"ftyp" || b.get(8..12)? == b"qt  " { return None; } let k = b.windows(4).position(|w| w == b"mvhd")? + 4; let wide = *b.get(k)? == 1; let n = |at: usize, many: usize| Some(b.get(at..at + many)?.iter().fold(0u64, |n, b| n << 8 | u64::from(*b)));
    let (per, all) = if wide { (n(k + 20, 4)?, n(k + 24, 8)?) } else { (n(k + 12, 4)?, n(k + 16, 4)?) }; let s = all as f64 / per as f64; (per > 0 && s > 0.0 && s < 86_400.0).then_some(s as f32)
}

impl App {
    /// What should be playing.
    pub fn clip(&self) -> Option<Clip> { let id = self.reel.on?; let (_, url) = film(self.photos.get(id as usize)?)?; Some(Clip { id, url: url.into(), loud: self.reel.loud && !self.tune.playing, /* (a story begins at its beginning) */ at: if matches!(self.over, Some(over::Over::Story(_))) { Some(0.0) } else { None } }) }
    /// The small ones that should be going round.
    pub fn flicks(&self) -> Vec<Clip> { self.reel.few.clone() }
    /// Picture `p`, just painted at `r`, moves by itself: `url` is the film or GIF it is the first picture of. What is not said again for the next picture of the window stops.
    pub(super) fn flick(&mut self, pen: &Pen, p: Pic, url: &str, r: [f32; 4]) {
        let Pic::Photo(id) = p else { return }; let k = pen.clip; let seen = r[0] + r[2] > k[0].max(0.0) && r[1] + r[3] > k[1].max(0.0) && r[0] < k[2].min(self.w) && r[1] < k[3].min(self.full);
        if !seen || url.is_empty() || pen.op < 0.4 || self.stand.is_some() || !self.front || self.still || self.house.quiet == 2 || self.reel.few.len() >= FEW || self.reel.on == Some(id) || self.reel.few.iter().any(|c| c.id == id) { return; }
        self.reel.few.push(Clip { id, url: url.into(), loud: false, at: None });
    }
    /// The shell brought the next picture of one.
    pub fn clip_goes(&mut self, id: u32) { if self.reel.on == Some(id) { self.reel.fed = Some((id, self.time)); } }
    /// Does the one that is looked at move? One that is still on its way, or waits for the net, does not.
    pub(super) fn reel_goes(&self) -> bool { self.reel.on.is_some() && self.reel.fed.is_some_and(|f| Some(f.0) == self.reel.on && self.time - f.1 < 0.5) }
    pub(super) fn film_in(&self, p: Pic) -> Option<(f32, &str)> { let Pic::Photo(n) = p else { return None }; film(self.photos.get(n as usize)?) }
    /// Something else took the sound: a call, headphones pulled out. It goes on without.
    pub fn clip_hushed(&mut self) { self.reel.loud = false; }
    pub(super) fn loud(&mut self) { self.reel.loud ^= true; if self.reel.loud { self.hush(); } self.asks.push(Ask::Tick); }
    /// Which of them is looked at: of those on the window the one nearest to where the eye rests. `page`: what lies under the bars; `up`: what lies over them.
    pub(super) fn look_at_reel(&mut self, page: &[Item], up: &[Item]) {
        if self.stand.is_some() { return; } // (a picture for comparing: nothing begins and nothing stops)
        let up = if self.over.is_some() { &up[self.touch.lifted.min(up.len())..] } else { up }; let eye = self.top + self.h * 0.46; let on = self.reel.on;
        let still = !self.front || self.house.quiet == 2 || self.near.who.is_some(); let best = |v: &[Item]| v.iter().filter_map(|i| {
            let Pic::Photo(n) = i.pic else { return None }; self.film_in(i.pic)?; let q = &i.quad; let (c, h, k) = ([q.a[1], q.a[2]], q.b, q.clip); if h[3] < 0.5 || h[0].min(h[1]) * 2.0 < LEAST { return None; }
            let r = [(c[0] - h[0]).max(k[0]).max(0.0), (c[1] - h[1]).max(k[1]).max(self.top), (c[0] + h[0]).min(k[2]).min(self.w), (c[1] + h[1]).min(k[3]).min(self.full)]; let seen = (r[2] - r[0]).max(0.0) * (r[3] - r[1]).max(0.0) / (h[0] * h[1] * 4.0); if seen < 0.4 { return None; }
            Some((n, ((r[1] + r[3]) / 2.0 - eye).abs() - if on == Some(n) { 60.0 } else { 0.0 })) }).min_by(|a, b| a.1.total_cmp(&b.1)).map(|b| b.0);
        let now = if still { None } else { best(up).or_else(|| if self.over.is_some() { None } else { best(page) }) };
        match now { None => (self.reel.on, self.reel.eyed) = (None, None), Some(n) if on == Some(n) => {} Some(n) => { let since = self.reel.eyed.filter(|e| e.0 == n).map_or(self.time, |e| e.1); self.reel.eyed = Some((n, since)); self.reel.on = if self.time - since >= RESTED { Some(n) } else { None }; } }
    }
    /// Is one about to begin? Then the window is painted on until it does.
    pub(super) fn reel_waits(&self) -> bool { self.reel.on.is_none() && self.reel.eyed.is_some() }
    /// On a picture that moves: for how long, until it does; then whether it can be heard, which is pressed. `foot`: at its foot, not at its top.
    pub(super) fn reel_sign(&mut self, pen: &mut Pen, p: Pic, r: [f32; 4], foot: bool) {
        let Some((secs, url)) = self.film_in(p) else { return }; if r[2] < LEAST || r[3] < LEAST { return; } let sound = url.to_ascii_lowercase().ends_with(".mp4") && !giphy(url); let on = matches!(p, Pic::Photo(n) if self.reel.on == Some(n)); let end = r[1] + r[3] - 24.0; let y = if foot { end } else { (r[1] + 24.0).max(self.top + 28.0).min(end) }; let dark = [0.0, 0.0, 0.0, 0.5];
        if on && sound { let m = [r[0] + r[2] - 26.0, y]; pen.flat([m[0] - 16.0, m[1] - 16.0, 32.0, 32.0], dark, 16.0, 0, 0.0, None); self.knob(pen, m, if self.clip().is_some_and(|c| c.loud) { icons::SOUND } else { icons::MUTE }, 18.0, WHITE, Act::Loud); return; }
        if on { return; } let t = if !sound { "GIF".to_string() } else { let s = secs.round().max(1.0) as u32; format!("{}:{:02}", s / 60, s % 60) }; let look = Look { size: 12.5, bold: true, ..Look::default() }; let tw = pen.kit.ty.measure(&t, None, look).0; let lead = if sound { 17.0 } else { 0.0 }; let q = [r[0] + r[2] - tw - lead - 28.0, y - 13.0, tw + lead + 18.0, 26.0]; pen.flat(q, dark, 13.0, 0, 0.0, None);
        if sound { pen.icon([q[0] + 17.0, y], icons::PLAY, 13.0, WHITE, 1.0); } pen.text(q[0] + 9.0 + lead, y - 9.0, &t, None, look, WHITE, 1.0);
    }
    /// What a message is that has no words.
    pub(super) fn sent(&self, m: &Msg) -> &'static str { if m.paper.is_some() { return self.tr("ส่งไฟล์"); } self.tr(match m.photo.as_deref().and_then(film) { Some((_, u)) if giphy(u) || !u.to_ascii_lowercase().split('?').next().is_some_and(|u| u.ends_with(".mp4")) => "ส่ง GIF", Some(_) => "ส่งคลิป", None => "ส่งรูป" }) }
    /// It runs longer than what is put up may, and this machine cannot cut it.
    pub fn clip_too_long(&mut self) { self.arrives(None); self.tell("คลิปยาวไป ลงได้ไม่เกิน 30 วินาที"); }
    /// Somebody chose a film; it is being made small, which takes a moment.
    pub fn clip_coming(&mut self) { if !self.film_next() { self.tell("กำลังเตรียมคลิป..."); } }
    /// Something that moves was made ready on this machine: `key` is its still, `film` the rest. `cut`: only the beginning of it was taken.
    pub fn add_clip(&mut self, key: &str, shape: f32, seconds: f32, film: &str, cut: bool) {
        let whole = moving(&format!("{key}#{shape:.4}"), seconds, film); let gif = film == key; let post = matches!(self.over, Some(over::Over::Make(_))) || self.over.is_none() && self.chat.is_none() && self.pop.is_none() && matches!(self.place, Place::Crew(_) | Place::Feed);
        let talk = self.taker().is_some();
        // (what was asked for says itself what it is for)
        let (post, talk) = self.next_goal().unwrap_or((post, talk));
        // a GIF is a picture wherever pictures go; under a post stands a picture and no clip
        let under = matches!(self.goal_talk().or_else(|| self.taker()), Some(To::Under(_))); if post || talk && (gif || !under) { self.add_photo(&whole); if cut { self.tell(if talk { "เอามา 1 นาทีแรก" } else { "เอามา 30 วินาทีแรก" }); } } else if gif { self.photo_moves(key); self.add_photo(&if key.contains('#') { key.to_string() } else { format!("{key}#{shape:.4}") }); } else { self.arrives(None); self.tell(if under { "ใต้โพสต์ส่งได้แค่รูป" } else { "ตรงนี้ใส่คลิปไม่ได้" }); }
    }
}
