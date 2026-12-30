//! What plays where it stands: a film or a song at an address somebody sent, on its own card, for whoever pressed it and for nobody else. (Together it is show.rs.)
//! There is one player in the app and not two: the page both use lies in the shell (engine/live/src/show.ts), and it is there only while something is on.
//! Nothing of anybody goes to the place it comes from before it is pressed, and once the card is out of sight the player goes too.
use super::{bar::solid, leads::{self, Card}, net::s, *};
use serde_json::Value;
use std::collections::HashSet;

/// How something plays: `in` in the place's own player, as it is; `film` and `gif` as the file it is; `ug` a song of UG COLDTER, which has no player to be seen. `tall`: how high its own player is, where it says so.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Play { pub src: &'static str, pub id: String, pub tall: Option<f32> }
/// Where a card stands: under something said, under the words of a post, on somebody's page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Spot { Said(To, usize), Post(usize), Room(usize) }
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Do { Play(Spot), /// the way there: in the browser, or in here when it is ours
    Out(Spot), /// puts it on for everybody in that talk
    Both(Spot), /// a song waits, or goes on; to where one pressed on its line
    Hold, Seek, Shut }
#[derive(Clone, Debug)]
struct Now { key: String, /// which card, whatever comes before it in the list
    seat: String, spot: Spot, play: Play, goes: bool, /// where it was at `at` (ms), of how long
    pos: f64, at: i64, long: f64, is: &'static str, /// where the player lies, what of that is seen, how round; and since when nobody sees the card
    pane: Option<([f32; 4], [f32; 4], f32)>, seen: bool, lost: Option<f32>, sec: i64, /// it was painted once; how far the list has to go so that all of it is in sight: a card that had no picture grew, and a talk grows upwards
    placed: bool, short: f32 }
/// Whose page it is over, what is in it, and whether it is still to begin by itself.
#[derive(Clone, Debug)]
struct Up { who: usize, url: String, begins: bool }
#[derive(Default)]
pub(super) struct Lone { now: Option<Now>, count: u32, /// what somebody's page brought up in a small window over it
    up: Option<Up>, /// what turned out not to play in here: from then on it is a link
    dud: HashSet<String>, line: [f32; 4] }

/// Whose players may lie in the app: those the server makes the address of (worker/links/providers). The page that holds them looks once more.
const PLAYERS: [&str; 9] = ["www.youtube-nocookie.com", "www.tiktok.com", "player.vimeo.com", "open.spotify.com", "w.soundcloud.com", "embed.music.apple.com", "www.instagram.com", "www.threads.com", "www.threads.net"];
pub(super) fn known(src: &str) -> bool { src.strip_prefix("https://").and_then(|r| r.split(['/', '?', '#']).next()).is_some_and(|h| PLAYERS.contains(&h) || matches!(h, "player.twitch.tv" | "clips.twitch.tv")) }
/// Is this the address of something one hears or watches, at a place whose player may lie in here?
fn plays_at(url: &str) -> bool { let h = leads::host(url).to_lowercase(); let h = h.strip_prefix("m.").unwrap_or(&h); matches!(h, "youtube.com" | "music.youtube.com" | "youtu.be" | "soundcloud.com" | "on.soundcloud.com" | "open.spotify.com" | "spotify.link" | "ug.coldter.com" | "music.apple.com" | "tiktok.com" | "vm.tiktok.com" | "vt.tiktok.com" | "vimeo.com" | "clips.twitch.tv" | "twitch.tv") }
/// How long a card may be out of sight before what it plays ends.
const GONE: f32 = 0.8;

impl Spot {
    /// What pressing the words of the card does.
    pub(super) fn out(self) -> Act { match self { Spot::Said(to, k) => Act::Link(to, k), _ => Act::Lone(Do::Out(self)) } }
}
impl App {
    /// The words with the address in them, for a card there.
    fn address_at(&self, spot: Spot) -> Option<String> { match spot { Spot::Said(to, k) => self.house.talk(to).get(k).map(|m| m.text.clone()), Spot::Post(k) => self.house.posts.get(k).map(|p| p.text.clone()), Spot::Room(_) => self.lone.up.as_ref().map(|u| u.url.clone()) } }
    fn seat(&self, spot: Spot) -> String { match spot { Spot::Said(to, k) => self.house.talk(to).get(k).map_or(String::new(), |m| format!("said {}", m.id)), Spot::Post(k) => self.house.posts.get(k).map_or(String::new(), |p| format!("post {}", p.id)), Spot::Room(i) => format!("room {}", self.house.rooms[i].id) } }
    /// Can it play on its card, on this machine? Where not, pressing it opens the place itself.
    pub(super) fn can_play(&self, c: &Card) -> bool { self.together.can && self.net.on() && c.play.as_ref().is_some_and(|p| !self.lone.dud.contains(&p.id)) }
    /// Is this what plays now?
    pub(super) fn alone_at(&self, spot: Spot, c: &Card) -> bool { self.lone.now.as_ref().is_some_and(|n| c.play.as_ref() == Some(&n.play) && n.seat == self.seat(spot)) }
    pub(super) fn lone(&mut self, d: Do) {
        self.asks.push(Ask::Tick); self.web.rev += 1;
        match d {
            Do::Play(spot) => { let Some(text) = self.address_at(spot) else { return }; let Some(c) = self.card_of(&text) else { return }; if self.alone_at(spot, &c) { return self.lone(Do::Hold); } self.play_card(spot, &c); }
            Do::Out(spot) => if let Some(url) = self.address_at(spot).as_deref().and_then(leads::link).map(String::from) { match self.ours(&url).map(String::from) { Some(p) => self.go(&p), None => self.asks.push(Ask::Open { url }) } },
            Do::Both(spot) => if let (Spot::Said(to, _), Some(url)) = (spot, self.address_at(spot).as_deref().and_then(leads::link).map(String::from)) { self.alone_over(); self.show_put(to, &url); },
            Do::Hold => { let at = self.now(); if let Some(n) = &mut self.lone.now { n.pos = n.spot_at(at); n.at = at; n.goes ^= true; } }
            Do::Seek => {} Do::Shut => { self.lone.up = None; self.alone_over(); }
        }
    }
    fn play_card(&mut self, spot: Spot, c: &Card) {
        let Some(play) = c.play.clone().filter(|_| self.can_play(c)) else { return self.lone(Do::Out(spot)) };
        // (two things are never heard at once. What one is at with others is not left for it, without a word)
        if self.at_something() { return self.tell("ออกจากที่ดูด้วยกันอยู่ก่อน ถึงจะเล่นอันนี้ได้"); }
        self.hush(); self.clip_hushed(); self.web.play.loud = false; self.lone.count += 1; let (key, at, seat) = (format!("alone:{}", self.lone.count), self.now(), self.seat(spot));
        self.lone.now = Some(Now { key, seat, spot, play, goes: true, pos: 0.0, at, long: c.long as f64, is: "", pane: None, seen: true, lost: None, sec: 0, placed: false, short: 0.0 });
    }
    /// The song on its line, moved to where it was pressed.
    pub(super) fn alone_seek(&mut self, x: f32) { let l = self.lone.line; let at = self.now(); if let Some(n) = self.lone.now.as_mut().filter(|n| n.long > 0.0 && l[2] > 0.0) { n.pos = ((x - l[0]) / l[2]).clamp(0.0, 1.0) as f64 * n.long; n.at = at; n.goes = true; } }
    /// It ends, and its player goes.
    pub(super) fn alone_over(&mut self) { if self.lone.now.take().is_some() { self.web.rev += 1; self.asks.push(Ask::Tick); } }
    /// Once a frame: out of sight for a moment it is over, and the line under a song moves once a second.
    pub(super) fn alone_on(&mut self) {
        if let Some((to, up)) = self.lone.now.as_mut().and_then(|n| if let Spot::Said(to, _) = n.spot { Some((to, std::mem::take(&mut n.short))) } else { None }).filter(|s| s.1 > 0.0) && !matches!(to, To::Under(_)) { self.slide(if self.pop == Some(to) { Pane::Small(to) } else { Pane::Talk(to) }, [0.0, up]); self.asks.push(Ask::Tick); }
        let (t, now) = (self.time, self.now()); let Some(n) = &mut self.lone.now else { return }; let sec = n.spot_at(now) as i64; if n.play.src == "ug" && n.goes && sec != n.sec { n.sec = sec; self.asks.push(Ask::Tick); }
        if n.seen { n.lost = None; } else if t - *n.lost.get_or_insert(t) > GONE { self.alone_over(); }
    }
    /// Where the player lies in this frame, as the card is painted. What stands there until it has come, and while something lies over it, is what was there before.
    pub(super) fn alone_lies(&mut self, pen: &mut Pen, a: [f32; 4], clip: [f32; 4], round: f32, _full: bool) {
        let cut = [a[0].max(clip[0]), a[1].max(clip[1]), (a[0] + a[2]).min(clip[2]), (a[1] + a[3]).min(clip[3])]; let cut = [cut[0], cut[1], cut[2] - cut[0], cut[3] - cut[1]]; let Some(n) = &mut self.lone.now else { return }; n.seen = true; if !n.placed { n.placed = true; n.short = clip[1] + 12.0 - a[1]; } if cut[2] > 1.0 && cut[3] > 1.0 { n.pane = Some((a, cut, round)); }
        if n.is.is_empty() || n.is == "loads" { pen.flat(a, [0.0, 0.0, 0.0, 0.45], round, 0, 0.0, None); let t = self.tr("กำลังเปิด"); pen.text(a[0] + a[2] / 2.0, a[1] + a[3] / 2.0 - 10.0, t, None, Look { size: 13.5, side: Side::Centre, max: a[2] - 20.0, ..Look::default() }, WHITE, 1.0); }
    }
    /// The frame is done. The player lies over everything here, so it steps aside while something else lies over the card.
    pub(super) fn alone_done(&mut self) {
        // (a story has a sound of its own)
        if matches!(self.over, Some(over::Over::Story(_))) { return self.alone_over(); }
        let Some(n) = &self.lone.now else { return }; let to = if let Spot::Said(to, _) = n.spot { Some(to) } else { None }; let post = matches!(n.spot, Spot::Post(_)) || matches!(to, Some(To::Under(_)));
        let over = self.menu.is_some() || self.touch.moves() || self.picking() || self.shelf.open || self.near.who.is_some() || self.lift.x != self.lift.to || match (&self.over, post) { (None, _) => false, (Some(over::Over::Post(_)), true) => false, _ => true } || match self.pop { Some(p) => to != Some(p) || self.pops.x < 0.995, None => false };
        if over && let Some(n) = &mut self.lone.now { n.pane = None; }
    }
    /// A new frame begins: whether the card is there is seen anew. (While a sheet lies over it, it is not painted and not gone either.)
    pub(super) fn alone_anew(&mut self) { self.lone.line = [0.0; 4]; if let Some(n) = &mut self.lone.now { n.pane = None; n.seen = false; } }
    /// How the page with the player should be for it.
    pub(super) fn alone_now(&self) -> Option<AloneNow> { let n = self.lone.now.as_ref()?; Some(AloneNow { key: n.key.clone(), id: if n.play.id.starts_with('/') { format!("{}{}", self.net.site, n.play.id) } else { n.play.id.clone() }, src: n.play.src, goes: n.goes, pos: n.pos, at: n.at, long: n.long, pane: n.pane }) }
    /// What that page said about it: believed only about what is on, and only these few words.
    pub(super) fn alone_said(&mut self, v: &Value) {
        let at = self.now(); let Some(n) = self.lone.now.as_mut().filter(|n| n.key == s(v, "key")) else { return }; let sane = |k: &str| v[k].as_f64().filter(|p| (0.0..86_400.0).contains(p));
        match s(v, "is") { "loads" => n.is = "loads", "plays" => n.is = "plays", "waits" => n.is = "waits", "broken" => { let n = self.lone.now.take().expect("on"); self.lone.dud.insert(n.play.id); self.tell("อันนี้เล่นในแอปไม่ได้"); } _ => {} }
        if let Some(n) = &mut self.lone.now { match s(v, "do") { k @ ("play" | "pause") => if let Some(p) = sane("pos") { (n.pos, n.at, n.goes) = (p, at, k == "play"); }, "duration" => if let Some(d) = sane("d").filter(|d| *d > 0.0) { n.long = d; }, "ended" => { self.lone.now = None; self.lone.up = None; } _ => {} } } self.web.rev += 1; self.asks.push(Ask::Tick);
    }
    // ---- the song of a page, or a film somebody stuck on it, when it is somewhere else: it comes up in a small window over the page, as they did
    /// Somebody pressed it. Pressed once more it goes. Where it cannot play in here it is opened where it is.
    pub(super) fn song_up(&mut self, i: usize, url: String) {
        if !self.together.can || !self.net.on() || !plays_at(&url) { self.asks.push(Ask::Open { url }); return; } let was = self.lone.up.take(); self.alone_over(); self.web.rev += 1; self.asks.push(Ask::Tick); if was.is_none_or(|u| u.who != i || u.url != url) { self.lone.up = Some(Up { who: i, url, begins: true }); }
    }
    /// It lies at the foot of the window, made of what their page is made of, and goes when one leaves.
    pub(super) fn song_over(&mut self, pen: &mut Pen) {
        let Some(u) = self.lone.up.clone() else { return }; let i = u.who; if !self.place.paged() || self.cover.to != 0.0 || self.cur() != i { self.lone.up = None; return self.alone_over(); }
        let l = self.lead_of(&u.url).map(|l| l.0); let c = self.card_of(&u.url); if c.as_ref().map_or(l.is_none() && self.knows(&u.url), |c| !self.can_play(c)) { self.lone.up = None; self.asks.push(Ask::Open { url: u.url }); return; }
        let own = self.dressy(i); let [w, h] = match &l { Some(l) if c.is_some() => self.lead_box(pen, l, self.w - 24.0, own.as_ref(), Spot::Room(i)), _ => [220.0, 52.0] }; let [top, high] = self.view(); let y = (top + high - h - if self.wide() { 24.0 } else { 14.0 }).round(); let x = if self.wide() { self.w - w - 28.0 } else { ((self.w - w) / 2.0).round() }; let r = [x, y, w, h];
        self.shade(pen, r, 16.0); if own.is_none() { let c = self.tone(); pen.flat(r, c.paper, 16.0, 0, 0.0, None); } self.hot(pen, r, Act::Panel);
        self.within(own.as_ref(), |a| if let (Some(l), true) = (&l, c.is_some()) { a.lead_card(pen, l, r, own.as_ref(), Spot::Room(i)); } else { a.box_to_press(pen, own.as_ref(), r, 16.0); let (c, t) = (a.tone(), a.tr("กำลังเปิด")); pen.text(x + w / 2.0, y + 16.0, t, None, Look { size: 14.0, side: Side::Centre, max: w - 20.0, ..Look::default() }, c.soft, 1.0); });
        let t = self.tone(); self.round_key(pen, [x + w - 6.0, y - 4.0], 15.0, icons::CLOSE, solid(t.ink), [t.paper[0], t.paper[1], t.paper[2]], Act::Lone(Do::Shut)); if u.begins && c.is_some() { if let Some(u) = &mut self.lone.up { u.begins = false; } self.lone(Do::Play(Spot::Room(i))); }
    }
    /// Under the name of a song: what plays it, its line and how long it is, and what puts it on for both.
    pub(super) fn song_keys(&mut self, pen: &mut Pen, p: &Card, [x, y, w]: [f32; 3], s: Option<&suit::Suit>, spot: Spot, on: bool) {
        let c = self.tone(); let can = self.can_play(p); let cy = y + 24.0; let z = 19.0; let now = self.now(); let own = p.play.as_ref().is_some_and(|p| p.src == "ug"); let n = self.lone.now.as_ref().filter(|_| on); let goes = n.is_some_and(|n| n.goes); let (at, long) = n.map_or((0.0, p.long as f64), |n| (n.spot_at(now), if n.long > 0.0 { n.long } else { p.long as f64 }));
        self.play_key(pen, [x + z, cy], z, s, if can { Act::Lone(Do::Play(spot)) } else { spot.out() }, goes); let end = x + w - self.both_key(pen, p, [x + w, cy], spot); let l = x + z * 2.0 + 12.0;
        if own && long > 0.0 { let t = leads::clock(if on { at as f32 } else { long as f32 }); let tw = self.long(pen, &leads::clock(long as f32), 12.0, false).max(self.long(pen, &t, 12.0, false)) + 8.0; let line = [l, cy - 2.0, (end - l - tw).max(10.0), 4.0]; self.label(pen, [line[0] + line[2] + 8.0, cy - 8.5, tw], &t, 12.0, false, c.soft); pen.flat(line, [c.ink[0], c.ink[1], c.ink[2], 0.2], 2.0, 0, 0.0, None); if on { let k = (at / long).clamp(0.0, 1.0) as f32; let a = s.map_or(solid(c.ink), |s| self.cloth(s).accent); pen.flat([line[0], line[1], (line[2] * k).max(4.0), 4.0], a, 2.0, 0, 0.0, None); self.lone.line = line; self.hot(pen, [line[0], cy - 16.0, line[2], 32.0], Act::Lone(Do::Seek)); if let Some(n) = &mut self.lone.now { n.seen = true; } } }
        else if p.long >= 1.0 { self.label(pen, [l, cy - 8.5, end - l], &leads::clock(p.long), 12.0, false, c.soft); }
    }
    /// What puts it on for everybody in that talk, where that can be done with it. How much room it took.
    pub(super) fn both_key(&mut self, pen: &mut Pen, p: &Card, [end, cy]: [f32; 2], spot: Spot) -> f32 { let Spot::Said(to, _) = spot else { return 0.0 }; if matches!(to, To::Under(_)) || p.play.is_none() || !matches!(p.app.as_str(), "youtube" | "soundcloud" | "spotify" | "ug") || !self.show_may(to) { return 0.0; } let c = self.tone(); self.knob(pen, [end - 11.0, cy], icons::SOFA, 21.0, c.soft, Act::Lone(Do::Both(spot))); 38.0 }
    /// What such a thing is called for whoever listens.
    pub(super) fn lone_name(&self, d: Do) -> Option<String> {
        let card = |s: Spot| self.address_at(s).and_then(|t| self.card_of(&t)); Some(match d { Do::Play(s) => { let c = card(s)?; let on = self.alone_at(s, &c) && self.lone.now.as_ref().is_some_and(|n| n.goes); if on { self.tr("หยุดไว้ก่อน").into() } else { format!("{} {}", self.tr("เล่น"), if c.title.is_empty() { c.line.as_str() } else { c.title.as_str() }) } } Do::Out(s) => return self.address_at(s).map(|t| self.lead_said(&t)), Do::Both(s) => self.tr(if card(s)?.of == leads::Of::Song { "ฟังด้วยกัน" } else { "ดูด้วยกัน" }).into(), Do::Hold => self.tr("หยุดไว้ก่อน").into(), Do::Seek => { let n = self.lone.now.as_ref()?; format!("{}, {} / {}", self.tr("เลื่อนไปตรงอื่น"), leads::clock(n.spot_at(self.now()) as f32), leads::clock(n.long as f32)) } Do::Shut => self.tr("ปิดเครื่องเล่น").into() })
    }
}
/// For the page: what is on, how it goes, and where it lies (all of it, what of it is seen, how round).
pub(super) struct AloneNow { pub key: String, pub id: String, pub src: &'static str, pub goes: bool, pub pos: f64, pub at: i64, pub long: f64, pub pane: Option<([f32; 4], [f32; 4], f32)> }
impl Now { fn spot_at(&self, now: i64) -> f64 { let p = self.pos + if self.goes && now > self.at { (now - self.at) as f64 / 1000.0 } else { 0.0 }; if self.long > 0.0 { p.min(self.long) } else { p } } }
