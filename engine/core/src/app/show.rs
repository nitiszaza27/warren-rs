//! Watching and listening together: in a talk of a crew, between friends, in a group (docs/api.md §22). One thing is on there, and everybody who came to it has it at the same moment, each on a player of their own: YouTube's, SoundCloud's and
//! Spotify's own, or plain sound for UG COLDTER. Those players live on a page the shell keeps (engine/live/src/show.ts); here is what is on, who is at it, what is put on next, and where that page lies.
//! Nothing of theirs is loaded for anybody who only reads the talk: the page is told what to play once you have come to it yourself. The stills and covers come through our own server.
use super::{bar::{solid, Slot, Tone}, icons, net::{all, encode, n, plain, s, Want}, suit::{self, Suit}, together::{RIM, SILL}, *};
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) enum Kind { #[default] Watch, Listen }
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Do { /// the sofa in the head of a talk: what there is to do together; and one of them
    Sofa(To), Pick(To, Kind), Shut, /// a row of what can be put on: for everybody, now; after what is on; out of what comes next
    Now(usize), After(usize), Off(usize), /// to it, and away from it
    Come(To), Go, /// what everybody hears of
    Play, Skip, Seek, Undo, /// for oneself alone: not heard here, how loud it is, and all of the window for it
    Hush, Soft, Large, /// the row of what can be let go for everybody to see, and one of it
    Tray, Toss(usize), /// back to where it is; what went wrong was read
    There, Read }

/// Something that can be on.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Thing { /// one that stands in the row of what comes next has a name of its own there
    key: String, id: String, src: Src, title: String, by: String, art: String, link: String, long: f64, /// who put it on
    who: String }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Src { #[default] Yt, Sc, Sp, Ug }
impl Src {
    fn of(t: &str) -> Src { match t { "sc" => Src::Sc, "sp" => Src::Sp, "ug" => Src::Ug, _ => Src::Yt } }
    fn code(self) -> &'static str { match self { Src::Yt => "yt", Src::Sc => "sc", Src::Sp => "sp", Src::Ug => "ug" } }
    fn name(self) -> &'static str { match self { Src::Yt => "YouTube", Src::Sc => "SoundCloud", Src::Sp => "Spotify", Src::Ug => "UG COLDTER" } }
    fn kind(self) -> Kind { if self == Src::Yt { Kind::Watch } else { Kind::Listen } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum How { #[default] Plays, Waits, Over, /// between friends it does not begin before everybody is there, or somebody says so
    Lobby }
/// What is on where you are. It never says "it is at 61 s", but where it was at a moment of the server's clock.
#[derive(Clone, Debug, Default, PartialEq)]
struct Screen { id: String, now: Thing, next: Vec<Thing>, how: How, pos: f64, at: i64, rev: i64, who: Vec<String>, /// somebody changed it a moment ago: what was on before, and until when that can be had back
    back: Option<(String, i64)>, /// it is new, and begins when everybody's player has it: at `at` at the latest
    gathers: bool, /// how many ms the slowest of the others needs from the server's word to hearing it
    need: i64 }
/// Something you did, that the server has not answered yet. It is so here from the moment it was pressed, and stays so over whatever is heard meanwhile of what the others did.
#[derive(Clone, Debug, PartialEq)]
struct Deed { n: i64, when: i64, body: Value, /// what was on then: what was meant for that is not done to another
    key: String, /// it went over the line that is open, not as a request of its own
    line: bool }
impl Deed {
    fn over(&self, w: &mut Screen) {
        let b = &self.body; let op = s(b, "op"); if op == "remove" { return w.next.retain(|t| t.key != s(b, "key")); } if self.key != w.now.key { return; } let at = n(b, "at"); let pos = b["pos"].as_f64().unwrap_or(w.pos);
        match op {
            "play" => (w.how, w.pos, w.at, w.gathers) = (How::Plays, pos, at, false), "pause" => (w.how, w.pos, w.at, w.gathers) = (How::Waits, pos, at, false),
            "seek" => { w.pos = pos; if !w.gathers { w.at = at; } if w.how == How::Over { w.how = How::Waits; } }
            "go" if w.how == How::Lobby => (w.how, w.at, w.gathers) = (How::Plays, at + GATHER, true), "me" if w.gathers => (w.at, w.gathers) = (at, false),
            "next" if !w.next.is_empty() => { let next = w.next.remove(0); let was = std::mem::replace(&mut w.now, next); w.back = Some((was.title, at + GATHER)); (w.how, w.pos, w.at, w.gathers) = (How::Plays, 0.0, at + GATHER, true); } "undo" => w.back = None, _ => {}
        }
    }
}
/// The same of a talk you are not at: enough to come.
#[derive(Clone, Debug, Default, PartialEq)]
struct Seen { n: usize, who: Vec<String>, title: String, src: Src, art: String }
#[derive(Clone, Debug, Default, PartialEq)]
struct Mine { id: String, /// the server has not said yes yet
    coming: bool, /// when it is told again that you are here
    here: i64, on: Option<Screen>, /// the same as the server said it last, and what you did since
    heard: Option<Screen>, deeds: Vec<Deed>, /// how your own player does, and how many ms it takes to begin
    is: &'static str, begins: i64 }
impl Mine { fn settle(&mut self) { let Some(mut w) = self.heard.clone() else { return }; for d in &self.deeds { d.over(&mut w); } self.on = Some(w); } }
/// What can be put on, and where that is being chosen.
#[derive(Clone, Debug, Default)]
struct Pick { kind: Kind, at: Option<To>, rows: Vec<Row>, shelf: HashMap<Kind, [Vec<Thing>; 3]>, ug: [Vec<Thing>; 2], found: Vec<Thing>, /// what was asked for, and why there is no answer
    asked: String, why: Option<&'static str>, waits: bool, seek: i64, /// this server can look through YouTube
    tube: bool }
#[derive(Clone, Debug, PartialEq)]
enum Row { Head(&'static str), Thing(Thing, bool), Said(&'static str) }
#[derive(Default)]
pub(super) struct Shows { seen: HashMap<String, Seen>, mine: Option<Mine>, /// where the sofa was pressed
    sofa: Option<To>, pick: Pick, pub(super) why: Option<(String, &'static str)>, /// how far the server's clock is ahead: as the quickest answers say, and as that page has found out by asking for nothing else (engine/live/src/clock.ts)
    skew: Vec<(i64, i64)>, own: Option<i64>, /// how long a word takes when nothing holds it up, as that page has seen
    trip: Option<i64>, /// how long the last words of the server took to get here, ms; and how many things were done
    ways: Vec<i64>, deeds: i64, /// where the player lies in this frame
    pub pane: Option<([f32; 4], f32)>, page: bool, told: Option<Show>, sec: (i64, i64), /// until when it stays quieter, for somebody spoke
    quiet: f32, /// it is not heard here; the line by which it is made softer; a film has the whole window
    mute: bool, pub soft: [f32; 4], pub large: bool, /// the window was asked to be as large as the screen
    whole: bool, /// the row of what can be let go is out
    tray: bool, /// the line one presses to move it, and where it was pressed
    line: [f32; 4] }

/// What was asked, and when.
#[derive(Clone, Debug)]
pub(super) enum Letter { Did { talk: String, at: i64, coming: bool, /// which of the things you did (`Deed`); 0: none of them, -1: nor anything one has to hear of when it goes wrong
        n: i64 }, Shelf(Kind), Hot, Found(String), /// what is on in a chat that was opened; and what needs no answer
    On(String), Said }

/// How the page with the player should be (engine/live/src/wire.ts, `Show`).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Show { /// for the shell: where one is, so that it can say goodbye when the app is closed
    talk: Option<String>, page: bool, on: Option<On>, skew: i64, /// how long a word of the server's takes to get here, ms
    way: i64, at: Option<[f32; 4]>, cut: Option<[f32; 4]>, round: f32, vol: u8, low: bool }
#[derive(Clone, Debug, PartialEq, Serialize)]
struct On { key: String, id: String, src: &'static str, status: &'static str, pos: f64, at: i64, duration: Option<f64>, may: bool, /// what it is, for a locked phone
    title: String, by: String, art: String, /// the colour of whoever the place belongs to: SoundCloud's player can be had in any
    tint: Option<String>, /// it begins when everybody has it; and nobody else is at it, so nobody is waited for
    gathers: bool, alone: bool }

/// How long everybody's player is waited for when something new is on, at the most (shared/watch.ts, `gatherMs`); how long an answer to what was pressed may take before it is asked for once more; what somebody needs who does not say it.
const GATHER: i64 = 4000; const ANSWER: i64 = 2500; const NEEDS: i64 = 450;
/// How often it is said that you are still here, and how long something waits after a letter was typed.
const HERE: i64 = 20_000; const REST: i64 = 350;
const ROW: f32 = 66.0;
/// How high a song is while somebody writes on a phone: one of ours, and one that has to be seen in its own player (none of them is made lower than 80).
const LOW: f32 = 52.0;
const LOW_FRAME: f32 = 88.0;
/// What the large key does: stop, go on, or, when it has come to its end, once more.
fn main_sign(o: &Screen) -> &'static str { match o.how { How::Plays => icons::PAUSE, How::Waits | How::Lobby => icons::PLAY, How::Over => icons::AGAIN } }

/// In words, whatever the server said.
fn reason(v: &Value) -> &'static str {
    match s(&v["error"], "code") {
        "watch_only" => "ในห้องนี้คุณดูได้ แต่เลือกไม่ได้", "watch_full" => "ตรงนี้เต็มแล้ว อยู่พร้อมกันได้ 50 คน", "bad_link" => "ใช้ได้กับลิงก์จาก YouTube, SoundCloud, Spotify และ UG", "not_song" => "อันนี้มีหลายเพลง ใช้ลิงก์ของเพลงเดียว", "not_embeddable" => "เจ้าของไม่ให้เปิดนอกแอปของเขา", "not_found" => "ไม่เจอ หรือเจ้าของตั้งเป็นส่วนตัว",
        "app_down" | "search_failed" => "แอปนั้นไม่ตอบ ลองอีกทีในอีกสักพัก", "busy" => "มีคนเปิดอย่างอื่นไปก่อนแล้ว", "no_watch" | "not_watching" => "จบไปแล้ว", "queue_full" => "ต่อคิวเต็มแล้ว ต่อได้ 25 อัน", "other_app" => "ต่อคิวได้แต่ของแอปเดียวกัน", "too_late" => "เริ่มไปแล้ว", "rate_limited" => "ถี่ไปหน่อย รอแป๊บแล้วลองใหม่", "missing_access" => "ห้องนี้เข้าไม่ได้แล้ว", _ => "ต่อเน็ตไม่ติด ลองอีกครั้ง",
    }
}
fn thing(v: &Value) -> Thing { Thing { key: s(v, "key").into(), id: s(v, "id").into(), src: Src::of(s(v, "src")), title: plain(s(v, "title")), by: plain(s(v, "by")), art: s(v, "art").into(), link: s(v, "link").into(), long: v["duration"].as_f64().filter(|d| *d > 0.0).unwrap_or(0.0), who: s(v, "addedBy").into() } }
fn things(v: &Value, k: &str) -> Vec<Thing> { all(v, k).iter().map(thing).filter(|t| !t.id.is_empty()).collect() }
impl Thing { fn url(&self) -> String { if !self.link.is_empty() { return self.link.clone(); } match self.src { Src::Yt | Src::Sc => format!("https://www.youtube.com/watch?v={}", self.id), Src::Sp => format!("https://open.spotify.com/track/{}", self.id), Src::Ug => format!("https://ug.coldter.com/track/{}", self.id) } } }
fn mmss(t: f64) -> String { let t = t.max(0.0) as i64; if t >= 3600 { format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60) } else { format!("{}:{:02}", t / 60, t % 60) } }
/// Every address in what was said.
fn links(t: &str) -> impl Iterator<Item = &str> { t.split(|c: char| c.is_whitespace() || matches!(c, '"' | '<' | '>')).filter(|w| w.starts_with("https://") || w.starts_with("http://")) }
fn host(u: &str) -> &str { let r = u.split("://").nth(1).unwrap_or(u); r.split(['/', '?', '#']).next().unwrap_or("").trim_start_matches("www.").trim_start_matches("m.") }
/// The video an address of YouTube's leads to.
fn tube(u: &str) -> Option<String> {
    let rest = u.split("://").nth(1)?; let path = rest.split_once('/')?.1; let id = match host(u) { "youtu.be" => path, "youtube.com" | "music.youtube.com" => if path.starts_with("watch") { path.split(['?', '&']).find_map(|p| p.strip_prefix("v="))? } else { ["shorts/", "live/", "embed/"].iter().find_map(|p| path.strip_prefix(p))? }, _ => return None };
    let id: String = id.chars().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_')).collect(); (id.len() == 11).then_some(id)
}
fn song(u: &str) -> bool { matches!(host(u), "soundcloud.com" | "on.soundcloud.com" | "open.spotify.com" | "spotify.link" | "ug.coldter.com") }
/// Was an address typed, and not words to look for?
fn address(t: &str) -> bool { let t = t.trim(); !t.contains(char::is_whitespace) && (t.contains("://") || t.starts_with("spotify:") || t.contains('/') && t.contains('.')) }

impl App {
    // ---- between here and the page
    /// How the page with the player should be; None: as it was last told.
    pub fn on_show(&mut self) -> Option<Show> {
        let on = self.shows.mine.as_ref().and_then(|m| m.on.as_ref()).map(|w| On { key: w.now.key.clone(), id: w.now.id.clone(), src: w.now.src.code(), status: match w.how { How::Plays => "playing", How::Waits | How::Lobby => "paused", How::Over => "ended" }, pos: w.pos, at: w.at, duration: (w.now.long > 0.0).then_some(w.now.long), may: self.show_to().is_some_and(|t| self.may_choose(t)), title: w.now.title.clone(), by: w.now.by.clone(), art: w.now.art.clone(), tint: self.show_to().and_then(|t| self.talk_suit(t)).map(|s| { let a = self.cloth(&s).accent; let x = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8; format!("{:02x}{:02x}{:02x}", x(a[0]), x(a[1]), x(a[2])) }), gathers: w.gathers, alone: w.who.len() < 2 });
        // (or what one plays by oneself, on the card of its address: alone.rs)
        let lone = self.alone_now().filter(|_| self.shows.mine.is_none()); let far = lone.as_ref().and_then(|l| l.pane); let on = on.or_else(|| lone.map(|l| On { key: l.key, id: l.id, src: l.src, status: if l.goes { "playing" } else { "paused" }, pos: l.pos, at: l.at, duration: (l.long > 0.0).then_some(l.long), may: true, title: String::new(), by: String::new(), art: String::new(), tint: None, gathers: false, alone: true }));
        let page = self.shows.page; let k = self.enlarged(); let pane = self.shows.pane.or(far.map(|f| (f.0, f.2))).filter(|_| page).map(|p| (p.0.map(|v| v * k), p.1 * k)); let new = Show { talk: self.shows.mine.as_ref().filter(|_| page).map(|m| m.id.clone()), page, on: on.filter(|_| page), skew: self.skew(), way: self.word_takes(8) / 10 * 10, at: pane.map(|p| p.0), cut: pane.map(|p| far.map_or(p.0, |f| f.1.map(|v| v * k))), round: pane.map_or(0.0, |p| p.1), vol: self.how_loud(true), low: self.time < self.shows.quiet };
        if self.shows.told.as_ref() == Some(&new) || self.shows.told.is_none() && !page { return None; } self.shows.told = Some(new.clone()); Some(new)
    }
    /// What that page said. Other people's players are in it: it is believed only about the thing that is on, and only these few words of it.
    pub fn show_said(&mut self, text: &str) {
        let Ok(v) = serde_json::from_str::<Value>(text) else { return }; if s(&v, "t") != "show" { return; } if v["up"].as_bool() == Some(true) { self.shows.told = None; return; } if s(&v, "key").starts_with("alone:") { return self.alone_said(&v); } if let Some(k) = v["skew"].as_i64() { self.shows.own = Some(k); self.shows.trip = v["line"].as_i64().filter(|w| (0..5_000).contains(w)); return; }
        let Some(m) = &mut self.shows.mine else { return }; let Some(w) = m.on.as_ref().filter(|w| w.now.key == s(&v, "key")) else { return }; let (key, how) = (w.now.key.clone(), w.how); let sane = |k: &str| v[k].as_f64().filter(|p| (0.0..86_400.0).contains(p));
        match s(&v, "is") { "" => {} "loads" => m.is = "loads", "plays" => m.is = "plays", "waits" => m.is = "waits", "short" => m.is = "short", "blocked" => m.is = "blocked", "broken" => m.is = "broken", "dumb" => m.is = "dumb", _ => return }
        // (it has it. Whoever is alone has begun by that)
        if v["ready"].as_bool() == Some(true) { m.begins = v["begins"].as_i64().unwrap_or(0).clamp(0, 700); let mut b = json!({ "op": "me", "ready": key, "need": sane("need").unwrap_or(0.0) }); if let Some(at) = v["at"].as_i64().filter(|_| m.on.as_ref().is_some_and(|w| w.gathers)) { b["at"] = json!(at); self.show_press(b); } else { self.show_say(b, -1); } return; } self.web.rev += 1; let may = self.show_to().is_some_and(|t| self.may_choose(t));
        match s(&v, "do") { "play" if may && how == How::Lobby => self.show_go(), "play" if may && how != How::Plays => if let Some(p) = sane("pos") { self.go_together(Some(p)); }, "pause" if may && how == How::Plays => if let Some(p) = sane("pos") { self.stand_still(Some(p)); }, "ended" => { self.show_say(json!({ "op": "ended", "key": key }), -1); } "duration" if may => if let Some(d) = sane("d").filter(|d| *d > 0.0) { self.show_say(json!({ "op": "duration", "key": key, "d": d }), -1); }, _ => {} }
    }
    /// Whether that page should be there: for whoever is at something, or choosing what to put on; never made while something moves. Where nobody needs it, nothing of theirs stays.
    pub(super) fn show_page(&mut self) { if self.shows.mine.is_some() { self.alone_over(); } let need = self.shows.mine.is_some() || self.shows.pick.at.is_some() || self.alone_now().is_some(); if !need { self.shows.page = false; } else if self.together.can && self.time - self.together.still >= 0.1 { self.shows.page = true; } }
    /// The frame is done. The player lies over everything here, so it steps aside while something else lies over the talk.
    pub(super) fn show_done(&mut self, over: bool) { if over || self.touch.moves() || !(self.at_show() && (self.pop.is_none() || self.pop == self.show_to())) { self.shows.pane = None; } }

    // ---- between here and the server
    fn show_ask(&mut self, l: Letter, how: &str, path: String, body: Option<Value>) { if !self.net.on() { return; } let id = self.numbered(Want::Show(l)); /* (never kept to be sent again: what was pressed a minute ago is not wanted any more) */ self.asks.push(Ask::Call { id, method: how.into(), path, body: body.map(|b| b.to_string()) }); }
    /// What the server has to look something up for: a request.
    fn show_do(&mut self, body: Value, coming: bool) { self.show_send(body, coming, 0); }
    fn show_send(&mut self, body: Value, coming: bool, n: i64) { let Some(talk) = self.shows.mine.as_ref().map(|m| m.id.clone()) else { return }; let l = Letter::Did { talk: talk.clone(), at: self.now(), coming, n }; self.show_ask(l, "POST", format!("/api/channels/{talk}/watch"), Some(body)); }
    /// Everything else: over the line that is open already, where nothing stands between it and the others (shared/events.ts, `WATCH`). Where there is none, as a request. True: it went over the line.
    fn show_say(&mut self, body: Value, n: i64) -> bool { let Some(talk) = self.shows.mine.as_ref().map(|m| m.id.clone()) else { return false }; if self.op("WATCH", json!({ "c": talk, "n": n, "b": body })) { return true; } self.show_send(body, false, n); false }
    /// Something is pressed: it is so here at once, your own player hears of it with the next frame, and nobody waits for the answer.
    fn show_press(&mut self, body: Value) {
        let when = self.now(); let Some(key) = self.shows.mine.as_ref().and_then(|m| m.on.as_ref()).map(|w| w.now.key.clone()) else { return }; self.shows.deeds += 1; let n = self.shows.deeds; let line = self.show_say(body.clone(), n); if let Some(m) = &mut self.shows.mine { m.deeds.push(Deed { n, when, body, key, line }); } self.show_settle();
    }
    /// What the server said last, and over it what you did since.
    fn show_settle(&mut self) { self.web.rev += 1; let Some(m) = &mut self.shows.mine else { return }; let was = m.on.as_ref().map(|w| w.now.key.clone()); m.settle(); if m.on.as_ref().map(|w| &w.now.key) != was.as_ref() { m.is = ""; self.hush(); self.clip_hushed(); } }
    /// No answer to something that was pressed: once more, by the other way. What must not be done twice is not; then it is only asked how things are.
    fn show_late(&mut self) {
        let now = self.now(); let Some(m) = &mut self.shows.mine else { return }; if !m.deeds.iter().any(|d| d.line && now > d.when + ANSWER) { return; } let mut again = vec![]; let mut ask = false;
        m.deeds.retain_mut(|d| { if !d.line || now <= d.when + ANSWER { return true; } if matches!(s(&d.body, "op"), "play" | "pause" | "seek" | "go") { (d.line, d.when) = (false, now); again.push((d.body.clone(), d.n)); true } else { ask = true; false } }); for (b, n) in again { self.show_send(b, false, n); } if ask { self.show_do(json!({ "op": "here" }), false); self.show_settle(); }
    }
    /// The answer to that, over the same line.
    pub(super) fn show_did(&mut self, d: &Value) { self.show_way(d); let l = Letter::Did { talk: s(d, "channelId").into(), at: 0, coming: false, n: n(d, "n") }; let no = s(d, "no"); if no.is_empty() { self.show_answer(l, 200, d); } else { self.show_answer(l, 409, &json!({ "error": { "code": no } })); } }
    /// The server wrote this at `now`, by its own clock: so long it was on its way.
    pub(super) fn show_way(&mut self, d: &Value) { let Some(own) = self.shows.own else { return }; let way = self.now() + own - n(d, "now"); if (0..5000).contains(&way) { let v = &mut self.shows.ways; v.push(way); if v.len() > 9 { v.remove(0); } } }
    /// …of ten words so many are here by then. (Some came while everything was still being loaded, and were held up by that and not by the line: nobody is to be waited for because of them.)
    fn word_takes(&self, of_ten: usize) -> i64 { let mut v = self.shows.ways.clone(); v.sort_unstable(); let line = self.shows.trip; v.get(v.len() * of_ten / 10).copied().unwrap_or(line.map_or(80, |l| l + 40)).min(line.map_or(5_000, |l| l + 120)) }
    pub(super) fn show_answer(&mut self, l: Letter, status: u32, v: &Value) {
        let ok = (200..300).contains(&status); self.web.rev += 1;
        match l {
            Letter::Did { talk, at, coming, n: nr } => {
                if ok && at > 0 && n(v, "now") > 0 { let now = self.now(); let trip = (now - at).max(0); self.shows.skew.push((trip, n(v, "now") + trip / 2 - now)); if self.shows.skew.len() > 12 { self.shows.skew.remove(0); } }
                let Some(m) = self.shows.mine.as_mut().filter(|m| m.id == talk) else { return }; let had = m.deeds.len(); m.deeds.retain(|d| nr <= 0 || d.n != nr); let had = m.deeds.len() < had; if ok { m.coming = false; self.show_is(&talk, &v["state"]); if v["inside"].as_bool() == Some(false) { self.show_left(None); } else if had { self.show_settle(); } return; } if had { self.show_settle(); } let why = reason(v);
                if coming || matches!(s(&v["error"], "code"), "no_watch" | "not_watching" | "missing_access") { if coming { if s(&v["error"], "code") == "no_watch" { self.shows.seen.remove(&talk); } self.shows.mine = None; self.shows.why = Some((talk, why)); } else { self.show_left(Some(why)); } } else if nr > 0 || nr == 0 && status != 0 { self.tell(why); }
            }
            Letter::Shelf(k) => if ok { self.shows.pick.tube = v["search"].as_bool() == Some(true); self.shows.pick.shelf.insert(k, [things(v, "sent"), things(v, "here"), things(v, "lately")]); } else { self.shows.pick.shelf.entry(k).or_default(); },
            Letter::On(talk) => if ok { self.web_may(&talk, &v["web"]); if self.shows.mine.as_ref().is_none_or(|m| m.id != talk) { self.show_is(&talk, &v["state"]); } }, Letter::Said => {}
            Letter::Hot => if ok { self.shows.pick.ug = [things(v, "hot"), things(v, "fresh")]; },
            Letter::Found(q) => { let p = &mut self.shows.pick; if p.asked != q { return; } p.waits = false; (p.found, p.why) = if !ok { (vec![], Some(reason(v))) } else if v["video"].is_object() { (vec![thing(&v["video"])], None) } else { (things(v, "results"), None) }; }
        }
    }
    fn skew(&self) -> i64 { if let Some(k) = self.shows.own { return k; } self.shows.skew.iter().min_by_key(|k| k.0).map_or(0, |k| k.1) }
    /// All of what is on in a talk, as whoever is at it hears of it; null: nothing any more.
    pub(super) fn show_is(&mut self, talk: &str, v: &Value) {
        let mine = self.shows.mine.as_ref().is_some_and(|m| m.id == talk); if v.is_null() { self.shows.seen.remove(talk); if mine && !self.shows.mine.as_ref().is_some_and(|m| m.coming) { self.show_left(None); } return; }
        for u in all(v, "people") { self.meet(u); } let who: Vec<String> = all(v, "viewers").iter().filter_map(|w| w.as_str().map(String::from)).collect(); let now = thing(&v["video"]);
        self.shows.seen.insert(talk.into(), Seen { n: who.len(), who: who.clone(), title: now.title.clone(), src: now.src, art: now.art.clone() }); self.web.rev += 1; if !mine { return; } let me = self.house.rooms[0].id.clone(); let here = self.now() + HERE;
        let Some(m) = &mut self.shows.mine else { return }; if !who.contains(&me) { if !m.coming { self.show_left(None); } return; } if m.heard.as_ref().is_some_and(|w| w.id == s(v, "id") && w.rev > n(v, "rev")) { return; } if m.here == 0 { m.here = here; }
        let need = who.iter().filter(|w| **w != me).map(|w| v["peers"][w.as_str()]["need"].as_i64().unwrap_or(NEEDS)).max().unwrap_or(0).clamp(0, 1200); let at = n(v, "at"); let back = v["undo"].is_object().then(|| (plain(s(&v["undo"], "title")), v["undo"]["until"].as_i64().unwrap_or(at)));
        m.heard = Some(Screen { id: s(v, "id").into(), now, next: things(v, "queue"), how: match s(v, "status") { "playing" => How::Plays, "ended" => How::Over, "lobby" => How::Lobby, _ => How::Waits }, pos: v["pos"].as_f64().unwrap_or(0.0), at, rev: n(v, "rev"), who, back, gathers: v["gathers"].as_bool() == Some(true), need }); self.show_settle();
    }
    /// The same for a talk one is not at.
    pub(super) fn show_seen(&mut self, talk: &str, v: &Value) {
        if self.shows.mine.as_ref().is_some_and(|m| m.id == talk && m.on.is_some()) { return; } if !v.is_object() { self.shows.seen.remove(talk); return; }
        let who = all(v, "who").iter().map(|u| { let i = self.meet(u); self.house.rooms[i].id.clone() }).collect(); self.shows.seen.insert(talk.into(), Seen { n: n(v, "n") as usize, who, title: plain(s(v, "title")), src: Src::of(s(v, "src")), art: s(v, "art").into() });
    }
    pub(super) fn show_over(&mut self, talk: &str) { self.web_over(talk); self.shows.seen.remove(talk); if self.shows.mine.as_ref().is_some_and(|m| m.id == talk) { self.show_left(None); } }
    pub(super) fn show_nobody(&mut self) { let (told, own, trip) = (self.shows.told.take(), self.shows.own, self.shows.trip); self.shows = Shows { told, own, trip, ..Shows::default() }; }
    /// The line is new: what happened meanwhile was not heard here.
    pub(super) fn show_again(&mut self) { self.web_again(); let old: Vec<String> = self.shows.seen.keys().filter(|id| self.shows.mine.as_ref().is_none_or(|m| m.id != **id) && self.where_is(id).is_none_or(|t| self.crew_of(t).is_none())).cloned().collect(); for id in old { self.shows.seen.remove(&id); } if self.shows.mine.is_some() { self.show_do(json!({ "op": "lock" }), false); } }
    /// You are not at it any more.
    pub(super) fn show_leave(&mut self) { if self.shows.mine.is_some() { self.show_deed(Do::Go); } }
    fn show_left(&mut self, why: Option<&'static str>) {
        let Some(m) = self.shows.mine.take() else { return }; self.shows.pane = None; self.shows.large = false; self.shows.tray = false; let me = &self.house.rooms[0].id; if let Some(w) = self.shows.seen.get_mut(&m.id) && w.who.contains(me) { w.who.retain(|x| x != me); w.n = w.n.saturating_sub(1); if w.n == 0 { self.shows.seen.remove(&m.id); } } if let Some(why) = why { self.tell(why); }
    }

    // ---- who and where
    fn seen_at(&self, to: To) -> Option<&Seen> { self.shows.seen.get(&self.chat_of(to)?) }
    pub(super) fn show_to(&self) -> Option<To> { self.where_is(&self.shows.mine.as_ref()?.id) }
    pub(super) fn at_something(&self) -> bool { self.shows.mine.is_some() || self.in_any_web() }
    pub(super) fn in_show(&self, to: To) -> bool { self.shows.mine.is_some() && self.show_to() == Some(to) }
    /// Is one at something with others, wherever one is in the app just now?
    pub(super) fn at_any(&self) -> bool { self.shows.mine.is_some() }
    fn at_show(&self) -> bool { let Some(to) = self.show_to() else { return false }; self.place.talks() && self.chat == Some(to) || self.pop == Some(to) }
    pub(super) fn show_away(&self) -> bool { self.shows.mine.is_some() && !self.at_show() }
    /// Whoever may write in a talk decides what is on there; everybody else may come and watch. Between friends everybody does.
    pub(super) fn may_choose(&self, to: To) -> bool { if self.crew_of(to).is_some() { self.crew_silent(to).is_none() } else { self.close(to) || self.in_show(to) } }
    /// The chat that is open was opened just now: is anything on in it? (Of a crew's talks the server says it by itself.)
    pub(super) fn look_in(&mut self) { if let Some(to) = self.pop.or(self.chat).filter(|t| self.crew_of(*t).is_none()) { self.look_at(to); } }
    pub(super) fn look_at(&mut self, to: To) { if let Some(id) = self.chat_of(to).filter(|_| self.net.on() && !self.has_ended(to)) { self.show_ask(Letter::On(id.clone()), "GET", format!("/api/channels/{id}/watch"), None); } }
    /// Nothing is on there yet, and you may put something on.
    pub(super) fn can_put(&self, to: To) -> bool { self.together.can && self.net.on() && self.seen_at(to).is_none() && !self.in_show(to) && !self.web_open(to) && !self.in_web(to) && self.may_choose(to) }
    /// What one could begin together here, for the head of the talk: its sign, what it says beside it where there is room for a word, and what it does. A microphone alone looks like recording, so it never stands
    /// there without its word: where there is no room, it is the sofa, and what comes out of that says what it is. None: nothing to begin.
    pub(super) fn sit_key(&self, to: To, word: bool) -> Option<(&'static str, &'static str, Act)> { /* (between friends the receiver stands beside it, by itself) */ if self.crew_of(to).is_none() { return self.can_put(to).then_some((icons::SOFA, "ทำอะไรด้วยกัน", Act::Show(Do::Sofa(to)))); } if self.can_put(to) || !word && self.can_begin(to) { Some((icons::SOFA, "ทำอะไรด้วยกัน", Act::Show(Do::Sofa(to)))) } else if self.can_begin(to) { Some((icons::MIC, "คุยเสียง", Act::Be(together::Do::In(to)))) } else { None } }
    pub(super) fn sofa_out(&self, to: To) -> bool { self.shows.sofa == Some(to) && (self.can_put(to) || self.can_begin(to) && self.crew_of(to).is_some()) }
    pub(super) fn choosing_for(&self, to: To) -> bool { self.shows.pick.at == Some(to) }
    pub(super) fn show_shut(&mut self) -> bool { let was = self.shows.pick.at.take().is_some() || self.shows.sofa.take().is_some(); if was { self.texts.remove("put"); if self.live == "put" { self.live = ""; } self.asks.push(Ask::Blur); self.web.rev += 1; } was }
    fn at_it(&self, to: To) -> Vec<usize> { let Some(w) = self.seen_at(to) else { return vec![] }; let mut v: Vec<usize> = w.who.iter().filter_map(|w| self.house.find(w)).filter(|i| self.house.rooms[*i].bond != Bond::Blocked).collect(); if v.contains(&0) { v.retain(|i| *i != 0); v.push(0); } v }
    fn who_at(&self, to: To) -> String { let v = self.at_it(to); self.few(&v, self.seen_at(to).map_or(0, |w| w.n)) }
    /// Of a talk, in one line: who is at what. None: nothing is on.
    fn on_line(&self, to: To) -> Option<String> { let w = self.seen_at(to)?; Some(format!("{} {}", self.who_at(to), self.tr(match (w.src.kind(), w.n > 1) { (Kind::Watch, true) => "ดูด้วยกันอยู่", (Kind::Watch, false) => "เปิดวิดีโออยู่", (Kind::Listen, true) => "ฟังเพลงด้วยกันอยู่", (Kind::Listen, false) => "เปิดเพลงอยู่" }))) }
    pub(super) fn on_in(&self, k: usize) -> Option<(String, &'static str)> { let t = self.house.crews[k].talks.iter().filter_map(|t| Some((self.shows.seen.get(&t.id)?.n, &t.id))).max_by_key(|x| x.0)?; let to = self.where_is(t.1)?; Some((self.on_line(to)?, self.on_sign(to)?)) }
    pub(super) fn on_sign(&self, to: To) -> Option<&'static str> { Some(if self.seen_at(to)?.src.kind() == Kind::Watch { icons::SCREEN } else { icons::MUSIC }) }
    /// Where it is now, in seconds; and before it has begun, how long until then.
    fn spot(&self, w: &Screen) -> (f64, i64) { let now = self.now() + self.skew(); let p = w.pos + if w.how == How::Plays && now > w.at { (now - w.at) as f64 / 1000.0 } else { 0.0 }; (if w.now.long > 0.0 { p.min(w.now.long) } else { p }, if w.how == How::Plays { (w.at - now).max(0) } else { 0 }) }

    /// Somebody changed it, and what was on can still be had back.
    fn taken_back(&self, w: &Screen) -> bool { w.back.as_ref().is_some_and(|b| self.now() + self.skew() < b.1) }
    /// It ought to be heard by now, and for a while already: when it is not, that is worth a word.
    fn should_go(&self, w: &Screen) -> bool { w.how == How::Plays && self.now() + self.skew() > w.at + 1500 }

    // ---- doing things
    pub(super) fn show_deed(&mut self, d: Do) {
        match d {
            Do::Sofa(to) => { self.ready_for(to); /* (whether a browser is free is said by nobody unasked, and it may be long since this talk was opened) */ self.look_at(to); self.shows.why = None; self.shows.pick.at = None; self.shows.sofa = if self.shows.sofa == Some(to) { None } else { Some(to) }; }
            Do::Pick(to, k) => { self.shows.sofa = None; self.shows.why = None; if !self.choosing_for(to) { self.texts.remove("put"); } let p = &mut self.shows.pick; if p.at != Some(to) { p.shelf.clear(); } (p.at, p.kind, p.asked, p.why, p.seek, p.waits) = (Some(to), k, String::new(), None, 0, false); p.found.clear(); self.rolls.remove(&Pane::Pick); self.shelf_ask(to, k); if self.wide() { self.live = "put"; self.asks.push(Ask::Focus); } if !self.text("put").trim().is_empty() { self.put_typed(); } }
            Do::Shut => { self.show_shut(); }
            Do::Come(to) => self.come_to(to, json!({ "op": "lock" })),
            Do::Go => { self.show_say(json!({ "op": "leave" }), -1); self.show_left(None); }
            Do::Now(k) | Do::After(k) => { let Some(Row::Thing(t, _)) = self.shows.pick.rows.get(k).cloned() else { return }; let Some(to) = self.shows.pick.at else { return }; let on = self.shows.mine.as_ref().filter(|m| self.where_is(&m.id) == Some(to)).and_then(|m| m.on.as_ref()).is_some();
                if !on { self.show_shut(); self.come_to(to, json!({ "op": "start", "url": t.url() })); } else { let now = matches!(d, Do::Now(_)); self.show_do(json!({ "op": "video", "url": t.url(), "mode": if now { "now" } else { "queue" } }), false); if now { self.show_shut(); } else { self.tell("ต่อคิวแล้ว"); } } }
            Do::Off(k) => if let Some(Row::Thing(t, true)) = self.shows.pick.rows.get(k).cloned() { self.show_press(json!({ "op": "remove", "key": t.key })); },
            Do::Play => { let Some(how) = self.shows.mine.as_ref().and_then(|m| m.on.as_ref()).map(|w| w.how) else { return }; match how { How::Lobby => self.show_go(), How::Plays => self.stand_still(None), How::Waits => self.go_together(None), How::Over => self.go_together(Some(0.0)) } }
            Do::Skip => if let Some(b) = self.show_meant("next") { self.show_press(b); }, Do::Undo => if let Some(b) = self.show_meant("undo") { self.show_press(b); },
            Do::Seek | Do::Soft => {}
            Do::Tray => self.shows.tray ^= true, Do::Toss(k) => return self.toss(k),
            Do::Hush => self.shows.mute ^= true, Do::Large => self.shows.large ^= true,
            Do::There => if let Some(to) = self.show_to() { self.over = None; self.act(Act::Open(to)); }, Do::Read => self.shows.why = None,
        } self.web.rev += 1; self.asks.push(Ask::Tick);
    }
    /// Something can be put on there by whoever sees this, or put after what is on.
    pub(super) fn show_may(&self, to: To) -> bool { self.can_put(to) || self.together.can && self.net.on() && self.in_show(to) && self.may_choose(to) || self.together.can && self.net.on() && self.seen_at(to).is_some() }
    /// This address, for everybody there: now, or after what is on. Where others are at something already, one comes to that first.
    pub(super) fn show_put(&mut self, to: To, url: &str) { if self.in_show(to) { self.show_do(json!({ "op": "video", "url": url, "mode": "queue" }), false); self.tell("ต่อคิวแล้ว"); } else if self.seen_at(to).is_some() { self.show_deed(Do::Come(to)); } else if self.can_put(to) { self.show_shut(); self.come_to(to, json!({ "op": "start", "url": url })); } }
    fn come_to(&mut self, to: To, body: Value) {
        let Some(id) = self.chat_of(to).filter(|_| self.together.can) else { return self.ready_for(to) }; if self.in_show(to) { return; } self.show_leave(); if self.in_any_web() { self.web_deed(browse::Do::Go); } if self.pop != Some(to) && !(self.place.talks() && self.chat == Some(to)) { self.act(Act::Open(to)); }
        self.shows.why = None; self.shows.mine = Some(Mine { id, coming: true, ..Mine::default() }); self.show_do(body, true);
    }
    /// What you do says when it was meant for, by the server's clock, what was on for you, and what you had heard of last: so the server takes that over as it is, and what somebody else did in the same moment is not undone.
    fn show_meant(&self, op: &str) -> Option<Value> { let w = self.shows.mine.as_ref()?.on.as_ref()?; Some(json!({ "op": op, "at": self.now() + self.skew(), "rev": w.rev, "key": w.now.key })) }
    fn show_go(&mut self) { if let Some(b) = self.show_meant("go") { self.show_press(b); } }
    /// It goes on for everybody in the same moment: as soon as the slowest of the others has heard of it and has begun. With nobody else there: as soon as your own player has.
    fn go_together(&mut self, pos: Option<f64>) { let Some(mut b) = self.show_meant("play") else { return }; let Some((w, begins)) = self.shows.mine.as_ref().and_then(|m| Some((m.on.as_ref()?, m.begins))) else { return }; let theirs = if w.who.len() > 1 { (self.word_takes(5) + w.need).min(1100) } else { 0 }; b["at"] = json!(n(&b, "at") + theirs.max(begins)); b["pos"] = json!(pos.unwrap_or(w.pos)); self.show_press(b); }
    fn stand_still(&mut self, pos: Option<f64>) { let Some(mut b) = self.show_meant("pause") else { return }; let Some(w) = self.shows.mine.as_ref().and_then(|m| m.on.as_ref()) else { return }; b["pos"] = json!(pos.unwrap_or_else(|| self.spot(w).0)); self.show_press(b); }
    /// The line was let go at `x`: everybody goes there.
    pub(super) fn show_seek(&mut self, x: f32) { let [l, _, w, _] = self.shows.line; let Some(mut b) = self.show_meant("seek") else { return }; let Some(o) = self.shows.mine.as_ref().and_then(|m| m.on.as_ref()).filter(|o| o.now.long > 0.0 && w > 0.0) else { return }; b["pos"] = json!(f64::from(((x - l) / w).clamp(0.0, 1.0)) * (o.now.long - 1.0).max(0.0)); self.show_press(b); self.asks.push(Ask::Tick); }
    pub(super) fn show_name(&self, d: Do) -> Option<String> {
        let row = |k: usize| match self.shows.pick.rows.get(k) { Some(Row::Thing(t, _)) => t.title.clone(), _ => String::new() };
        Some(match d { Do::Sofa(_) => self.tr("ทำอะไรด้วยกัน").into(), Do::Pick(_, k) => self.tr(match k { Kind::Watch => "ดูด้วยกัน", Kind::Listen => "ฟังด้วยกัน" }).into(), Do::Shut | Do::Read => self.tr("ปิด").into(), Do::Now(k) => format!("{} {}", self.tr("เปิดเลย"), row(k)), Do::After(k) => format!("{} {}", self.tr("ต่อคิว"), row(k)), Do::Off(k) => format!("{} {}", self.tr("เอาออกจากคิว"), row(k)), Do::Come(to) => format!("{} {}", self.tr(self.come_word(to)), self.seen_at(to).map_or(String::new(), |w| w.title.clone())),
            Do::Go => self.tr("ออกจากตรงนี้").into(), Do::Play => self.tr(match self.shows.mine.as_ref().and_then(|m| m.on.as_ref()).map(|o| o.how) { Some(How::Plays) => "หยุดให้ทุกคน", Some(How::Over) => "เล่นอีกครั้ง", Some(How::Lobby) => "เริ่มเลย", _ => "เล่นให้ทุกคน" }).into(), Do::Skip => self.tr("ข้ามไปอันต่อไป").into(), Do::Seek => self.tr("เลื่อนไปตรงอื่น").into(), Do::Hush => self.tr(if self.shows.mute { "เปิดเสียง" } else { "ปิดเสียง" }).into(), Do::Soft => self.tr("ดังแค่ไหนในเครื่องนี้").into(), Do::Large => self.tr(if self.shows.large { "ย่อกลับ" } else { "ดูเต็มจอ" }).into(), Do::Undo => self.tr("เอาอันเดิมกลับมา").into(), Do::Tray => self.tr("ปาของขึ้นจอ").into(), Do::Toss(k) => self.toss_name(k), Do::There => format!("{} {}", self.tr("กลับไปที่"), self.show_to().map_or(String::new(), |t| self.title(t))) })
    }
    fn plays(&self) -> bool { self.shows.mine.as_ref().and_then(|m| m.on.as_ref()).is_some_and(|w| w.how == How::Plays) }
    fn come_word(&self, to: To) -> &'static str { if self.seen_at(to).is_some_and(|w| w.src.kind() == Kind::Listen) { "ฟังด้วย" } else { "ดูด้วย" } }

    // ---- as time goes by
    /// Is there something new to be painted? The time on it changes once a second.
    pub(super) fn show_on(&mut self) -> bool {
        let now = self.now(); if self.shows.pick.seek > 0 && now >= self.shows.pick.seek { self.shows.pick.seek = 0; self.put_ask(); } if self.shows.sofa.is_some_and(|t| self.chat != Some(t) && self.pop != Some(t)) { self.shows.sofa = None; } if self.shows.pick.at.is_some_and(|t| self.pop != Some(t) && !(self.place.talks() && self.chat == Some(t))) { self.show_shut(); }
        self.show_late(); let me = self.house.rooms[0].id.clone(); if self.together.loud.iter().any(|w| *w != me) { self.shows.quiet = self.time + 1.2; } let Some(m) = &mut self.shows.mine else { return false }; if m.here > 0 && now >= m.here { m.here = now + HERE; self.show_do(json!({ "op": "here" }), false); }
        if !self.at_show() { return false; } let sec = self.shows.mine.as_ref().and_then(|m| m.on.as_ref()).map_or(0, |w| { let (p, wait) = self.spot(w); p as i64 * 10 + i64::from(w.gathers && wait > 0) + 2 * i64::from(self.taken_back(w)) + 4 * i64::from(self.should_go(w)) }); let step = if self.plays() && self.shows.mine.as_ref().and_then(|m| m.on.as_ref()).is_some_and(|w| w.now.src == Src::Ug) { self.beat().map_or(0, |t| (t * 12.0) as i64) } else { 0 }; std::mem::replace(&mut self.shows.sec, (sec, step)) != (sec, step)
    }
    /// The words over the list are others now.
    pub(super) fn put_typed(&mut self) { let t = self.text("put").trim().to_string(); let now = self.now(); let p = &mut self.shows.pick; (p.why, p.waits) = (None, !t.is_empty() && (address(&t) || p.kind == Kind::Listen || p.tube)); p.found.clear(); p.asked.clear(); p.seek = if p.waits { now + REST } else { 0 }; self.rolls.remove(&Pane::Pick); self.web.rev += 1; }
    fn put_ask(&mut self) { let q = self.text("put").trim().to_string(); if q.chars().count() < 2 { self.shows.pick.waits = false; return; } self.shows.pick.asked = q.clone(); let e = encode(&q); let path = if address(&q) { format!("/api/watch/lookup?url={e}") } else if self.shows.pick.kind == Kind::Watch { format!("/api/watch/search?q={e}") } else { format!("/api/listen/ug?q={e}") }; self.show_ask(Letter::Found(q), "GET", path, None); }
    /// What was sent in this talk, what was on here before, and what was on elsewhere.
    fn shelf_ask(&mut self, to: To, k: Kind) {
        let Some(id) = self.chat_of(to) else { return }; if self.shows.pick.shelf.contains_key(&k) { return; } let mut sent: Vec<String> = vec![]; for m in self.house.talk(to).iter().rev().take(200) { for u in links(&m.text) { let x = match k { Kind::Watch => tube(u), Kind::Listen => song(u).then(|| u.to_string()) }; if let Some(x) = x && !sent.contains(&x) && sent.len() < 8 { sent.push(x); } } }
        let q = encode(&sent.join(if k == Kind::Watch { "," } else { " " })); self.show_ask(Letter::Shelf(k), "GET", format!("/api/channels/{id}/watch/shelf?kind={}&sent={q}", if k == Kind::Watch { "watch" } else { "listen" }), None); if k == Kind::Listen && self.shows.pick.ug[0].is_empty() { self.show_ask(Letter::Hot, "GET", "/api/listen/ug".into(), None); }
    }
    fn put_rows(&self) -> Vec<Row> {
        let p = &self.shows.pick; let k = p.kind; let t = self.text("put").trim().to_lowercase(); let mut v = vec![]; let empty = Default::default(); let [sent, here, lately] = p.shelf.get(&k).unwrap_or(&empty); let of = |l: &[Thing]| -> Vec<Row> { l.iter().map(|t| Row::Thing(t.clone(), false)).collect() };
        if t.is_empty() {
            if let Some(w) = self.shows.mine.as_ref().and_then(|m| m.on.as_ref()).filter(|w| w.now.src.kind() == k && !w.next.is_empty()) { v.push(Row::Head("ต่อไป")); v.extend(w.next.iter().map(|t| Row::Thing(t.clone(), true))); }
            let mut put = |h: &'static str, l: &[Thing]| if !l.is_empty() { v.push(Row::Head(h)); v.extend(of(l)); }; put("ลิงก์ที่ส่งกันในนี้", sent); put(if k == Kind::Watch { "เคยดูในนี้" } else { "เคยฟังในนี้" }, here); if k == Kind::Listen { put("กำลังมาใน UG COLDTER", &p.ug[0]); put("ออกใหม่ใน UG COLDTER", &p.ug[1]); } put(if k == Kind::Watch { "คุณดูที่อื่นมา" } else { "คุณฟังที่อื่นมา" }, lately);
            if v.is_empty() { v.push(Row::Said(if !p.shelf.contains_key(&k) { "กำลังหา..." } else if k == Kind::Watch { "วางลิงก์จาก YouTube ตรงนี้ แล้วทุกคนที่เข้ามาจะเห็นพร้อมกัน" } else { "วางลิงก์เพลง แล้วทุกคนที่เข้ามาจะได้ยินพร้อมกัน" })); } return v;
        }
        if let Some(w) = p.why { v.push(Row::Said(w)); return v; } v.extend(of(&p.found)); if address(&t) { if v.is_empty() { v.push(Row::Said("กำลังดูว่าคืออะไร...")); } return v; }
        for x in sent.iter().chain(here).chain(lately) { if (x.title.to_lowercase().contains(&t) || x.by.to_lowercase().contains(&t)) && !p.found.iter().any(|f| f.id == x.id && f.src == x.src) { v.push(Row::Thing(x.clone(), false)); } } if v.is_empty() { v.push(Row::Said(if p.waits { "กำลังหา..." } else if k == Kind::Watch && !p.tube { "ตรงนี้หาด้วยชื่อไม่ได้ วางลิงก์จาก YouTube แทนนะ" } else { "ไม่เจอ ลองวางลิงก์แทน" })); } v
    }

    // ---- how it looks
    /// Its still or its cover, all of its light at 1. Where there is none, or it has not come: its sign.
    fn cover_of(&mut self, pen: &mut Pen, art: &str, src: Src, [x, y, w, h]: [f32; 4], round: f32, light: f32) { pen.flat([x, y, w, h], [0.09, 0.09, 0.1, 1.0], round, 0, 0.0, None); if light == 1.0 { pen.icon([x + w / 2.0, y + h / 2.0], if src == Src::Yt { icons::SCREEN } else { icons::MUSIC }, (h * 0.42).min(34.0), [0.62; 3], 1.0); } if !art.is_empty() { let p = self.pic(art); pen.pic([x + w / 2.0, y + h / 2.0], [w / 2.0, h / 2.0], 0.0, round, p, 0.0, light, 0.0); } }
    /// The sofa was pressed: what there is to do together here, side by side.
    fn sofa_strip(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, [x, y, w]: [f32; 3]) -> f32 {
        let mut v: Vec<(&'static str, &'static str, Act)> = vec![]; if self.can_begin(to) && self.crew_of(to).is_some() { v.push((icons::MIC, "คุยเสียง", Act::Be(together::Do::In(to)))); } if self.can_put(to) { v.push((icons::SCREEN, "ดูด้วยกัน", Act::Show(Do::Pick(to, Kind::Watch)))); v.push((icons::MUSIC, "ฟังด้วยกัน", Act::Show(Do::Pick(to, Kind::Listen)))); } if self.can_browse(to) { v.push((icons::WORLD, "เปิดเว็บ", Act::Browse(browse::Do::Open(to)))); } if v.is_empty() { return 0.0; }
        let h = 92.0; self.under_them(pen, s, [x, y, w, h]); let c = self.tone(); let all = (w - 16.0).min(560.0); let l = (x + (w - all) / 2.0).round(); let gap = 8.0; let one = (all - gap * (v.len() - 1) as f32) / v.len() as f32;
        for (k, (path, t, act)) in v.into_iter().enumerate() { let r = [(l + k as f32 * (one + gap)).round(), y + 8.0, one.floor(), h - 16.0]; self.box_to_press(pen, s, r, 18.0); let ink = self.shone(s, &c); let not = if matches!(act, Act::Browse(_)) { self.web_not(to) } else { None }; let up = if not.is_some() { 7.0 } else { 0.0 }; pen.icon([r[0] + r[2] / 2.0, r[1] + 27.0 - up], path, 25.0, ink, if not.is_some() { 0.45 } else { 1.0 }); let t = self.tr(t); let tw = self.long(pen, t, 13.5, true).min(r[2] - 12.0); self.label(pen, [r[0] + (r[2] - tw) / 2.0, r[1] + 46.0 - up, r[2] - 12.0], t, 13.5, true, c.ink); if let Some(t) = not { let t = self.tr(t); let tw = self.long(pen, t, 11.5, true).min(r[2] - 8.0); self.label(pen, [r[0] + (r[2] - tw) / 2.0, r[1] + 58.0, r[2] - 8.0], t, 11.5, true, c.soft); } self.hot(pen, r, act); } h
    }
    /// The colour of whoever the place belongs to, as far as it can be read on their paper.
    fn shone(&self, s: Option<&Suit>, c: &Tone) -> [f32; 3] { s.map_or(c.ink, |s| { let a = self.cloth(s).accent; chats::clear([a[0], a[1], a[2]], c.paper) }) }
    /// A video in a wide talk: it has one side of it to itself, from the head to the foot.
    pub(super) fn stands_beside(&self, to: To, w: f32) -> bool { w >= 960.0 && self.in_web(to) || w >= 960.0 && self.in_show(to) && self.shows.mine.as_ref().and_then(|m| m.on.as_ref()).is_some_and(|o| o.now.src == Src::Yt) }
    /// On a phone, while something is on here: how far the keyboard is up (1: all the way), and whether it is a video. (A machine with keys of its own only shows a low strip there: that is not it.)
    pub(super) fn stoops(&self, to: To) -> (f32, bool) { if !self.wide() && self.in_web(to) { return (if self.types_in_web(to) || self.live == "site" { 0.0 } else { ((self.keys - self.foot - 60.0) / 140.0).clamp(0.0, 1.0) }, true); } let Some(o) = self.shows.mine.as_ref().and_then(|m| m.on.as_ref()).filter(|_| !self.wide() && self.in_show(to)) else { return (0.0, false) }; (((self.keys - self.foot - 60.0) / 140.0).clamp(0.0, 1.0), o.now.src == Src::Yt) }
    /// What was said last, in lines close together, as beside a broadcast: for where a video and the keyboard leave no room for bubbles. Three of them always stand there.
    pub(super) fn close_talk(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, r: [f32; 4]) {
        let [x, y, w, h] = r; let c = self.tone(); match s { Some(s) => self.paper(pen, s, r), None => pen.flat(r, c.paper, 0.0, 0, 0.0, None) } self.hot(pen, r, Act::Panel); let clip = suit::held(pen, r); let n = self.house.talk(to).len(); let mut at = y + h - 6.0; let most = ((h - 6.0) / 3.0).floor(); let lines = if most >= 40.0 { 2 } else { 1 };
        for k in (0..n).rev() { let m = self.house.talk(to)[k].clone(); if m.note || m.state == State::Gone || self.folded(&m) { continue; }             let bold = Look { size: 13.5, bold: true, ..Look::default() }; let who = self.speaker(to, &m); let who = self.fit(pen, &who, bold, w * 0.34); let nw = pen.kit.ty.measure(&who, None, bold).0.ceil(); let text = if m.text.trim().is_empty() { self.tr("รูปภาพ").to_string() } else { self.called_out(to, &m).replace('\n', " ") };
            let look = Look { size: 13.5, max: w - 32.0 - nw - 8.0, ..Look::default() }; let mut t = text; while pen.kit.ty.measure(&t, None, look).1 > 13.5 * 1.42 * lines as f32 + 4.0 { let keep = t.chars().count() * 9 / 10; if keep < 4 { break; } t = t.chars().take(keep).collect::<String>().trim_end().to_string() + "…"; } let th = pen.kit.ty.measure(&t, None, look).1; if at - th - 3.0 < y { break; } at -= th + 3.0; self.rows.push((to, k, [x, at, w, th + 3.0])); let ink = if m.me { c.ink } else { let i = self.house.find(&m.by).unwrap_or(0); let q = self.rank_ink(to, &m.rank).unwrap_or_else(|| self.accent(To::One(i))); chats::clear([q[0], q[1], q[2]], c.paper) };
            pen.text(x + 16.0, at, &who, None, bold, ink, 1.0); pen.text(x + 16.0 + nw + 8.0, at, &t, None, look, c.ink, 1.0); }
        pen.clip = clip;
    }
    /// In a talk, under its head: what is on, or the way to it. Gives back how high that is; 0 where nothing is. `whole`: it has all of this height to itself.
    pub(super) fn on_screen(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, [x, y, w]: [f32; 3], room: f32, whole: Option<f32>) -> f32 {
        if self.shows.why.as_ref().is_some_and(|k| Some(k.0.as_str()) == self.chat_of(to).as_deref()) { let why = self.shows.why.as_ref().map_or("", |w| w.1); return self.went_wrong(pen, s, why, [x, y, w], None, Act::Show(Do::Read)); }
        let sofa = if self.sofa_out(to) { self.sofa_strip(pen, to, s, [x, y, w]) } else { 0.0 }; let y = y + sofa; if !self.in_show(to) { if self.seen_at(to).is_none() { return sofa; } let h = self.joins_high(false) + 16.0; self.under_them(pen, s, [x, y, w, h]); self.come_watch(pen, to, s, [x + 8.0, y + 8.0, w - 16.0], false); return sofa + h; }
        let (k, _) = self.stoops(to); let c = self.tone(); let small = room + (self.keys - self.foot).max(0.0) < 430.0 && whole.is_none(); let Some(m) = self.shows.mine.clone() else { return sofa }; let Some(o) = m.on else { self.under_them(pen, s, [x, y, w, 48.0]); self.say_there(pen, s, "กำลังเข้าไป...", None, [x, y + 6.0, w]); return sofa + 48.0; };
        // how large the player may be. YouTube's is never under 200 points high, nor is anything of ours ever painted on it
        let most = w - 16.0 - RIM * 2.0; let (iw, ih) = match o.now.src { Src::Yt => { let h = if let Some(h) = whole { (h - 150.0).max(200.0) } else if small { 200.0 } else { (room * 0.46).clamp(200.0, 480.0) }; let iw = most.min(h * 16.0 / 9.0).floor(); (iw, (iw * 9.0 / 16.0).floor()) } Src::Sc => (most.min(640.0), 166.0), Src::Sp => (most.min(640.0), 152.0), Src::Ug => (most.min(640.0), if small { 92.0 } else { 124.0 }) };
        // (somebody writes: a video stands across the whole width with nothing round it, a song is one low row)
        if k >= 1.0 { return sofa + self.stooped(pen, s, &o, [x, y, w]); } let go = |a: f32, b: f32| a + (b - a) * k; let film = o.now.src == Src::Yt; let (rim, air) = (go(RIM, 0.0), go(8.0, if film { 0.0 } else { 4.0 })); let (iw, ih) = match o.now.src { Src::Yt => (go(iw, w), go(ih, (w * 9.0 / 16.0).round().max(200.0))), Src::Ug => (iw, ih), _ => (go(iw, w - 16.0), go(ih, LOW_FRAME - 8.0)) };
        let line = self.show_line(&o, m.is); let row = if small { 0.0 } else { 54.0 }; let tray = if row > 0.0 && self.shows.tray { self.rehearse(pen, |a, pen| a.toss_strip(pen, s, [x, y, w])) } else { 0.0 }; let fh = ih + rim + SILL + 14.0; /* (a song lies in the room of whoever put it on, wherever it is heard) */ let whose = self.house.find(&o.now.who).filter(|i| self.house.rooms[*i].bond != Bond::Blocked); let own = whose.filter(|_| o.now.src == Src::Ug).and_then(|i| self.style_of(i)); let d = own.as_ref().or(s); let ink = d.map_or(c.ink, |d| self.cloth(d).tone.ink); let h = air + fh + row + tray + if line.is_some() { 36.0 } else { 0.0 } + if small { 6.0 } else { 0.0 }; self.under_them(pen, s, [x, y, w, whole.unwrap_or(h)]); let y = whole.map_or(y, |a| (y + (a - h).max(0.0) * 0.44).round());
        let r = [(x + (w - iw) / 2.0 - rim).round(), y + air, iw + rim * 2.0, fh]; let q = match d { Some(d) => self.mount(pen, d, r, [rim, rim, SILL + 14.0], 0.62), None => { pen.flat(r, c.lift, 12.0, 0, 0.0, None); [r[0] + rim, r[1] + rim, iw, ih] } }; let round = if d.is_some() { 0.0 } else { 8.0 };
        if o.now.src == Src::Ug { self.within(d, |a| a.song_on(pen, d, &o, q, round)); }
        else { pen.flat(q, [0.05, 0.05, 0.06, 1.0], round, 0, 0.0, None); self.cover_of(pen, &o.now.art, o.now.src, q, round, 0.6); self.shows.pane = Some((q, round)); }
        // on the frame under it: how far it is, what it is, and how long it still takes
        let (p, wait) = self.spot(&o); let may = self.may_choose(to); let ly = q[1] + q[3] + 10.0; let bar = [q[0] + 8.0, ly, q[2] - 16.0, 4.0]; self.shows.line = bar; let held = self.press.filter(|p| p.act == Act::Show(Do::Seek)).map(|p| ((p.at[0] - bar[0]) / bar[2]).clamp(0.0, 1.0)); let far = held.unwrap_or(if o.now.long > 0.0 { (p / o.now.long) as f32 } else { 0.0 }); let sill = [q[0], q[1] + q[3] + 14.0, q[2], SILL];
        if let Some(d) = d { self.tab(pen, d, [q[0], q[1] + q[3] + 4.0, q[2], SILL + 7.0]); } pen.flat(bar, [ink[0], ink[1], ink[2], 0.28], 2.0, 0, 0.0, None); if far > 0.0 { pen.flat([bar[0], bar[1], (bar[2] * far).max(4.0), bar[3]], solid(ink), 2.0, 0, 0.0, None); if may { pen.dot([bar[0] + bar[2] * far, ly + 2.0], 6.0, ink, 1.0); } } if may && o.now.long > 0.0 { self.hot(pen, [bar[0] - 6.0, ly - 9.0, bar[2] + 12.0, 24.0], Act::Show(Do::Seek)); }
        let look = Look { size: 12.5, bold: true, ..Look::default() }; let time = if wait > 0 && o.gathers { self.tr(if o.who.len() < 2 { "กำลังโหลด..." } else { "รอทุกคนโหลด" }).into() } else if o.now.long > 0.0 { format!("{} / {}", mmss(held.map_or(p, |h| f64::from(h) * o.now.long)), mmss(o.now.long)) } else { mmss(p) }; let tw = pen.kit.ty.measure(&time, None, look).0.ceil() + 12.0; let b = [sill[0] + sill[2] - tw - 2.0, sill[1] + 3.0, tw, SILL - 8.0]; pen.text(b[0] + 6.0, b[1] + b[3] / 2.0 - 8.4, &time, None, look, ink, 1.0);
        let name = if o.now.src == Src::Ug { match whose { Some(0) => self.tr("คุณเปิดให้ฟัง").to_string(), Some(i) => self.tr("{} เปิดให้ฟัง").replace("{}", &self.name(i)), None => self.tr("ฟังพร้อมกันทุกคน").into() } } else { o.now.title.clone() }; let t = self.fit(pen, &name, look, sill[2] - tw - 24.0); pen.text(sill[0] + 8.0, b[1] + b[3] / 2.0 - 8.4, &t, None, look, ink, 1.0);
        let mut at = y + air + fh; let (x, w) = { let k = (r[2] + 12.0).max(400.0).min(w); (x + (w - k) / 2.0, k) }; if row > 0.0 { let cy = at + row / 2.0; let end = self.show_keys(pen, [x + w - 14.0, cy], &o, may, &c); let mut who = self.at_it(to); /* (on a phone whoever talks as well is seen in the row under this one) */ if !self.wide() && self.in_call(to) { let talk = self.there(to); who.retain(|i| !talk.contains(i)); } let clip = suit::held(pen, [x, at, end - x - 4.0, row]); for (k, i) in who.iter().enumerate() { let q = [x + 12.0 + k as f32 * 42.0, cy - 19.0, 38.0, 38.0]; if q[0] > end { break; } self.sticker(pen, *i, k, [q[0] + 19.0, cy], 38.0); if *i != 0 { self.someone(pen, *i, q); } } pen.clip = clip; at += row; }
        if tray > 0.0 { at += self.toss_strip(pen, s, [x, at, w]); }
        if let Some((t, go)) = line { self.say_there(pen, s, t, go.filter(|_| may), [x, at, w]); } let low = match o.now.src { Src::Yt => ih, Src::Ug => LOW, _ => LOW_FRAME }; sofa + h + (low - h) * k
    }
    /// A song of ours has no player of anybody else's to show, so it is made of what the place is made of: on their cloth, its cover hung the way that year hangs a picture, its name in that year's letters. While it plays, what moves on a frame of theirs moves here too. Where nobody has a style the cover is all there is.
    fn song_on(&mut self, pen: &mut Pen, s: Option<&Suit>, o: &Screen, q: [f32; 4], round: f32) {
        let [x, y, w, h] = q; let Some(s) = s else {
            self.cover_of(pen, &o.now.art, o.now.src, q, round, 0.34); let z = h - 20.0; self.cover_of(pen, &o.now.art, o.now.src, [x + 10.0, y + 10.0, z, z], 4.0, 1.0); let tx = x + z + 24.0; let tw = x + w - tx - 12.0; let ty = y + h / 2.0 - 30.0; self.label(pen, [tx, ty, tw], &o.now.title, 18.0, true, [1.0; 3]); self.label(pen, [tx, ty + 27.0, tw], &o.now.by, 14.0, false, [0.86; 3]); self.label(pen, [tx, ty + 47.0, tw], o.now.src.name(), 12.0, false, [0.7; 3]); return;
        };
        let clip = suit::held(pen, q); self.weave(pen, s, q, q, 1.0, 0.0); let z = h - 12.0; let p = [x + 6.0 + z * 0.5, y + 14.0, w - 12.0 - z * 0.5, h - 28.0]; self.panel(pen, s, p); let inner = self.frame_of(pen, s, [x + 6.0, y + 6.0, z, z]); self.cover_of(pen, &o.now.art, o.now.src, inner, 0.0, 1.0);
        let c = self.tone(); let tx = x + z + 20.0; let tw = p[0] + p[2] - tx - 12.0; let small = h < 110.0; let size = if small { 18.0 } else if w > 520.0 { 28.0 } else { 23.0 }; let ty = p[1] + (p[3] - size * 1.3 - if small { 20.0 } else { 40.0 }) / 2.0; let under = ty + size * 1.3 + 2.0; let [_, at, _] = self.titled(pen, s, &o.now.title, [tx, ty, tw], size, under); self.label(pen, [tx, at, tw], &o.now.by, 14.0, false, c.ink); if !small { self.label(pen, [tx, at + 20.0, tw], o.now.src.name(), 12.0, false, c.soft); }
        if o.how == How::Plays && self.spot(o).1 == 0 { self.glints(pen, s, q, 7); } pen.clip = clip;
    }
    /// The same while somebody writes on a phone: the player and nothing else, or a song in one row. Gives back how high it is.
    fn stooped(&mut self, pen: &mut Pen, s: Option<&Suit>, o: &Screen, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); if o.now.src == Src::Yt { let q = [x, y, w, (w * 9.0 / 16.0).round().max(200.0)]; pen.flat(q, [0.0, 0.0, 0.0, 1.0], 0.0, 0, 0.0, None); self.hot(pen, q, Act::Panel); self.cover_of(pen, &o.now.art, o.now.src, q, 0.0, 0.6); self.shows.pane = Some((q, 0.0)); return q[3]; }
        if o.now.src != Src::Ug { self.under_them(pen, s, [x, y, w, LOW_FRAME]); let q = [x + 8.0, y + 4.0, w - 16.0, LOW_FRAME - 8.0]; pen.flat(q, [0.05, 0.05, 0.06, 1.0], 8.0, 0, 0.0, None); self.shows.pane = Some((q, 8.0)); return LOW_FRAME; }
        self.under_them(pen, s, [x, y, w, LOW]); let r = [x + 8.0, y + 4.0, w - 16.0, LOW - 8.0]; self.slab(pen, s, r); let cy = y + LOW / 2.0; self.cover_of(pen, &o.now.art, o.now.src, [r[0] + 6.0, cy - 17.0, 34.0, 34.0], 4.0, 1.0); let mut end = r[0] + r[2] - 8.0; let may = self.show_to().is_some_and(|t| self.may_choose(t));
        if may { let sign = main_sign(o); self.knob(pen, [end - 14.0, cy], sign, 20.0, c.ink, Act::Show(Do::Play)); end -= 38.0; } let l = r[0] + 50.0; self.label(pen, [l, cy - 9.6, end - l], &o.now.title, 13.5, true, c.ink); LOW
    }
    /// From the right end of a line: away from it, what else, the next one, and on or off. Gives back where they begin.
    fn show_keys(&mut self, pen: &mut Pen, [end, cy]: [f32; 2], o: &Screen, may: bool, c: &Tone) -> f32 {
        let p = [c.paper[0], c.paper[1], c.paper[2]]; let dim = |k: usize| p[k] * 0.78 + c.ink[k] * 0.22; let soft = [dim(0), dim(1), dim(2), 1.0]; let r = 20.0; let mut x = end; let to = self.show_to(); let put = |a: &mut App, pen: &mut Pen, x: &mut f32, path: &'static str, on: bool, act: Act| { a.round_key(pen, [*x - r, cy], r, path, if on { solid(c.ink) } else { soft }, if on { p } else { c.ink }, act); *x -= r * 2.0 + 8.0; };
        put(self, pen, &mut x, icons::CLOSE, false, Act::Show(Do::Go)); if o.now.src == Src::Yt && self.wide() && !self.low_window() { put(self, pen, &mut x, icons::WIDEN, self.shows.large, Act::Show(Do::Large)); } put(self, pen, &mut x, if self.shows.mute { icons::MUTE } else { icons::SOUND }, self.shows.mute, Act::Show(Do::Hush)); if self.wide() && !self.low_window() { x = self.softer_line(pen, [x - 4.0, cy], c); } if may { if let Some(to) = to { put(self, pen, &mut x, icons::ADD, self.choosing_for(to), if self.choosing_for(to) { Act::Show(Do::Shut) } else { Act::Show(Do::Pick(to, o.now.src.kind())) }); } if !o.next.is_empty() { put(self, pen, &mut x, icons::SKIP, false, Act::Show(Do::Skip)); } put(self, pen, &mut x, main_sign(o), true, Act::Show(Do::Play)); } put(self, pen, &mut x, icons::HEART, self.shows.tray, Act::Show(Do::Tray)); x
    }
    /// How loud what is on together is on this machine, of 100. (While its line is held, as loud as it would be.)
    pub(super) fn how_loud(&self, own: bool) -> u8 { let l = self.shows.soft; let held = self.press.filter(|p| p.act == Act::Show(Do::Soft) && l[2] > 0.0).map(|p| (((p.at[0] - l[0]) / l[2]).clamp(0.0, 1.0) * 100.0).round() as u8); if let Some(v) = held { return v; } if own && self.shows.mute { 0 } else { 100 - self.house.softer.min(100) } }
    pub(super) fn softened(&mut self) { let v = self.how_loud(false); self.house.softer = 100 - v; self.shows.mute = false; self.webs_heard(); self.together.new = true; self.asks.push(Ask::Save); }
    /// The line to make it softer, left of the keys. (A phone has keys of its own for that.)
    pub(super) fn softer_line(&mut self, pen: &mut Pen, [end, cy]: [f32; 2], c: &Tone) -> f32 {
        let r = [end - 78.0, cy - 2.0, 72.0, 4.0]; self.shows.soft = r; let k = f32::from(self.how_loud(false)) / 100.0; if self.press.is_some_and(|p| p.act == Act::Show(Do::Soft)) { self.together.new = true; }
        let b = [r[0] - 12.0, cy - 15.0, r[2] + 24.0, 30.0]; pen.flat(b, [c.paper[0], c.paper[1], c.paper[2], 0.86], 15.0, 0, 0.0, None); pen.flat(r, [c.ink[0], c.ink[1], c.ink[2], 0.28], 2.0, 0, 0.0, None); if k > 0.0 { pen.flat([r[0], r[1], r[2] * k, 4.0], solid(c.ink), 2.0, 0, 0.0, None); } pen.dot([r[0] + r[2] * k, cy], 6.5, c.ink, 1.0); self.hot(pen, b, Act::Show(Do::Soft)); b[0] - 8.0
    }

    // ---- all of the window
    /// A phone on its side: so low that a film and a talk do not both go in.
    pub(super) fn low_window(&self) -> bool { self.touch.on && self.full < 520.0 && self.w > self.full }
    /// A film, the browser or the screen somebody shows has the whole window now: of which talk. A phone that is laid on its side while a film is on shows the film.
    pub(super) fn takes_all(&self) -> Option<To> {
        if self.over.is_some() || self.menu.is_some() || !self.wide() && !self.low_window() /* (an iPhone on its side leaves 750 points between its two edges: that is not wide) */ || self.shows.pick.at.is_some() || self.together.ring.is_some() { return None; } let at = |to: &To| self.place.talks() && self.chat == Some(*to) || self.pop == Some(*to); if self.web_fills() { return self.web_talk().filter(at); }
        let film = self.shows.mine.as_ref().and_then(|m| m.on.as_ref()).is_some_and(|o| o.now.src == Src::Yt); let low = self.low_window() && self.keys <= self.foot && !self.typing; self.show_to().filter(at).filter(|_| film && (self.shows.large || low)).or_else(|| self.screen_on_its_side().map(|s| s.0).filter(at))
    }
    /// Whoever has a film large has the whole screen for it, where a window is less than that.
    pub(super) fn whole_window(&mut self) { let on = !self.touch.on && self.takes_all().is_some(); if on != self.shows.whole { self.shows.whole = on; self.asks.push(Ask::Whole { on }); } }
    pub(super) fn unfill(&mut self) { self.shows.large = false; if self.web_fills() { self.web_deed(browse::Do::Small); } self.web.rev += 1; self.asks.push(Ask::Tick); }
    /// Nothing but that: on the cloth of whoever the talk belongs to, as large as it goes.
    pub(super) fn filling(&mut self, pen: &mut Pen, to: To) {
        let s = self.talk_suit(to); let s = s.as_ref(); let (w, h) = (self.w, self.full); self.within(s, |a| {
            let c = a.tone(); a.touch.brow = c.ink; let o = a.shows.mine.as_ref().and_then(|m| m.on.clone()).filter(|_| a.in_show(to)); if !a.web_fills() && !o.as_ref().is_some_and(|o| o.now.src == Src::Yt) && let Some((_, i, k)) = a.screen_on_its_side().filter(|x| x.0 == to) { return a.screen_filling(pen, to, (i, k), s); } let Some(o) = o.filter(|_| h < 520.0) else { let top = if a.touch.on { a.safe[0] } else { 0.0 }; if top > 0.0 { a.under_them(pen, s, [0.0, 0.0, w, top]); } a.under_head(pen, to, s, [0.0, top, w], h, Some(h - top)); return; };
            // (on its side a phone has room for the film and one line of keys)
            let row = 54.0; let ih = h - row - a.safe[1] * 0.5; let iw = (ih * 16.0 / 9.0).min(w); let q = [((w - iw) / 2.0).round(), 0.0, iw, ih]; a.under_them(pen, s, [0.0, 0.0, w, h]); pen.flat(q, [0.0, 0.0, 0.0, 1.0], 0.0, 0, 0.0, None); a.cover_of(pen, &o.now.art, o.now.src, q, 0.0, 0.6); a.shows.pane = Some((q, 0.0)); let cy = ih + row / 2.0; let may = a.may_choose(to); let end = a.show_keys(pen, [w - 50.0, cy], &o, may, &c);
            for (k, i) in a.at_it(to).into_iter().enumerate() { let x = 69.0 + k as f32 * 42.0; if x + 24.0 > end { break; } a.sticker(pen, i, k, [x, cy], 38.0); if i != 0 { a.someone(pen, i, [x - 19.0, cy - 19.0, 38.0, 38.0]); } }
        });
    }
    /// What there is to know when it does not simply play, and what can be done about it.
    fn show_line(&self, o: &Screen, is: &str) -> Option<(&'static str, Option<(&'static str, Act)>)> {
        let next = if o.next.is_empty() { self.show_to().map(|t| ("เลือกอันใหม่", Act::Show(Do::Pick(t, o.now.src.kind())))) } else { Some(("ข้าม", Act::Show(Do::Skip))) };
        Some(match is { _ if self.taken_back(o) => ("เปลี่ยนเป็นอันนี้แล้ว", Some(("เอาอันเดิมกลับ", Act::Show(Do::Undo)))), _ if o.how == How::Lobby => (if self.show_to().is_some_and(|t| matches!(t, To::One(_))) { "พอเขาเข้ามา ก็เริ่มพร้อมกัน" } else { "พอเข้ามาครบ ก็เริ่มพร้อมกัน" }, Some(("เริ่มเลย", Act::Show(Do::Play)))), _ if o.how == How::Over => ("จบแล้ว", next), "broken" => ("อันนี้เล่นในแอปไม่ได้", next), "blocked" => ("แตะที่ภาพหนึ่งครั้ง แล้วจะเริ่มเล่น", None), "short" => ("Spotify ให้ฟังในแอปอื่นได้ 30 วินาที", None), "dumb" => ("ตัวเล่นของ Spotify ไม่มีเสียงในเครื่องนี้", next), "" | "loads" if self.should_go(o) => ("กำลังโหลด...", None), _ => return None })
    }
    /// Others are at something: what, who, and the way to it. `front`: on the crew's own front.
    pub(super) fn come_watch(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, [x, y, w]: [f32; 3], front: bool) -> f32 {
        let h = self.joins_high(front); let Some(o) = self.seen_at(to).cloned() else { return 0.0 }; let r = [x, y, w, h]; if front { self.box_to_press(pen, s, r, 18.0); self.hot(pen, r, Act::Open(to)); } else { self.slab(pen, s, r); } let c = self.tone(); let cy = y + 33.0; let narrow = w < 320.0; let tw = if o.src == Src::Yt && !narrow { 78.0 } else { 46.0 }; self.cover_of(pen, &o.art, o.src, [x + 10.0, cy - 23.0, tw, 46.0], if s.is_some() { 0.0 } else { 6.0 }, 1.0);
        let mut end = x + w - 12.0; if let Some((t, act)) = self.door_to(to, self.come_word(to), Act::Show(Do::Come(to))).filter(|_| !self.in_show(to)) { if narrow { self.round_key(pen, [end - 19.0, cy], 19.0, icons::PLAY, solid(c.ink), [c.paper[0], c.paper[1], c.paper[2]], act); end -= 38.0; } else { let t = self.tr(t); let bw = self.long(pen, t, 13.5, true) + 28.0; self.button(pen, [end - bw, cy - 18.0, bw, 36.0], t, true, true, act); end -= bw; } }
        let l = x + 10.0 + tw + 12.0; let room = end - 10.0 - l; let two = if front { format!("{}, {}", self.title(to), self.who_at(to)) } else { self.who_at(to) }; let two = self.cannot().map_or(two, String::from); self.label(pen, [l, cy - 21.0, room], &o.title, 15.0, true, c.ink); self.label(pen, [l, cy + 1.0, room], &two, 13.0, false, c.soft); h
    }
    /// In place of what was said, while somebody chooses: what can be put on. What is on stays over it.
    pub(super) fn chooser(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, [x, y, w, h]: [f32; 4], end: f32) {
        let r = [x, y, w, end - y]; let c = self.tone(); match s { Some(s) => self.paper(pen, s, r), None => pen.flat(r, c.paper, 0.0, 0, 0.0, None) } self.hot(pen, r, Act::Panel); let wide = (w - 16.0).min(680.0); let l = (x + (w - wide) / 2.0).round(); let q = [l, y + 8.0, wide, h - 16.0]; self.slab(pen, s, q); let kind = self.shows.pick.kind;
        let mut at = l + 14.0; for (k, t) in [(Kind::Watch, "ดูด้วยกัน"), (Kind::Listen, "ฟังด้วยกัน")] { let t = self.tr(t); let tw = self.long(pen, t, 15.0, true); let b = [at - 4.0, y + 14.0, tw + 20.0, 36.0]; let on = k == kind; if on { pen.flat([b[0], b[1] + 2.0, b[2], 32.0], solid(c.ink), 16.0, 0, 0.0, None); } else { self.glow(pen, b, 16.0); } self.label(pen, [at + 6.0, b[1] + 7.5, tw + 2.0], t, 15.0, true, if on { [c.paper[0], c.paper[1], c.paper[2]] } else { c.soft }); if !on { self.hot(pen, b, Act::Show(Do::Pick(to, k))); } at += tw + 24.0; } self.knob(pen, [l + wide - 26.0, y + 32.0], icons::CLOSE, 20.0, c.ink, Act::Show(Do::Shut));
        let fy = y + 56.0; let f = [l + 12.0, fy, wide - 24.0, 40.0]; let p = [c.paper[0], c.paper[1], c.paper[2]]; let ink = c.ink; let mix = |k: usize| p[k] * 0.9 + ink[k] * 0.1; pen.flat(f, [mix(0), mix(1), mix(2), 1.0], if s.is_some() { 2.0 } else { 20.0 }, 0, 0.0, None); pen.icon([f[0] + 20.0, fy + 20.0], /* (what cannot be looked for by its name does not look as if it could) */ if kind == Kind::Watch && !self.shows.pick.tube { icons::LINK } else { icons::SEARCH }, 16.0, c.soft, 1.0); let hint = self.tr(match kind { Kind::Watch if self.shows.pick.tube => "หาใน YouTube หรือวางลิงก์", Kind::Watch => "วางลิงก์จาก YouTube", Kind::Listen => "ชื่อเพลง หรือวางลิงก์" }); self.slot(pen, Slot { id: "put", at: [f[0] + 38.0, fy + 8.0, f[2] - 52.0, 24.0], hit: f, hint, size: 14.5, lines: false, secret: false });
        let top = fy + 46.0; let v = [l + 1.0, top, wide - 2.0, y + h - 9.0 - top]; self.hot(pen, v, Act::Pane(Pane::Pick)); let clip = suit::held(pen, v); let rows = self.put_rows(); let high = |r: &Row| match r { Row::Head(_) => 34.0, Row::Thing(..) => ROW, Row::Said(_) => 64.0 }; let slid = self.roll(Pane::Pick, rows.iter().map(high).sum::<f32>() + 12.0 - v[3]); let mut ry = top - slid; let busy = self.in_show(to) && self.shows.mine.as_ref().is_some_and(|m| m.on.is_some()); self.shows.pick.rows = rows.clone();
        for (k, row) in rows.into_iter().enumerate() {
            let rh = high(&row); if ry + rh < top || ry > top + v[3] { ry += rh; continue; }
            match row {
                Row::Head(t) => { self.label(pen, [l + 16.0, ry + 11.0, wide - 32.0], self.tr(t), 13.0, true, c.soft); }
                Row::Said(t) => { let look = Look { size: 14.0, max: wide - 60.0, side: Side::Centre, ..Look::default() }; pen.text(l + wide / 2.0, ry + 16.0, self.tr(t), None, look, c.soft, 1.0); }
                Row::Thing(t, waits) => { let b = [l + 6.0, ry, wide - 12.0, rh]; self.glow(pen, b, 8.0); let act = if waits { Act::Panel } else if busy { Act::Show(Do::After(k)) } else { Act::Show(Do::Now(k)) }; self.hot(pen, b, act); let tw = if t.src == Src::Yt { 92.0 } else { 52.0 }; self.cover_of(pen, &t.art, t.src, [l + 14.0, ry + 7.0, tw, 52.0], if s.is_some() { 0.0 } else { 6.0 }, 1.0);
                    let mut end = l + wide - 14.0; if waits { self.knob(pen, [end - 14.0, ry + rh / 2.0], icons::CLOSE, 17.0, c.soft, Act::Show(Do::Off(k))); end -= 36.0; } else if busy { self.knob(pen, [end - 14.0, ry + rh / 2.0], icons::PLAY, 19.0, c.ink, Act::Show(Do::Now(k))); end -= 38.0; self.knob(pen, [end - 14.0, ry + rh / 2.0], icons::ADD, 19.0, c.ink, act); end -= 38.0; }
                    let tx = l + 14.0 + tw + 12.0; let by = [t.by.as_str(), if t.src == Src::Sp { self.tr("Spotify ให้ฟัง 30 วินาที") } else { t.src.name() }].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(", "); self.label(pen, [tx, ry + 12.0, end - tx], &t.title, 14.5, true, c.ink); self.label(pen, [tx, ry + 34.0, end - tx], &by, 12.5, false, c.soft); }
            } ry += rh;
        } pen.clip = clip;
    }
    /// While you are at something and look elsewhere: what it is, and the way out of it. A video stands still until you are back; a song goes on.
    pub(super) fn show_piece(&mut self, pen: &mut Pen, [x, y, w, h]: [f32; 4]) {
        let Some(to) = self.show_to() else { return }; let c = self.tone(); let cy = y + h / 2.0; let on = Tone { ink: [c.paper[0], c.paper[1], c.paper[2]], paper: solid(c.ink), ..c }; pen.flat([x, y, w, h], solid(c.ink), h / 2.0, 0, 0.0, None); self.hot(pen, [x, y, w, h], Act::Show(Do::There)); let Some(o) = self.seen_at(to).cloned() else { return };
        let r = h / 2.0 - 4.0; let p = on.paper; let dim = |k: usize| p[k] * 0.78 + on.ink[k] * 0.22; self.round_key(pen, [x + w - 4.0 - r, cy], r, icons::CLOSE, [dim(0), dim(1), dim(2), 1.0], on.ink, Act::Show(Do::Go)); let z = h - 10.0; let zw = if o.src == Src::Yt { z * 16.0 / 9.0 } else { z }; self.cover_of(pen, &o.art, o.src, [x + 12.0, cy - z / 2.0, zw, z], 4.0, 1.0); let l = x + 12.0 + zw + 8.0; let t = if o.src == Src::Ug { o.title } else { format!("{}: {}", self.tr("กลับไปดูต่อ"), o.title) }; self.label(pen, [l, cy - 9.6, x + w - r * 2.0 - 12.0 - l], &t, 13.5, true, on.ink);
    }
}
#[cfg(test)] impl App { /// For the tests: all there is to know about what is on where you are.
    pub(super) fn shows_as_they_are(&self) -> impl std::fmt::Debug + '_ { (&self.shows.mine, &self.shows.seen) } }
