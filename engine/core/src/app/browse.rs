//! A browser everybody in a chat looks at together, and whoever presses first is the one who uses it (docs/portal.md, "Round 36"). It runs on Warren's own server and on nobody's computer, so a phone is in it as well as a
//! Mac. Its picture and its sound come to the page that carries calls (engine/live/src/tab.ts); here is where one is open and who is in it, the way in, what stands round the picture, and what a hand on it means.
use super::{bar::{solid, Slot}, icons, net::{all, n, plain, s, Want}, suit::{self, Suit}, together::{Pict, RIM}, *};
use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Do { /// a new one, for everybody here; into the one there is; out of it; and it is over for everybody (whoever opened it)
    Open(To), Come(To), Go, End, /// the picture itself: what is done to it is done to the page
    Face, Back, Fwd, Fresh, /// a phone's keyboard, for the page; and whether it is heard here
    Keys, Loud, /// "may I?" to whoever has it in hand; and it goes on to whoever waits (or: not me after all)
    Ask, Pass, /// on a phone: all of the window for it; and back to the talk, with it small over it
    Large, Small, /// what the page asked: yes, or no
    Yes, No, /// back to where it is; what went wrong was read
    There, Read }

/// One is open in a chat: enough to come.
#[derive(Clone, Debug, Default, PartialEq)]
struct Seen { sid: String, n: usize, who: Vec<String> }
/// Whether one could be opened here now, and why not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum May { Now, Full, Shut, Far }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum How { #[default] Coming, On, /// the line broke, and is being mended
    Again }
/// How the browser is, as it says itself.
#[derive(Clone, Debug, PartialEq)]
struct Page { url: String, title: String, loads: bool, back: bool, fwd: bool, home: bool, vp: [f32; 2], /// who is in it, and by which number its pointers go; who has it in hand
    who: Vec<(String, u32)>, hand: String, /// who waits for it, the first of them first
    waits: Vec<String>, /// the page asks something, and waits
    asks: Option<(i64, String, bool)>, /// one could write where its caret is; when it ends by itself
    edit: bool, until: i64 }
impl Default for Page { fn default() -> Page { Page { url: String::new(), title: String::new(), loads: false, back: false, fwd: false, home: true, vp: [1280.0, 720.0], who: vec![], hand: String::new(), waits: vec![], asks: None, edit: false, until: 0 } } }
#[derive(Clone, Debug, Default, PartialEq)]
struct Mine { id: String, sid: String, turn: u32, /// you opened it
    own: bool, pass: Value, how: How, on: Option<Page>, /// what is typed goes to the page: because its caret stands somewhere, or because you said so
    keys: bool, said_so: bool, /// …and you put the keyboard away: it does not come back by itself while the caret stands where it stood
    shut: bool, /// the picture was what you pressed last
    held: bool }
#[derive(Default)]
pub(super) struct Webs { seen: HashMap<String, Seen>, /// whether one could be opened there
    may: HashMap<String, May>, mine: Option<Mine>, /// where it ended or never began, and why; whether pressing once more may help
    why: Option<(String, &'static str, bool)>, turn: u32, mute: bool, /// when it was asked last whether there is room now, and that somebody pressed while there was none
    looked: f32, wants: bool, /// where the picture lies
    pub(super) face: [f32; 4], /// where the pointer is on it and has not been said to be; when it was said last, and that it was; how far it was scrolled since
    at: Option<[f32; 2]>, last: f32, inside: bool, roll: [f32; 3], from: [f32; 2], /// the last press: when, where, and the how manieth it was
    click: (f32, [f32; 2], u32), out: Vec<Value>, /// on a phone it has all of the window: how wide the whole picture is then (0: as large as fills it), which point of it (of 1) lies in the middle, and the place it is seen in
    large: bool, wide: f32, mid: [f32; 2], pub(super) place: [f32; 4], /// two fingers on it: what is between them, and how far apart they are; how fast it goes on by itself; where it was pressed last, to be seen over a keyboard; what had been said when it became large
    two: Option<([f32; 2], f32)>, fly: [f32; 2], tap: Option<[f32; 2]>, heard: String }
/// Somebody was let in, or not.
#[derive(Clone, Debug)]
pub(super) struct Letter { talk: String, turn: u32 }

/// What the page is told of the browser one is in (engine/live/src/wire.ts, `TabWant`).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Tab { turn: u32, url: String, token: String, #[serde(skip_serializing_if = "String::is_empty")] open: String, #[serde(skip_serializing_if = "String::is_empty")] ticket: String, vol: u8, /// the others' pointers: which is whose, and in which colour
    who: Vec<Hand> }
#[derive(Clone, Debug, PartialEq, Serialize)]
struct Hand { n: u32, name: String, ink: String }

/// Nothing one sees, but something that can be taken away: how one deletes what stood in the page before.
const NOTHING: char = '\u{200b}'; const SOME: &str = "\u{200b}\u{200b}\u{200b}\u{200b}\u{200b}\u{200b}";
/// How high the line with the address is, on the frame over the picture; and the one under it that says who has it in hand.
const ADDRESS: f32 = 40.0; const TURN: f32 = 48.0; const FOOT: f32 = 9.0;

/// It is over, or it never began: why, in words.
fn over(why: &str) -> &'static str {
    match why { "ended" => "คนที่เปิดปิดไปแล้ว", "time" => "ครบ 3 ชั่วโมงแล้ว เปิดใหม่ได้เลย", "idle" => "ไม่มีใครใช้มาสักพัก เลยปิดไป", "empty" => "ปิดไปแล้ว", "crashed" => "เบราว์เซอร์ล่มไป เปิดใหม่ได้เลย", "server" => "เครื่องที่เปิดเว็บให้เราแรงไม่พอ เลยต้องปิดก่อน อีกสักพักเปิดใหม่ได้", "full" | "cloud_full" => "ตอนนี้เต็มอยู่ อีกสักพักลองใหม่นะ", "cloud_shut" => "ตอนนี้ปิดอยู่ อีกสักพักลองใหม่นะ", "one" => "คุณเปิดค้างไว้ที่แชทอื่น ปิดตรงนั้นก่อน", "far" | "th_unavailable" => "ต่อไปที่เบราว์เซอร์ไม่ได้ ตอนนี้ใช้ได้เฉพาะในไทย", "unreached" => "ต่อไปที่เบราว์เซอร์ไม่ติด อีกสักพักลองใหม่นะ", "replaced" => "คุณเปิดดูจากอีกเครื่องแล้ว", "guest" => "สมัครก่อน แล้วเปิดได้เลย", "watch_only" => "ในห้องนี้คุณดูได้ แต่เปิดเองไม่ได้", "busy" => "มีคนเปิดไว้ก่อนแล้ว", "no_portal" => "ปิดไปแล้ว", "rate_limited" => "ถี่ไปหน่อย รอแป๊บแล้วลองใหม่", "missing_access" => "ห้องนี้เข้าไม่ได้แล้ว", _ => "เบราว์เซอร์ไม่ตอบ ลองอีกครั้ง" }
}
/// …and it may be better the next time.
fn passes(why: &str) -> bool { !matches!(why, "ended" | "empty" | "no_portal" | "one" | "far" | "th_unavailable" | "guest" | "watch_only" | "busy" | "missing_access") }
/// What was pressed did not happen: why.
fn refused(why: &str) -> Option<&'static str> { Some(match why { /* ("busy" is said by the line under the picture, which then waits: `web_turn`) */ "rule" | "ask" | "view" => "ในห้องนี้คุณดูได้อย่างเดียว", "site" => "เว็บนี้เปิดตรงนี้ไม่ได้", "heavy" => "หน้านั้นหนักเกินไป เลยปิดไป", "files" => "ในเบราว์เซอร์นี้เลือกไฟล์จากเครื่องคุณไม่ได้", _ => return None }) }
fn host(url: &str) -> &str { let r = url.split("://").nth(1).unwrap_or(url); r.split(['/', '?', '#']).next().unwrap_or("").trim_start_matches("www.") }
fn key(name: &str) -> Option<(&'static str, &'static str, u32)> { Some(match name { "left" => ("ArrowLeft", "ArrowLeft", 37), "up" => ("ArrowUp", "ArrowUp", 38), "right" => ("ArrowRight", "ArrowRight", 39), "down" => ("ArrowDown", "ArrowDown", 40), "delete" => ("Backspace", "Backspace", 8), "tab" | "backtab" => ("Tab", "Tab", 9), "escape" => ("Escape", "Escape", 27), "enter" => ("Enter", "Enter", 13), _ => return None }) }
/// How often one has to press to take these away: a face with a colour, or a family, is one.
fn strokes(gone: &[char]) -> usize { let mut k = 0; for (i, c) in gone.iter().enumerate() { let joined = i > 0 && gone[i - 1] == '\u{200d}'; if !joined && !matches!(*c, '\u{200d}' | '\u{fe0f}' | '\u{1f3fb}'..='\u{1f3ff}') { k += 1; } } k }

impl App {
    // ---- between here and the page
    /// The browser the page should be in; None: in none.
    pub(super) fn tab_wanted(&self) -> Option<Tab> {
        let m = self.webs.mine.as_ref().filter(|m| m.pass.is_object())?; let of = |k: &str| s(&m.pass, k).to_string(); let me = &self.house.rooms[0].id;
        let who = m.on.iter().flat_map(|p| &p.who).filter(|w| w.0 != *me).filter_map(|(id, n)| { let i = self.house.find(id)?; let a = self.accent(To::One(i)); let x = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8; Some(Hand { n: *n, name: self.name(i), ink: format!("#{:02x}{:02x}{:02x}", x(a[0]), x(a[1]), x(a[2])) }) }).collect();
        Some(Tab { turn: m.turn, url: of("url"), token: of("token"), open: of("open"), ticket: of("ticket"), vol: if self.webs.mute { 0 } else { self.how_loud(false) }, who })
    }
    /// What the page said of it.
    pub(super) fn web_said(&mut self, v: &Value) {
        let Some(m) = self.webs.mine.as_mut().filter(|m| i64::from(m.turn) == n(v, "turn")) else { return }; self.web.rev += 1;
        match s(v, "is") { "coming" => m.how = How::Coming, "on" => m.how = How::On, "again" => m.how = How::Again, "off" => return self.web_left(Some(match s(v, "why") { /* (whoever is abroad was told so by the server before it came to this: here the line did not reach, or that machine was gone for a moment) */ "far" => "unreached", w => w })), _ => {} }
        if v["state"].is_object() { self.web_is(&v["state"]); } if let Some(t) = refused(s(v, "no")) { self.tell(t); }
        if let Some(t) = v["clip"].as_str().filter(|t| !t.is_empty()) { self.asks.push(Ask::Copy { text: t.chars().take(4000).collect() }); self.tell("คัดลอกแล้ว"); }
    }
    fn web_is(&mut self, v: &Value) {
        let me = self.house.rooms[0].id.clone(); let p = &v["page"]; let f = |x: &Value, or: f32| x.as_f64().filter(|x| (1.0..20_000.0).contains(x)).map_or(or, |x| x as f32); let yes = |x: &Value| x.as_bool() == Some(true); let line = |x: &Value, k: &str| plain(s(x, k)).chars().take(300).collect::<String>().trim().to_string();
        let page = Page { url: s(p, "url").chars().take(2048).collect(), title: line(p, "title"), loads: yes(&p["loading"]), back: yes(&p["back"]), fwd: yes(&p["fwd"]), home: yes(&p["home"]), vp: [f(&v["vp"]["w"], 1280.0), f(&v["vp"]["h"], 720.0)], who: all(v, "people").iter().filter_map(|w| Some((w["id"].as_str()?.to_string(), n(w, "n") as u32))).collect(), hand: s(v, "driver").into(), waits: all(v, "asking").iter().filter_map(|w| w.as_str().map(String::from)).take(64).collect(), asks: v["dialog"].is_object().then(|| (n(&v["dialog"], "id"), line(&v["dialog"], "text"), s(&v["dialog"], "kind") != "alert")), edit: yes(&v["edit"]), until: n(v, "until") };
        let Some(m) = self.webs.mine.as_mut() else { return }; if !page.edit { m.shut = false; } let writes = page.edit && page.hand == me && m.held && !m.shut; let (had, said) = (m.keys, m.said_so); let turn = page.hand == me && m.on.as_ref().is_some_and(|o| o.hand != me && o.waits.contains(&me)); if m.on.as_ref().is_none_or(|o| o.who != page.who) { self.together.new = true; }
        let Some(m) = self.webs.mine.as_mut() else { return }; m.on = Some(page); if writes && !had { self.web_write(false); } else if had && !writes && !said { self.web_rest(); } /* (with all of a phone's window for it the line says so already, and this would lie on the keys) */ if turn && !self.web_whole() { self.tell("ถึงตาคุณแล้ว"); }
    }
    /// From now on what is typed goes to the page.
    fn web_write(&mut self, said_so: bool) { let Some(m) = self.webs.mine.as_mut() else { return }; (m.keys, m.said_so, m.held) = (true, said_so, true); self.texts.insert("web", SOME.into()); self.write_soon("web"); self.web.rev += 1; }
    fn web_rest(&mut self) { if let Some(m) = self.webs.mine.as_mut() { (m.keys, m.said_so) = (false, false); } self.texts.remove("web"); if self.live == "web" { self.live = ""; self.asks.push(Ask::Blur); } self.web.rev += 1; }

    // ---- between here and the server
    /// Whether one is open in a chat, and whether one could be: what the server says when a chat is opened (`web` beside what is on there).
    pub(super) fn web_may(&mut self, talk: &str, v: &Value) { if v.is_null() { return; } let may = match (s(v, "cloud"), s(v, "not")) { ("ok", _) => May::Now, ("full", _) => May::Full, (_, "shut") => May::Shut, (_, "far") => May::Far, _ => { self.webs.may.remove(talk); return self.web_seen(talk, &v["portal"]); } }; self.webs.may.insert(talk.into(), may); self.web_seen(talk, &v["portal"]); }
    /// …and what it says when that changes. (Somebody's own computer, shown by the old website, is none that one could come to from here.)
    pub(super) fn web_seen(&mut self, talk: &str, v: &Value) {
        self.web.rev += 1; for u in all(v, "people") { self.meet(u); } let crew = v["who"].is_array(); let open = v.is_object() && (crew || v["cloud"].as_bool() == Some(true)); let sid = s(v, "sid").to_string();
        if open { let who: Vec<String> = if crew { all(v, "who").iter().map(|u| { let i = self.meet(u); self.house.rooms[i].id.clone() }).collect() } else { all(v, "viewers").iter().filter_map(|w| w.as_str().map(String::from)).collect() }; let n = if crew { n(v, "n") as usize } else { who.len() }; self.webs.seen.insert(talk.into(), Seen { sid: sid.clone(), n, who }); } else { self.webs.seen.remove(talk); }
        if self.webs.mine.as_ref().is_some_and(|m| m.id == talk && !m.sid.is_empty() && m.sid != sid) { self.web_left(Some("empty")); }
    }
    pub(super) fn web_over(&mut self, talk: &str) { self.webs.seen.remove(talk); if self.webs.mine.as_ref().is_some_and(|m| m.id == talk) { self.web_left(None); } }
    pub(super) fn web_nobody(&mut self) { let turn = self.webs.turn; self.webs = Webs { turn, ..Webs::default() }; self.texts.remove("web"); self.texts.remove("site"); }
    /// The line is new: what happened meanwhile was not heard here.
    pub(super) fn web_again(&mut self) { let old: Vec<String> = self.webs.seen.keys().filter(|id| self.where_is(id).is_none_or(|t| self.crew_of(t).is_none())).cloned().collect(); for id in old { self.webs.seen.remove(&id); } self.webs.may.clear(); }
    fn web_go(&mut self, to: To, sid: Option<String>) {
        let Some(id) = self.chat_of(to).filter(|_| self.together.can) else { return self.ready_for(to) }; if self.in_web(to) || !self.net.on() { return; } if self.webs.mine.is_some() { self.web_left(None); } self.show_leave(); if self.pop != Some(to) && !(self.place.talks() && self.chat == Some(to)) { self.act(Act::Open(to)); }
        self.show_shut(); self.hush(); self.clip_hushed(); let small = self.touch.on && (!self.wide() || self.low_window()); let w = &mut self.webs; w.turn += 1; w.why = None; let turn = w.turn; /* (whoever opens one wants to use it; whoever comes in looks first, and talks) */ w.large = sid.is_none() && small; w.mine = Some(Mine { id: id.clone(), turn, own: sid.is_none(), ..Mine::default() }); if self.webs.large { self.web_grow(to); }
        let body = match sid { Some(sid) => json!({ "op": "join", "sid": sid }), None => json!({ "op": "open" }) }; let letter = self.numbered(Want::Browse(Letter { talk: id.clone(), turn })); self.asks.push(Ask::Call { id: letter, method: "POST".into(), path: format!("/api/channels/{id}/portal/cloud"), body: Some(body.to_string()) });
    }
    pub(super) fn web_answer(&mut self, l: Letter, status: u32, v: &Value) {
        self.web.rev += 1; let ok = (200..300).contains(&status) && v["pass"].is_object(); if ok { self.web_seen(&l.talk, &v["portal"]); } let me = self.house.rooms[0].id.clone(); let Some(m) = self.webs.mine.as_mut().filter(|m| m.turn == l.turn) else { return };
        if ok { m.sid = s(&v["portal"], "sid").into(); m.own = s(&v["portal"], "hostId") == me; m.pass = v["pass"].clone(); self.together.new = true; return; }
        let code = s(&v["error"], "code").to_string(); if code == "no_portal" { self.webs.seen.remove(&l.talk); } if let Some(may) = match code.as_str() { "cloud_full" => Some(May::Full), "cloud_shut" => Some(May::Shut), _ => None } { self.webs.may.insert(l.talk.clone(), may); } self.web_left(Some(&code)); if code == "busy" { self.look_in(); }
    }
    /// You are not in it any more.
    fn web_left(&mut self, why: Option<&str>) {
        if self.webs.mine.as_ref().is_some_and(|m| m.keys) { self.web_rest(); } let there = self.at_web(); let Some(m) = self.webs.mine.take() else { return }; let w = &mut self.webs; (w.at, w.inside, w.roll, w.large, w.fly, w.two, w.tap) = (None, false, [0.0; 3], false, [0.0; 2], None, None); w.out.clear(); self.together.new = true; self.together.panes.retain(|p| p.kind != "tab"); self.texts.remove("site"); if self.live == "site" { self.live = ""; self.asks.push(Ask::Blur); }
        let me = &self.house.rooms[0].id; if let Some(w) = self.webs.seen.get_mut(&m.id) && w.who.contains(me) { w.who.retain(|x| x != me); w.n = w.n.saturating_sub(1); } if let Some(code) = why { let why = over(code); if there { self.webs.why = Some((m.id, why, passes(code))); } else { self.tell(why); } }
    }

    // ---- who and where
    fn web_at(&self, to: To) -> Option<&Seen> { self.webs.seen.get(&self.chat_of(to)?) }
    fn web_to(&self) -> Option<To> { self.where_is(&self.webs.mine.as_ref()?.id) }
    pub(super) fn in_web(&self, to: To) -> bool { self.webs.mine.is_some() && self.web_to() == Some(to) }
    pub(super) fn in_any_web(&self) -> bool { self.webs.mine.is_some() }
    pub(super) fn at_web(&self) -> bool { let Some(to) = self.web_to() else { return false }; self.place.talks() && self.chat == Some(to) || self.pop == Some(to) }
    pub(super) fn web_away(&self) -> bool { self.webs.mine.is_some() && !self.at_web() }
    pub(super) fn web_open(&self, to: To) -> bool { self.web_at(to).is_some() }
    /// Why none could be opened here just now, in a word, for the button that would. (Pressed all the same it says it in a sentence.)
    pub(super) fn web_not(&self, to: To) -> Option<&'static str> { match self.webs.may.get(&self.chat_of(to)?)? { May::Now => None, May::Full => Some("เต็มอยู่"), May::Shut => Some("ปิดอยู่"), May::Far => Some("ใช้ได้ในไทย") } }
    /// Here is where one is opened (or could be: `web_not`).
    pub(super) fn can_browse(&self, to: To) -> bool { self.together.can && self.net.on() && self.web_at(to).is_none() && !self.in_web(to) && self.chat_of(to).is_some_and(|id| self.webs.may.contains_key(&id)) && self.may_choose(to) }
    /// What one types goes to the page, and not to those one talks with.
    pub(super) fn types_in_web(&self, to: To) -> bool { self.in_web(to) && self.webs.mine.as_ref().is_some_and(|m| m.keys) }
    /// In that talk one may not write, and so not press either: one looks on.
    fn web_silent(&self) -> bool { self.web_to().is_some_and(|to| self.crew_of(to).is_some() && self.crew_silent(to).is_some()) }
    fn web_people(&self, to: To) -> Vec<usize> { let who: Vec<String> = match self.webs.mine.as_ref().filter(|_| self.in_web(to)).and_then(|m| m.on.as_ref()) { Some(p) => p.who.iter().map(|w| w.0.clone()).collect(), None => self.web_at(to).map_or(vec![], |w| w.who.clone()) }; let mut v: Vec<usize> = who.iter().filter_map(|w| self.house.find(w)).filter(|i| self.house.rooms[*i].bond != Bond::Blocked).collect(); if v.contains(&0) { v.retain(|i| *i != 0); v.push(0); } v }
    fn who_browses(&self, to: To) -> String { let v = self.web_people(to); if v.is_empty() { return self.tr("กำลังเปิดอยู่").into(); } self.few(&v, self.web_at(to).map_or(v.len(), |w| w.n.max(v.len()))) }
    /// Of a whole crew: who is in one, in the talk where most are.
    pub(super) fn web_in(&self, k: usize) -> Option<(String, &'static str)> { let t = self.house.crews[k].talks.iter().filter_map(|t| Some((self.webs.seen.get(&t.id)?.n, &t.id))).max_by_key(|x| x.0)?; let to = self.where_is(t.1)?; Some((format!("{} {}", self.who_browses(to), self.tr("เปิดเว็บด้วยกันอยู่")), icons::WORLD)) }

    // ---- doing things
    pub(super) fn web_deed(&mut self, d: Do) {
        let nav = |a: &str| json!({ "t": "nav", "a": a }); let page = self.webs.mine.as_ref().and_then(|m| m.on.clone());
        match d {
            // (it is asked once more at the same time: a moment later there may be one)
            Do::Open(to) => match self.chat_of(to).and_then(|id| self.webs.may.get(&id).copied()) { Some(may) if may != May::Now => { self.tell(over(match may { May::Far => "far", May::Shut => "cloud_shut", _ => "full" })); (self.webs.looked, self.webs.wants) = (self.time, may != May::Far); self.look_at(to); } _ => self.web_go(to, None) },
            Do::Ask => self.web_hand(json!({ "t": "take" })), Do::Pass => self.web_hand(json!({ "t": "drop" })),
            Do::Come(to) => if let Some(sid) = self.web_at(to).map(|w| w.sid.clone()) { self.web_go(to, Some(sid)); },
            // (nobody is left in it: then it need not stand there for minutes until it notices)
            Do::Go => { if page.is_some_and(|p| p.who.len() < 2) && self.webs.mine.as_ref().is_some_and(|m| m.own) { self.web_hand(json!({ "t": "end" })); } self.web_left(None); }
            Do::End => { self.web_hand(json!({ "t": "end" })); self.web_left(None); }
            Do::Back => if page.is_some_and(|p| p.back) { self.web_hand(nav("back")); }, Do::Fwd => if page.is_some_and(|p| p.fwd) { self.web_hand(nav("fwd")); }, Do::Fresh => self.web_hand(nav(if page.is_some_and(|p| p.loads) { "stop" } else { "reload" })),
            Do::Keys => { let on = self.webs.mine.as_ref().is_some_and(|m| m.keys); if on { self.web_rest(); } else { self.web_write(true); } if let Some(m) = &mut self.webs.mine { m.shut = on; } }, Do::Loud => { self.webs.mute ^= true; self.together.new = true; }
            Do::Large => if let Some(to) = self.web_to() { self.web_grow(to); }, Do::Small => { self.webs.large = false; self.webs.fly = [0.0; 2]; if self.webs.mine.as_ref().is_some_and(|m| m.keys) { self.web_rest(); } }
            Do::Yes | Do::No => if let Some((id, ..)) = page.and_then(|p| p.asks) { if let Some(p) = self.webs.mine.as_mut().and_then(|m| m.on.as_mut()) { p.asks = None; } self.web_hand(json!({ "t": "dlg", "id": id, "ok": d == Do::Yes })); },
            Do::There => if let Some(to) = self.web_to() { self.over = None; self.act(Act::Open(to)); }, Do::Read => self.webs.why = None, Do::Face => {}
        } self.web.rev += 1; self.asks.push(Ask::Tick);
    }
    pub(super) fn web_name(&self, d: Do) -> Option<String> {
        let t = match d { Do::Open(_) => "เปิดเว็บด้วยกัน", Do::Come(to) => return Some(format!("{} {}", self.tr("เข้าไปดูเว็บกับ"), self.who_browses(to))), Do::Go => "ออกจากตรงนี้", Do::End => "ปิดให้ทุกคน", Do::Face => return Some(match self.webs.mine.as_ref().and_then(|m| m.on.as_ref()).filter(|p| !p.home) { Some(p) => format!("{} {}", self.tr("หน้าเว็บ"), if p.title.is_empty() { host(&p.url) } else { &p.title }), None => self.tr("เบราว์เซอร์ของทุกคนในนี้").into() }), Do::Back => "หน้าก่อนหน้า", Do::Fwd => "หน้าถัดไป", Do::Fresh => "โหลดใหม่", Do::Ask => "ขอใช้", Do::Pass => if self.webs.mine.as_ref().and_then(|m| m.on.as_ref()).is_some_and(|p| p.hand == self.house.rooms[0].id) { "ให้ใช้เลย" } else { "ไม่เอาแล้ว" }, Do::Keys => "คีย์บอร์ด", Do::Large => "ดูเต็มจอ", Do::Small => "กลับไปที่แชท", Do::Loud => if self.webs.mute { "เปิดเสียง" } else { "ปิดเสียง" }, Do::Yes => "ตกลง", Do::No => "ยกเลิก", Do::There => "กลับไปที่เบราว์เซอร์", Do::Read => "ปิด" }; Some(self.tr(t).into())
    }
    /// An address, or what to look for.
    pub(super) fn web_visit(&mut self) { let t = self.text("site").trim().to_string(); self.texts.remove("site"); if self.live == "site" { self.live = ""; } self.asks.push(Ask::Blur); if !t.is_empty() { if let Some(m) = &mut self.webs.mine { m.held = true; } if self.web_small() && let Some(to) = self.web_to() { self.web_grow(to); } self.web_hand(json!({ "t": "nav", "a": "go", "text": t })); } }

    // ---- a hand on it
    /// Told to the browser at once, after whatever happened before it.
    fn web_hand(&mut self, m: Value) {
        // (the media server passes on nothing of theirs, so nobody would answer: it is said here)
        if self.web_silent() { let w = &mut self.webs; (w.at, w.roll) = (None, [0.0; 3]); w.out.clear(); if m["a"] != "u" && m["t"] != "end" { self.tell("ในห้องนี้คุณดูได้อย่างเดียว"); } return; } self.web_flush(); self.webs.out.push(m); self.web_send(); }
    fn web_send(&mut self) { if self.web_silent() { self.webs.out.clear(); } if !self.webs.out.is_empty() { let text = Value::Array(std::mem::take(&mut self.webs.out)).to_string(); self.asks.push(Ask::Hand { text }); } }
    /// Where the pointer went and how far it was scrolled, since that was said last.
    fn web_flush(&mut self) {
        let w = &mut self.webs; if let Some(p) = w.at.take() { w.out.push(json!({ "t": "p", "x": p[0], "y": p[1] })); w.last = self.time; w.inside = p[0] >= 0.0; }
        if w.roll[0] != 0.0 || w.roll[1] != 0.0 { w.out.push(json!({ "t": "w", "x": w.from[0], "y": w.from[1], "dx": w.roll[0].round(), "dy": w.roll[1].round(), "mod": 0 })); w.roll = [0.0; 3]; w.last = self.time; }
    }
    /// Where on the page that is, of 1; None: beside it.
    fn web_spot(&self, p: [f32; 2], held: bool) -> Option<[f32; 2]> { let [x, y, w, h] = self.webs.face; if w <= 0.0 || h <= 0.0 { return None; } let q = [(p[0] - x) / w, (p[1] - y) / h]; if held { return Some(q.map(|v| v.clamp(0.0, 1.0))); } q.iter().all(|v| (0.0..=1.0).contains(v)).then_some(q) }
    fn web_press(&mut self, p: [f32; 2], down: bool, b: u32, times: u32) { let Some([x, y]) = self.web_spot(p, true) else { return }; self.web_hand(json!({ "t": "m", "a": if down { "d" } else { "u" }, "x": x, "y": y, "b": b, "n": times, "mod": 0 })); }
    pub(super) fn web_down(&mut self, p: [f32; 2]) {
        let c = self.webs.click; let times = if self.time - c.0 < 0.45 && (p[0] - c.1[0]).hypot(p[1] - c.1[1]) < 6.0 { (c.2 + 1).min(3) } else { 1 }; self.webs.click = (self.time, p, times); if let Some(m) = &mut self.webs.mine { (m.held, m.shut) = (true, false); } if self.live == "site" { self.live = ""; self.asks.push(Ask::Blur); } (self.webs.fly, self.webs.two) = ([0.0; 2], None); if !self.touch.on { self.web_press(p, true, 0, times); }
    }
    /// A mouse drags something of the page; a finger scrolls it.
    pub(super) fn web_drag(&mut self, p: [f32; 2], d: [f32; 2]) { if self.touch.on { if self.webs.two.take().is_none() && !self.web_small() { self.web_pull(p, d); } } else if let Some(q) = self.web_spot(p, true) { self.webs.at = Some(q); self.web_soon(); } }
    pub(super) fn web_up(&mut self, p: [f32; 2], moved: bool, since: f32) {
        let n = self.webs.click.2.max(1); let two = self.webs.two.take().is_some(); if !self.touch.on { self.web_press(p, false, 0, n); } else if moved || two || self.time - since >= 0.6 { return; }
        else if self.web_small() { self.web_deed(Do::Large); } else { self.webs.tap = self.web_spot(p, true); self.web_press(p, true, 0, 1); self.web_press(p, false, 0, 1); }
    }
    /// A finger that was moving it let go of it: it goes on for a while.
    pub(super) fn web_thrown(&mut self, v: [f32; 2]) { if self.touch.on && self.webs.two.is_none() && !self.web_small() { self.webs.fly = v.map(|v| v.clamp(-4000.0, 4000.0)); self.asks.push(Ask::Tick); } }
    /// The other button of a mouse, or a finger that stays.
    pub(super) fn web_other(&mut self, p: [f32; 2]) { if self.web_small() { return; } if let Some(m) = &mut self.webs.mine { m.held = true; } self.web_press(p, true, 2, 1); self.web_press(p, false, 2, 1); }
    pub(super) fn web_hover(&mut self, p: [f32; 2], on: bool) { if self.webs.mine.is_none() || self.touch.on { return; } match self.web_spot(p, false).filter(|_| on) { Some(q) => self.webs.at = Some(q), None if self.webs.inside => self.webs.at = Some([-1.0; 2]), None => return } self.web_soon(); }
    /// `d`: as far as the picture would go, in points of this window; the page is larger than its picture.
    pub(super) fn web_roll(&mut self, p: [f32; 2], d: [f32; 2]) { let Some(q) = self.web_spot(p, true) else { return }; let vp = self.webs.mine.as_ref().and_then(|m| m.on.as_ref()).map_or([1280.0, 720.0], |p| p.vp); let f = self.webs.face; let w = &mut self.webs; w.from = q; w.roll[0] -= d[0] * vp[0] / f[2].max(1.0); w.roll[1] -= d[1] * vp[1] / f[3].max(1.0); }
    /// On a phone the picture is too small to be pressed in the talk: there it is looked at, and one press makes it large.
    fn web_small(&self) -> bool { self.touch.on && !self.wide() && !self.webs.large }
    /// It has all of the window here.
    pub(super) fn web_large(&self, to: To) -> bool { self.webs.large && self.touch.on && !self.wide() && self.in_web(to) }
    pub(super) fn web_whole(&self) -> bool { self.at_web() && self.web_to().is_some_and(|to| self.web_large(to)) }
    /// On a wide window it can have all of it as well.
    pub(super) fn web_fills(&self) -> bool { self.webs.large && self.webs.mine.is_some() }
    pub(super) fn web_talk(&self) -> Option<To> { self.web_to() }
    pub(super) fn webs_heard(&mut self) { self.webs.mute = false; }
    fn web_grow(&mut self, to: To) { let last = self.house.talk(to).last().map(|m| m.id.clone()).unwrap_or_default(); let w = &mut self.webs; (w.large, w.wide, w.mid, w.tap, w.heard) = (true, 0.0, [0.0; 2], None, last); if self.live != "site" && self.live != "web" { self.live = ""; self.asks.push(Ask::Blur); } self.together.new = true; }
    /// A finger goes over it: first the picture moves, as far as there is more of it, and then the page is scrolled, by whoever has it in hand or may take it.
    fn web_pull(&mut self, p: [f32; 2], d: [f32; 2]) {
        let mut d = d; if self.web_whole() { let (f, a) = (self.webs.face, self.webs.place); let mut n = [f[0], f[1]]; for k in 0..2 { if f[2 + k] > a[2 + k] + 0.5 { n[k] = (f[k] + d[k]).clamp(a[k] + a[2 + k] - f[2 + k], a[k]); d[k] = if k == 1 { d[1] - (n[1] - f[1]) } else { 0.0 }; } } if n != [f[0], f[1]] { self.web_lay(n, f[2]); self.webs.tap = None; } }
        if d[0].abs() + d[1].abs() < 0.01 { return; } let me = &self.house.rooms[0].id; if self.webs.mine.as_ref().and_then(|m| m.on.as_ref()).is_some_and(|o| o.hand.is_empty() || o.hand == *me) { self.web_roll(p, d); }
    }
    /// The picture has its corner there, and is so wide.
    fn web_lay(&mut self, at: [f32; 2], wide: f32) { let w = &mut self.webs; let (f, a) = (w.face, w.place); let high = wide * f[3] / f[2].max(1.0); w.face = [at[0], at[1], wide, high]; w.mid = [(a[0] + a[2] / 2.0 - at[0]) / wide.max(1.0), (a[1] + a[3] / 2.0 - at[1]) / high.max(1.0)]; self.web.rev += 1; self.asks.push(Ask::Tick); }
    /// Two fingers on it: what lies between them stays there, and it becomes as large as they are apart.
    pub(super) fn web_two(&mut self, a: [f32; 2], b: [f32; 2]) -> bool {
        if !self.web_whole() || self.over.is_some() || !self.together.comes(":tab") { return false; } let (mid, far) = ([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], (b[0] - a[0]).hypot(b[1] - a[1]).max(1.0)); if self.webs.two.is_none() && self.press.as_ref().is_some_and(|p| p.mode != Drag::Browse) { return false; }
        if let Some(p) = &mut self.press { p.moved = true; p.at = mid; } self.webs.fly = [0.0; 2]; self.webs.tap = None; let Some((was, apart)) = self.webs.two.replace((mid, far)) else { return true };
        let f = self.webs.face; let [lo, hi] = self.web_sizes(); let wide = (f[2] * far / apart).clamp(lo, hi); let k = wide / f[2].max(1.0); self.web_lay([mid[0] - (was[0] - f[0]) * k, mid[1] - (was[1] - f[1]) * k], wide); self.webs.wide = wide; true
    }
    /// How narrow and how wide it may be: all of it seen, and twice as large as it is.
    fn web_sizes(&self) -> [f32; 2] { let (f, a) = (self.webs.face, self.webs.place); let vp = self.webs.mine.as_ref().and_then(|m| m.on.as_ref()).map_or(1280.0, |p| p.vp[0]); let lo = a[2].min(a[3] * f[2] / f[3].max(1.0)).max(40.0); [lo, (vp * 2.0).max(lo)] }
    fn web_soon(&mut self) { if self.time - self.webs.last >= 0.03 { self.web_flush(); self.web_send(); } }
    /// "No room" is a matter of a minute: how much there is goes up and down with whatever else that machine has to do. So while it stands there it is asked again by itself, and whoever had pressed in vain hears of it.
    fn web_looks(&mut self) {
        let to = [self.pop, self.chat].into_iter().flatten().find(|t| self.sofa_out(*t) || self.webs.why.as_ref().is_some_and(|w| Some(w.0.as_str()) == self.chat_of(*t).as_deref())); let Some(to) = to.filter(|_| self.webs.mine.is_none()) else { self.webs.wants = false; return };
        match self.chat_of(to).and_then(|id| self.webs.may.get(&id).copied()) { Some(May::Full | May::Shut) if self.front && self.time - self.webs.looked >= 10.0 => { self.webs.looked = self.time; self.look_at(to); } Some(May::Now) if std::mem::take(&mut self.webs.wants) => self.tell("มีที่ว่างแล้ว เปิดเว็บได้เลย"), _ => {} }
    }
    pub(super) fn web_on(&mut self, dt: f32) -> bool {
        self.web_looks(); if self.webs.mine.is_none() { return false; } let v = self.webs.fly; let flies = v[0].hypot(v[1]) > 24.0; if flies { let p = self.webs.click.1; self.web_pull(p, v.map(|v| v * dt)); self.webs.fly = v.map(|v| v * (-dt * 2.6).exp()); } else { self.webs.fly = [0.0; 2]; }
        let some = |w: &Webs| w.roll != [0.0; 3] || w.at.is_some(); if some(&self.webs) && self.time - self.webs.last >= 0.03 { self.web_flush(); self.web_send(); } flies || some(&self.webs)
    }
    /// A key that is no letter, while the page has them.
    pub(super) fn web_key(&mut self, k: &str) -> bool {
        if !self.at_web() || !self.webs.mine.as_ref().is_some_and(|m| m.held && m.on.is_some()) || self.typing && self.live != "web" || self.over.is_some() { return false; } let Some(at) = key(k).filter(|_| k != "enter") else { return false }; self.web_stroke(at, u32::from(k == "backtab") * 8);
        if k == "escape" { if self.webs.mine.as_ref().is_some_and(|m| m.keys) { self.web_rest(); } if let Some(m) = &mut self.webs.mine { m.held = false; } } true
    }
    fn web_stroke(&mut self, (key, code, kc): (&str, &str, u32), held: u32) { for a in ["d", "u"] { self.web_hand(json!({ "t": "k", "a": a, "key": key, "code": code, "kc": kc, "mod": held, "pri": false, "rep": false, "loc": 0 })); } }
    /// The field that belongs to the system has these words in it now: whatever is new in them, or gone, is new or gone in the page.
    pub(super) fn web_typed(&mut self, text: &str, done: bool) {
        let was: Vec<char> = self.text("web").chars().collect(); let now: Vec<char> = text.chars().collect(); let same = was.iter().zip(&now).take_while(|(a, b)| a == b).count(); let after = was[same..].iter().rev().zip(now[same..].iter().rev()).take_while(|(a, b)| a == b).count();
        let gone = strokes(&was[same..was.len() - after]); let new: String = now[same..now.len() - after].iter().filter(|c| **c != NOTHING).collect(); let step = |a: &mut App, k: &str, n: usize| if let Some(k) = key(k) { for _ in 0..n.min(400) { a.web_stroke(k, 0); } }; let moves = gone > 0 || !new.is_empty();
        if moves { step(self, "left", after); step(self, "delete", gone); for part in new.chars().collect::<Vec<_>>().chunks(2000) { self.web_hand(json!({ "t": "x", "text": part.iter().collect::<String>() })); } step(self, "right", after); }
        let mut keep = text.to_string(); if done { step(self, "enter", 1); keep = SOME.into(); } else if now.iter().take_while(|c| **c == NOTHING).count() < 3 { keep = SOME.to_string() + text.trim_start_matches(NOTHING); } self.texts.insert("web", keep);
    }

    // ---- how it looks
    /// What stands under the head of a talk: what is watched or heard there, or the browser. Gives back how high it is.
    pub(super) fn under_head(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, [x, y, w]: [f32; 3], room: f32, whole: Option<f32>) -> f32 {
        if self.in_web(to) { return self.on_web(pen, to, s, [x, y, w], room, whole); } if self.webs.why.as_ref().is_some_and(|k| Some(k.0.as_str()) == self.chat_of(to).as_deref()) { let (why, more) = self.webs.why.as_ref().map_or(("", false), |w| (w.1, w.2)); let again = if !more { None } else if self.web_open(to) { Some(Do::Come(to)) } else if self.can_browse(to) && self.web_not(to).is_none() { Some(Do::Open(to)) } else { None }; return self.went_wrong(pen, s, why, [x, y, w], again.map(Act::Browse), Act::Browse(Do::Read)); }
        let h = self.on_screen(pen, to, s, [x, y, w], room, whole); if whole.is_some() || self.web_at(to).is_none() { return h; } let mine = 82.0; self.under_them(pen, s, [x, y + h, w, mine]); self.come_browse(pen, to, s, [x + 8.0, y + h + 8.0, w - 16.0], false); h + mine
    }
    /// Others are in one: who, and the way to them. `front`: on the crew's own front.
    pub(super) fn come_browse(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, [x, y, w]: [f32; 3], front: bool) -> f32 {
        let h = self.joins_high(front); let r = [x, y, w, h]; if front { self.box_to_press(pen, s, r, 18.0); self.hot(pen, r, Act::Open(to)); } else { self.slab(pen, s, r); } let c = self.tone(); let cy = y + 33.0; let q = [x + 10.0, cy - 23.0, 46.0, 46.0]; pen.flat(q, solid(c.ink), if s.is_some() { 0.0 } else { 10.0 }, 0, 0.0, None); let paper = [c.paper[0], c.paper[1], c.paper[2]]; pen.icon([q[0] + 23.0, cy], icons::WORLD, 24.0, paper, 1.0); let far = self.chat_of(to).is_some_and(|id| self.webs.may.get(&id) == Some(&May::Far));
        let mut end = x + w - 12.0; if let Some((t, act)) = self.door_to(to, "เข้าไปดู", Act::Browse(Do::Come(to))).filter(|_| !self.in_web(to) && !far) { let t = self.tr(t); if w < 300.0 { self.round_key(pen, [end - 19.0, cy], 19.0, icons::WORLD, solid(c.ink), paper, act); end -= 38.0; } else { let bw = self.long(pen, t, 13.5, true) + 28.0; self.button(pen, [end - bw, cy - 18.0, bw, 36.0], t, true, true, act); end -= bw; } }
        let l = q[0] + 58.0; let room = end - 10.0 - l; let (one, two) = if front { (self.title(to), format!("{} {}", self.who_browses(to), self.tr("เปิดเว็บด้วยกันอยู่"))) } else { (self.tr("เปิดเว็บด้วยกันอยู่").to_string(), self.who_browses(to)) }; let two = if far { self.tr(over("far")).into() } else { self.cannot().map_or(two, String::from) }; self.label(pen, [l, cy - 21.0, room], &one, 15.0, true, c.ink); self.label(pen, [l, cy + 1.0, room], &two, 13.0, false, c.soft); h
    }
    fn on_web(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, [x, y, w]: [f32; 3], room: f32, whole: Option<f32>) -> f32 {
        let Some(m) = self.webs.mine.clone() else { return 0.0 }; let p = m.on.clone().unwrap_or_default(); let c = self.tone(); let k = self.stoops(to).0; let go = |a: f32, b: f32| a + (b - a) * k; let shape = (p.vp[0] / p.vp[1]).clamp(0.5, 2.6);
        // somebody writes to the others on a phone: the picture and nothing else
        if k >= 1.0 { let q = [x, y, w, (w / shape).round()]; pen.flat(q, [0.0, 0.0, 0.0, 1.0], 0.0, 0, 0.0, None); self.web_face(pen, s, q, q, 0.0, &m); return q[3]; }
        let line = self.web_line(&m, &p); let (row, under) = (54.0, if line.is_some() { 36.0 } else { 0.0 }); let round = 8.0 + ADDRESS + FOOT + TURN + row + under; let most = w - 16.0 - RIM * 2.0; let high = whole.map_or_else(|| (room * 0.56).clamp(170.0, 560.0), |h| (h - round - 8.0).max(170.0)); let iw = most.min(high * shape).floor(); let ih = (iw / shape).floor();
        let (iw, ih, rim, top, foot, air) = (go(iw, w), go(ih, w / shape), go(RIM, 0.0), go(ADDRESS, 0.0), go(FOOT, 0.0), go(8.0, 0.0)); let fh = top + ih + foot; let h = air + fh + go(TURN + row + under, 0.0); self.under_them(pen, s, [x, y, w, whole.unwrap_or(h)]); let y = whole.map_or(y, |a| (y + (a - h).max(0.0) * 0.4).round());
        let r = [(x + (w - iw) / 2.0 - rim).round(), y + air, iw + rim * 2.0, fh]; let q = match s { Some(s) => self.mount(pen, s, r, [top, rim, foot], 0.62), None => { pen.flat(r, c.lift, 12.0, 0, 0.0, None); [r[0] + rim, r[1] + top, iw, ih] } }; let corner = if s.is_some() { 0.0 } else { 6.0 }; self.web_ring(pen, &p, q, corner); self.web_face(pen, s, q, q, corner, &m); if k > 0.0 { return h; }
        self.web_bar(pen, s, &p, [q[0], r[1] + 5.0, q[2], ADDRESS - 10.0]);
        let at = r[1] + r[3]; let (x, w) = { let k = (r[2] + 12.0).max(400.0).min(w); (x + (w - k) / 2.0, k) }; self.web_turn(pen, to, s, &m, &p, [x + 8.0, at + 6.0, w - 16.0, TURN - 6.0]); let at = at + TURN; let cy = at + row / 2.0;
        if let Some((_, words, two)) = p.asks.as_ref().filter(|_| !self.web_silent()) { self.web_question(pen, s, words, *two, [x + 8.0, at + 5.0, w - 16.0, row - 10.0]); } else if m.keys { self.web_keyboard(pen, s, [x + 8.0, cy, w - 16.0]); } else { self.web_row(pen, to, &m, &p, [x, at, w, row]); }
        if let Some(t) = line { self.say_words(pen, s, &t, None, [x, at + row, w]); } h
    }
    /// Whose hands are on it and how one's own get there, in one sentence; the sticker that goes with it, and the button. This is what nobody could see (round 53): it was a small word on the frame, and on a phone a pencil.
    fn web_hands(&self, m: &Mine, p: &Page) -> (Option<usize>, String, Option<(&'static str, Do)>) {
        let me = &self.house.rooms[0].id; let find = |id: &str| -> Option<usize> { self.house.find(id).filter(|i| self.house.rooms[*i].bond != Bond::Blocked) }; let of = |t: &'static str, i: Option<usize>| self.tr(t).replace("{}", &i.map_or(self.tr("มีคน").to_string(), |i| self.name(i))); let small = self.web_small();
        if m.on.is_none() { return (None, self.tr("พอเปิดแล้ว ทุกคนในนี้ผลัดกันใช้ได้").into(), None); } let silent = self.web_silent();
        if p.hand == *me { let next = p.waits.iter().find(|w| *w != me); return match next { Some(w) => { let i = find(w); (i, of("{} ขอใช้ต่อ", i), Some(("ให้ใช้เลย", Do::Pass))) } None => (Some(0), self.tr(if small { "ตาคุณ แตะที่ภาพแล้วใช้ได้เลย" } else { "ตาคุณ กดในหน้าเว็บได้เลย" }).into(), None) }; }
        if p.hand.is_empty() { return (None, self.tr(if silent { "ในห้องนี้คุณดูได้อย่างเดียว" } else if small { "ว่างอยู่ แตะที่ภาพแล้วใช้ได้เลย" } else { "ว่างอยู่ กดในหน้าเว็บได้เลย" }).into(), None); }
        let i = find(&p.hand); if p.waits.contains(me) { return (i, of("บอก {} แล้ว เดี๋ยวถึงตาคุณ", i), Some(("ไม่เอาแล้ว", Do::Pass))); } (i, of(if p.edit { "{} กำลังพิมพ์อยู่" } else { "{} กำลังใช้อยู่" }, i), (!silent).then_some(("ขอใช้", Do::Ask)))
    }
    fn web_turn(&mut self, pen: &mut Pen, _: To, s: Option<&Suit>, m: &Mine, p: &Page, r: [f32; 4]) {
        let (who, word, go) = self.web_hands(m, p); let c = self.tone(); let [x, y, w, h] = r; let cy = y + h / 2.0; self.slab(pen, s, r); let mut l = x + 14.0; if let Some(i) = who { self.sticker(pen, i, i, [x + 25.0, cy], h - 10.0); if i != 0 { self.someone(pen, i, [x + 6.0, y, 38.0, h]); } l = x + 50.0; } else if m.on.is_some() { pen.icon([x + 24.0, cy], icons::POINT, 19.0, c.ink, 1.0); l = x + 44.0; }
        let mut end = x + w - 12.0; if let Some((t, d)) = go { let t = self.tr(t); let bw = self.long(pen, t, 13.5, true) + 28.0; self.button(pen, [x + w - 6.0 - bw, cy - 16.0, bw, 32.0], t, matches!((d, p.waits.contains(&self.house.rooms[0].id)), (Do::Ask, _) | (Do::Pass, false)), true, Act::Browse(d)); end = x + w - 16.0 - bw; } self.label(pen, [l, cy - 10.4, end - l], &word, 14.5, true, c.ink);
    }
    /// Round the picture, in the colour of whoever has it in hand.
    fn web_ring(&self, pen: &mut Pen, p: &Page, q: [f32; 4], round: f32) { let Some(i) = self.house.find(&p.hand).filter(|_| !p.hand.is_empty()) else { return }; let a = self.accent(To::One(i)); let e = 3.0; pen.flat([q[0] - e, q[1] - e, q[2] + e * 2.0, q[3] + e * 2.0], [a[0], a[1], a[2], 1.0], if round > 0.0 { round + e } else { 0.0 }, 0, 0.0, None); }
    /// Over it: back, on, once more, and where it is.
    fn web_bar(&mut self, pen: &mut Pen, s: Option<&Suit>, p: &Page, a: [f32; 4]) {
        /* (whoever may only look is shown where it is, and nothing that could only say no) */ let looks = self.web_silent(); let c = self.tone(); let (ink, paper) = (c.ink, [c.paper[0], c.paper[1], c.paper[2]]); if let Some(s) = s { self.tab(pen, s, a); } let cy = a[1] + a[3] / 2.0; let mut l = a[0] + 18.0; let faint = [0, 1, 2].map(|i| ink[i] * 0.35 + paper[i] * 0.65); for (sign, on, act) in [(icons::PREV, p.back && !looks, Do::Back), (icons::NEXT, p.fwd && !looks, Do::Fwd), (if p.loads { icons::CLOSE } else { icons::AGAIN }, !looks, Do::Fresh)] { if on { self.knob(pen, [l, cy], sign, 16.0, ink, Act::Browse(act)); } else { pen.icon([l, cy], sign, 16.0, faint, 1.0); } l += 34.0; }
        let f = [l - 12.0, a[1] + 3.0, a[0] + a[2] - l + 8.0, a[3] - 6.0]; pen.flat(f, [ink[0], ink[1], ink[2], 0.1], if s.is_some() { 2.0 } else { f[3] / 2.0 }, 0, 0.0, None); let at = if p.home { self.tr(if looks { "เบราว์เซอร์ของทุกคนในนี้" } else { "หาอะไร หรือพิมพ์ชื่อเว็บ" }).to_string() } else if p.title.is_empty() { host(&p.url).to_string() } else { format!("{} | {}", host(&p.url), p.title) }; if looks { let look = Look { size: 13.5, ..Look::default() }; let t = self.fit(pen, &at, look, f[2] - 20.0); pen.text(f[0] + 10.0, cy - 9.0, &t, None, look, ink, 0.7); return; } self.slot(pen, Slot { id: "site", at: [f[0] + 10.0, f[1] + 1.0, f[2] - 20.0, f[3] - 2.0], hit: [f[0], a[1] - 4.0, f[2], a[3] + 8.0], hint: &at, size: 13.5, lines: false, secret: false });
    }
    /// The picture: the page lays it here, and it is seen in `cut`. Until something of it comes, it is their wall, and says so.
    fn web_face(&mut self, pen: &mut Pen, s: Option<&Suit>, q: [f32; 4], cut: [f32; 4], round: f32, m: &Mine) {
        self.webs.face = q; if m.on.is_none() || !self.together.comes(":tab") { let c = self.tone(); match s { Some(s) => self.paper(pen, s, cut), None => pen.flat(cut, c.lift, round, 0, 0.0, None) } let look = Look { size: 14.0, bold: true, ..Look::default() }; let t = self.fit(pen, self.tr(if m.own { "กำลังเปิด ใช้เวลาไม่กี่วินาที" } else { "กำลังเข้าไป..." }), look, cut[2] - 90.0); let tw = pen.kit.ty.measure(&t, None, look).0.ceil(); let r = [(cut[0] + (cut[2] - tw - 56.0) / 2.0).round(), (cut[1] + cut[3] / 2.0 - 22.0).round(), tw + 56.0, 44.0]; if let Some(s) = s { self.panel(pen, s, r); } pen.icon([r[0] + 24.0, r[1] + 22.0], icons::WORLD, 21.0, c.ink, 1.0); pen.text(r[0] + 42.0, r[1] + 12.4, &t, None, look, c.ink, 1.0); self.hot(pen, cut, Act::Panel); if m.on.is_none() { return; } } else { let seen = [q[0].max(cut[0]), q[1].max(cut[1]), q[2].min(cut[2]), q[3].min(cut[3])]; if seen != cut { match s { Some(s) => self.paper(pen, s, cut), None => pen.flat(cut, self.tone().paper, 0.0, 0, 0.0, None) } } pen.flat(seen, [0.05, 0.05, 0.06, 1.0], round, 0, 0.0, None); }
        self.hot(pen, cut, Act::Browse(Do::Face)); self.together.panes.push(Pict::tab(q, cut, round));
    }
    /// On a phone, all of the window for it: large enough to be read, moved and spread with fingers, with the talk one press away. What is said meanwhile is a line over the keys.
    pub(super) fn web_all(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, [x, y, w, h]: [f32; 4]) {
        let Some(m) = self.webs.mine.clone() else { return }; let p = m.on.clone().unwrap_or_default(); let c = self.tone(); let shape = (p.vp[0] / p.vp[1]).clamp(0.5, 2.6); self.touch.brow = c.ink; self.under_them(pen, s, [x, y, w, self.full - y]); let (side, foot) = (10.0, y + h);
        // (on its side, with the keyboard up, there is room for the page and for what is typed)
        let bar = if foot - self.top < 230.0 && m.keys { 0.0 } else { ADDRESS + 4.0 }; if bar > 0.0 { self.web_bar(pen, s, &p, [x + side, self.top + 4.0, w - side * 2.0, ADDRESS - 6.0]); }
        let row = 58.0; let mut end = foot - row; if let Some((_, words, two)) = p.asks.as_ref().filter(|_| !self.web_silent()) { self.web_question(pen, s, words, *two, [x + 8.0, end + 6.0, w - 16.0, row - 12.0]); } else if m.keys { self.web_keyboard(pen, s, [x + 8.0, end + row / 2.0, w - 16.0]); } else { self.web_row(pen, to, &m, &p, [x, end, w, row]); }
        // (while one writes there is room for it only when it is news: somebody waits for it, or it went to somebody else)
        if bar > 0.0 && (!m.keys || p.hand != self.house.rooms[0].id || p.waits.len() > 0) { end -= TURN; self.web_turn(pen, to, s, &m, &p, [x + 8.0, end + 6.0, w - 16.0, TURN - 6.0]); }
        if let Some(t) = self.web_line(&m, &p) { end -= 34.0; self.say_words(pen, s, &t, None, [x - 4.0, end + 2.0, w]); } else if let Some(k) = self.said_since(to).filter(|_| !m.keys) { end -= 40.0; self.web_word(pen, to, s, k, [x + 10.0, end + 4.0, w - 20.0, 34.0]); }
        // where it is seen, and how large it is: until fingers say otherwise, as large as fills it
        let a = [x, self.top + bar, w, (end - self.top - bar).max(40.0)]; self.webs.place = a; self.webs.face = [a[0], a[1], shape, 1.0]; let [lo, hi] = self.web_sizes(); let iw = if self.webs.wide > 0.0 { self.webs.wide } else { /* (a keyboard over it makes nothing smaller) */ ((a[3] + (self.keys - self.foot).max(0.0)) * shape).max(a[2]) }.clamp(lo, hi); let ih = iw / shape; let (mut mid, size) = (self.webs.mid, [iw, ih]);
        if m.keys && let Some(t) = self.webs.tap { mid = t; } let mut at = [0.0; 2]; for k in 0..2 { let (from, room) = (a[k], a[2 + k]); at[k] = if size[k] <= room { from + (room - size[k]) / 2.0 } else { (from + room / 2.0 - mid[k] * size[k]).clamp(from + room - size[k], from) }; }
        if m.on.is_none() { self.web_face(pen, s, a, a, 0.0, &m); } else { self.web_face(pen, s, [at[0], at[1], iw, ih], a, 0.0, &m); }
    }
    /// The last thing somebody else said since it became large.
    fn said_since(&self, to: To) -> Option<usize> { let t = self.house.talk(to); let k = t.iter().rposition(|m| !m.note && !m.me && m.state != State::Gone && !self.folded(m))?; let from = if self.webs.heard.is_empty() { 0 } else { t.iter().position(|m| m.id == self.webs.heard).map_or(t.len(), |k| k + 1) }; (k >= from).then_some(k) }
    fn web_word(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, k: usize, r: [f32; 4]) {
        let c = self.tone(); self.slab(pen, s, r); self.hot(pen, r, Act::Browse(Do::Small)); let m = self.house.talk(to)[k].clone(); let who = self.speaker(to, &m); let bold = Look { size: 13.5, bold: true, ..Look::default() }; let who = self.fit(pen, &who, bold, r[2] * 0.34); let nw = pen.kit.ty.measure(&who, None, bold).0.ceil(); let text = if m.text.trim().is_empty() { self.tr("รูปภาพ").to_string() } else { self.called_out(to, &m).replace('\n', " ") };
        pen.text(r[0] + 12.0, r[1] + 7.4, &who, None, bold, c.ink, 1.0); self.label(pen, [r[0] + 20.0 + nw, r[1] + 7.4, r[2] - nw - 32.0], &text, 13.5, false, c.ink);
    }
    /// Who is in it, the one who has it in hand marked; and from the right end: away from it, over for everybody, heard here or not, the keyboard of a phone.
    fn web_row(&mut self, pen: &mut Pen, to: To, m: &Mine, p: &Page, [x, y, w, h]: [f32; 4]) {
        let c = self.tone(); let paper = [c.paper[0], c.paper[1], c.paper[2]]; let dim = |k: usize| paper[k] * 0.78 + c.ink[k] * 0.22; let soft = [dim(0), dim(1), dim(2), 1.0]; let (r, cy) = (20.0, y + h / 2.0); let mut end = x + w - 14.0; let who = self.web_people(to);
        let mut put = |a: &mut App, pen: &mut Pen, sign: &'static str, on: bool, act: Do| { a.round_key(pen, [end - r, cy], r, sign, if on { solid(c.ink) } else { soft }, if on { paper } else { c.ink }, Act::Browse(act)); end -= r * 2.0 + 8.0; }; put(self, pen, icons::CLOSE, false, Do::Go); if m.on.is_some() { if self.wide() && !self.web_large(to) && !self.web_small() { let on = self.webs.large; put(self, pen, icons::WIDEN, on, if on { Do::Small } else { Do::Large }); } /* (white is what is not as usual, as with a film) */ put(self, pen, if self.webs.mute { icons::MUTE } else { icons::SOUND }, self.webs.mute, Do::Loud); if self.touch.on && !self.web_small() && !self.web_silent() { put(self, pen, icons::FONT, false, Do::Keys); } if self.web_large(to) { put(self, pen, icons::CHAT_LINE, false, Do::Small); } else if self.web_small() { put(self, pen, icons::WIDEN, true, Do::Large); } } if m.on.is_some() && self.wide() && w > 520.0 { end = self.softer_line(pen, [end - 4.0, cy], &c) - 4.0; }
        if m.own && who.len() > 1 { let t = self.tr("ปิดให้ทุกคน"); let bw = self.long(pen, t, 13.0, true) + 26.0; if end - bw - x > 150.0 { self.button(pen, [end - bw, cy - 17.0, bw, 34.0], t, false, true, Act::Browse(Do::End)); end -= bw + 8.0; } }
        let clip = suit::held(pen, [x, y, end - x - 4.0, h]); for (k, i) in who.iter().enumerate() { let q = [x + 12.0 + k as f32 * 42.0, cy - 19.0, 38.0, 38.0]; if q[0] > end { break; } self.sticker(pen, *i, k, [q[0] + 19.0, cy], 38.0); if !p.hand.is_empty() && self.house.rooms[*i].id == p.hand { let b = [q[0] + 33.0, cy + 13.0]; pen.dot(b, 9.5, paper, 1.0); pen.dot(b, 8.0, c.ink, 1.0); pen.icon(b, icons::PENCIL, 10.5, paper, 1.0); } if *i != 0 { self.someone(pen, *i, q); } } pen.clip = clip;
    }
    /// What one types into the page, seen here as well: on a phone the page's own caret may lie under a thumb.
    fn web_keyboard(&mut self, pen: &mut Pen, s: Option<&Suit>, [x, cy, w]: [f32; 3]) {
        let c = self.tone(); let r = [x, cy - 21.0, w, 42.0]; self.slab(pen, s, r); let mut end = x + w - 6.0; let paper = [c.paper[0], c.paper[1], c.paper[2]]; self.round_key(pen, [end - 16.0, cy], 16.0, icons::TICK, solid(c.ink), paper, Act::Enter("web")); end -= 40.0; self.knob(pen, [end - 14.0, cy], icons::CLOSE, 17.0, c.soft, Act::Browse(Do::Keys)); end -= 34.0; pen.icon([x + 20.0, cy], icons::PENCIL, 17.0, c.soft, 1.0);
        let f = [x + 38.0, cy - 13.0, end - x - 44.0, 26.0]; if self.text("web").chars().all(|c| c == NOTHING) { self.label(pen, [f[0], cy - 9.6, f[2]], self.tr("พิมพ์ลงในหน้าเว็บ"), 14.5, false, c.soft); } self.slot(pen, Slot { id: "web", at: f, hit: [x + 34.0, r[1], end - x - 36.0, r[3]], hint: "", size: 14.5, lines: false, secret: false });
    }
    /// The page itself asks something, and does nothing until somebody has answered.
    fn web_question(&mut self, pen: &mut Pen, s: Option<&Suit>, words: &str, two: bool, r: [f32; 4]) {
        self.slab(pen, s, r); let c = self.tone(); let mut end = r[0] + r[2] - 8.0; let cy = r[1] + r[3] / 2.0; for (t, strong, act) in [("ตกลง", true, Do::Yes), ("ยกเลิก", false, Do::No)] { if act == Do::No && !two { continue; } let t = self.tr(t); let bw = self.long(pen, t, 13.0, true) + 26.0; self.button(pen, [end - bw, cy - 16.0, bw, 32.0], t, strong, true, Act::Browse(act)); end -= bw + 8.0; }
        let look = Look { size: 13.5, max: end - r[0] - 20.0, lead: 1.2, ..Look::default() }; let t = pen.kit.ty.cut(words, None, look, 2).unwrap_or(words.into()); let th = pen.kit.ty.measure(&t, None, look).1; pen.text(r[0] + 12.0, cy - th / 2.0, &t, None, look, c.ink, 1.0);
    }
    /// What there is to know of it, when there is something.
    fn web_line(&self, m: &Mine, p: &Page) -> Option<String> { let left = if p.until > 0 { (p.until - self.now()) / 60_000 } else { i64::MAX }; if m.how == How::Again { Some(self.tr("สัญญาณหลุด กำลังต่อให้ใหม่...").into()) } else if (0..10).contains(&left) { Some(self.tr("ปิดเองในอีก {} นาที แล้วเปิดใหม่ได้").replace("{}", &(left + 1).to_string())) } else if m.on.is_some() && p.home && !self.web_silent() { Some(self.tr("ทุกคนในนี้กดได้ อย่าล็อกอินบัญชีสำคัญ").into()) } else { None } }
    /// While you are in it and look at something else: the way back, and out.
    pub(super) fn web_piece(&mut self, pen: &mut Pen, [x, y, w, h]: [f32; 4]) {
        let c = self.tone(); let cy = y + h / 2.0; let paper = [c.paper[0], c.paper[1], c.paper[2]]; pen.flat([x, y, w, h], solid(c.ink), h / 2.0, 0, 0.0, None); self.hot(pen, [x, y, w, h], Act::Browse(Do::There)); let r = h / 2.0 - 4.0; let dim = |k: usize| c.ink[k] * 0.78 + paper[k] * 0.22; self.round_key(pen, [x + w - 4.0 - r, cy], r, icons::CLOSE, [dim(0), dim(1), dim(2), 1.0], paper, Act::Browse(Do::Go));
        pen.icon([x + 22.0, cy], icons::WORLD, 19.0, paper, 1.0); let l = x + 40.0; let p = self.webs.mine.as_ref().and_then(|m| m.on.as_ref()).filter(|p| !p.home); let t = p.map_or_else(|| self.tr("กลับไปที่เบราว์เซอร์").to_string(), |p| format!("{}: {}", self.tr("กลับไปดูต่อ"), if p.title.is_empty() { host(&p.url) } else { &p.title })); self.label(pen, [l, cy - 9.6, x + w - r * 2.0 - 12.0 - l], &t, 13.5, true, paper);
    }
}
