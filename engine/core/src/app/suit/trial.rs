//! Two years nobody ships: each brings a `Least`, a page with only what every page has to have on it, and not one function of its
//! own. The tests walk through the whole app in them (../tests_year.rs), so what a new year leaves out is seen to be worked out
//! from what it brought. To look at them: `cargo run -p warren-host --features trial --example shots`, with TRIAL=1.
use super::{super::measured, year::{Cut, Least}, *};
use crate::board;
use serde_json::{Value, json};
use std::{cell::Cell, sync::LazyLock};

thread_local! { static ON: Cell<bool> = const { Cell::new(false) }; static BARE: Cell<bool> = const { Cell::new(false) }; }
/// Nobody lays a field of their own over the one that is in use (every shell does): the engine writes what is in it, so that a picture shows what somebody sees.
pub fn no_shell() { BARE.with(|b| b.set(true)); }
pub(in super::super) fn bare() -> bool { BARE.with(Cell::get) }
/// Are they among the years there are, on this thread?
pub(super) fn on() -> bool { ON.get() }
/// Puts them in, or takes them out. Before the app is made.
pub fn put(yes: bool) {
    ON.set(yes); if !yes { return warren_page::trial(None); }
    // what engine/page and the server read about a year comes off its boards, for these as for the others
    static SAID: LazyLock<(Value, Value)> = LazyLock::new(|| {
        let mut all: Value = serde_json::from_str(include_str!("../../../../page/years.json")).expect("years.json reads"); let mut sizes: Value = serde_json::from_str(include_str!("../../../../eras/sizes.json")).expect("sizes.json reads"); let mut ty = measured::letters();
        for y in [EARLY.id(), LATE.id()] { let (b, p) = (board::of(y).expect("a page"), board::small(y).expect("a phone's page")); let e = measured::entry(&mut ty, y, b, &names(y)); all["years"].as_array_mut().expect("years").push(e); sizes[y] = serde_json::from_str(&measured::sizes(b, p)).expect("its sizes"); } (all, sizes)
    }); warren_page::trial(Some((&SAID.0, &SAID.1)));
}

/// What people of the sample house said and did, for `App::news_here`.
pub(in crate::app) const SAID: [&str; 6] = ["ภาพนี้คือเรา", "แวะมาทัก <3 เพลงหน้านี้ดีมาก", "จริง 5555", "@me มาดูอันนี้", "คืนนี้สี่ทุ่ม", "ผู้ดูแล"];

pub(super) struct Made(usize);
/// A light one with a pattern that repeats, and a dark one of one colour.
pub(super) static EARLY: Made = Made(0);
pub(super) static LATE: Made = Made(1);
impl Cut for Made { fn least(&self) -> &'static Least {
    static A: LazyLock<[Least; 2]> = LazyLock::new(|| [
        made(Least { id: "1994", called: "1994 grey", page: [""; 2], paper: 0xc6c6c6, ink: 0x101010, accent: 0x0000ee, letters: "tinos-700", cloth: Some(("era/satin.jpg", [240.0; 2])) }),
        made(Least { id: "2018", called: "2018 stories", page: [""; 2], paper: 0x1d1033, ink: 0xffffff, accent: 0xffd23f, letters: "anton", cloth: None })]); &A[self.0]
} }
fn made(l: Least) -> Least { Least { page: [page(&l, true), page(&l, false)], ..l } }
/// What somebody writes down about its places in engine/page/names.json.
fn names(year: &str) -> Value { json!({ "name": year, "look": "Made up for a test.", "ink": ["#000000", "#ffffff"], "parts": { "headline": "the name of the page", "photo": "the owner's portrait", "about": "who the owner is", "menu": "three links" }, "plain": { "title": "{name}", "about": { "now": "", "th": "เขียนเรื่องของคุณตรงนี้", "en": "Write about yourself here" } }, "words": { "title": "the headline", "about": "a paragraph" }, "photos": { "me": "the owner's portrait" } }) }
/// As compile.js would have written it down: a sheet of their paper on their cloth, a name, a face, a paragraph, and ways to write to them, to their friends and to wear it.
fn page(l: &Least, wide: bool) -> &'static str {
    let (x, w) = if wide { (290.0, 820.0) } else { (28.0, 334.0) }; let tile = l.cloth.map(|(f, z)| (f.trim_start_matches("era/"), z)); let (paper, ink, accent) = (hex(l.paper), hex(l.ink), hex(l.accent));
    let (head, face, about, menu) = if wide { ([x, 40.0, w, 64.0], [x, 130.0, 260.0, 260.0], [x + 300.0, 130.0, w - 300.0, 200.0], [x, 430.0, w, 48.0]) } else { ([x, 40.0, w, 48.0], [x, 110.0, w, 300.0], [x, 430.0, w, 160.0], [x, 610.0, w, 48.0]) }; let size = if wide { 44.0 } else { 32.0 };
    let word = |t: &str, f: &str, s: f32, col: [f32; 4], x: f32, y: f32, w: f32, p: usize, id: Option<&str>| { let mut o = json!({ "k": "word", "t": t, "f": f, "s": s, "c": col, "x": x, "y": y, "w": w, "p": p }); if let Some(id) = id { o["id"] = json!(id); } o };
    let slot = |id: &str, t: &str, f: &str, s: f32, lead: f32, at: [f32; 4], p: usize, most: usize| json!({ "id": id, "p": p, "x": at[0], "y": at[1] + lead * 0.5 + s * 0.35, "w": at[2], "at": at, "side": 0, "lead": lead, "tall": at[3], "most": most, "text": t, "f": f, "s": s, "c": ink });
    let mut draw = vec![json!({ "k": "box", "c": paper, "at": [x - 20.0, 0, w + 40.0, 900] }), word("my page", l.letters, size, ink, head[0], head[1] + head[3] * 0.5 + size * 0.35, 200.0, 1, Some("title")), json!({ "k": "art", "a": 0, "uv": [0, 0, 1, 1], "id": "me", "fit": 1, "at": face, "p": 2 }), word("hello", "arimo-400", 16.0, ink, about[0], about[1] + 17.6, 60.0, 3, Some("about"))];
    let (mut hits, mut looks) = (vec![], vec![]); let third = (menu[2] / 3.0).floor(); for (n, (t, what, to)) in [("write to me", "act", "talk"), ("my friends", "go", "all"), ("wear this", "act", "wear")].into_iter().enumerate() {
        let r = [menu[0] + third * n as f32, menu[1], third, menu[3]]; draw.push(json!({ "k": "box", "c": accent, "at": [r[0] + 3.0, r[1], r[2] - 6.0, r[3]], "p": 4 })); let on = super::super::bar::on(accent); draw.push(word(t, "arimo-700", 14.0, solid(on), r[0] + 12.0, r[1] + 29.0, 84.0, 4, None)); let mut h = json!({ "at": r, "p": 4 }); h[what] = json!(to); hits.push(h); looks.push(json!([0, r[0], r[1], r[2], r[3], ""])); }
    let mut art = vec![json!(["t_sky.jpg", 560, 392, 1, 0])]; let mut ground = json!({ "c": paper }); if let Some((f, z)) = tile { let k: Value = serde_json::from_str(include_str!("../../../../eras/art/sizes.json")).expect("sizes"); art.push(json!([f, k[f][0], k[f][1], 1, 0])); ground = json!({ "a": 1, "z": z }); }
    let part = |id: &str, at: [f32; 4]| json!({ "id": id, "at": at });
    json!({ "h": 900, "px": 0, "w": if wide { 1440 } else { 390 }, "tall": if wide { 900 } else { 750 }, "reach": if wide { 1130 } else { 0 }, "ground": ground, "art": art, "draw": draw, "hits": hits, "looks": looks, "parts": [part("headline", head), part("photo", face), part("about", about), part("menu", menu)],
        "words": [slot("title", "my page", l.letters, size, head[3], head, 1, 1), slot("about", "hello", "arimo-400", 16.0, 24.0, about, 3, 6)], "chat": null, "field": null }).to_string().leak()
}

/// Every form and sheet there is, by a name: for the tests, and for looking at them all beside each other (`form:<name>` in `shots`).
pub const FORMS: [&str; 46] = ["piece", "piece-gif", "piece-crew", "in", "up", "try", "forgot", "claim", "me", "mail", "pass", "out", "open", "held", "shut", "folk", "called", "gone", "more", "more-post", "tell", "block", "sure-out", "sure-quit", "sure-unfriend", "sure-delete", "sure-anyway", "far", "let", "set-seen", "set-style", "set-ai", "new", "new-chat", "new-post", "crew-make", "crew-menu", "crew-front", "crew-people", "crew-person", "crew-asks", "crew-ranks", "crew-rank", "crew-talk", "crew-invite", "crew-rules"];
impl App {
    /// These are on your page now; nobody: the line that says a friend will see you on theirs.
    pub fn callers_shown(&mut self, who: &str) { if who.is_empty() { let t = self.tr(yours::ROAMS).to_string(); return self.undo(t, rest::Back::Roam); } self.net.callers = who.split(',').map(String::from).collect(); for k in self.net.callers.clone() { if let Some(i) = self.house.find(&k) { let r = &mut self.house.rooms[i]; (r.here, r.busy, r.bond) = (true, false, Bond::Friend); } } self.web.rev += 1; }
    pub fn form_shown(&mut self, name: &str) {
        use {account::{About, Desk, Do, Last}, crews::Part, settings::Set}; let desk = |a: &mut App, d: Desk| a.act(Act::Desk(Do::Open(d))); let keep = |a: &mut App, p: Part| { let Some(k) = a.house.crews.first_mut() else { return }; if let Some(m) = &mut k.me { m.owner = true; } /* (whoever is not signed in is asked to join when they press) */ if a.net.on() { a.act(Act::Crew(crews::Do::Part(0, p))); } else { a.show(Place::Keep(0, p)); } }; self.act(Act::Shut);
        match name {
            "piece" => { desk(self, Desk::Me); self.lay_face("scene/tokyo-rain", face::Whose::Mine); } "piece-gif" => { desk(self, Desk::Me); self.photo_moves("scene/tokyo-rain"); self.lay_face("scene/tokyo-rain", face::Whose::Mine); } "piece-crew" => self.lay_face("scene/tokyo-rain", face::Whose::Crew(0)),
            "in" => desk(self, Desk::In), "up" => desk(self, Desk::Up), "try" => desk(self, Desk::Try), "forgot" => desk(self, Desk::Forgot), "claim" => desk(self, Desk::Claim), "me" => desk(self, Desk::Me), "mail" => desk(self, Desk::Mail), "pass" => desk(self, Desk::Pass), "out" => desk(self, Desk::Out), "open" => desk(self, Desk::Open),
            "held" => desk(self, Desk::Held), "shut" => desk(self, Desk::Shut), "folk" => desk(self, Desk::Folk(0)), "called" => desk(self, Desk::Called(0)), "gone" => desk(self, Desk::Gone), "more" => desk(self, Desk::More(About::Room(1))), "more-post" => desk(self, Desk::More(About::Post(0))), "tell" => desk(self, Desk::Tell(About::Room(1))), "block" => desk(self, Desk::Block(1)),
            "sure-out" => desk(self, Desk::Sure(Last::Out)), "sure-quit" => desk(self, Desk::Sure(Last::Quit(0))), "sure-unfriend" => desk(self, Desk::Sure(Last::Unfriend(1))), "sure-delete" => desk(self, Desk::Sure(Last::Delete(About::Post(0)))), "sure-anyway" => desk(self, Desk::Sure(Last::Anyway)), "far" => desk(self, Desk::Far), "let" => desk(self, Desk::Let(4)),
            "set-seen" => desk(self, Desk::Set(Set::Seen)), "set-style" => desk(self, Desk::Set(Set::Style)), "set-ai" => desk(self, Desk::Set(Set::Ais)), "new" => self.act(Act::Plus), "new-chat" => self.act(Act::NewChat), "new-post" => self.act(Act::NewPost),
            "crew-make" => self.show(Place::Keep(usize::MAX, Part::Make)), "crew-menu" => keep(self, Part::Menu), "crew-front" => keep(self, Part::Front), "crew-people" => keep(self, Part::People), "crew-person" => { let i = self.den.people.iter().map(|m| m.who).find(|i| *i != 0).unwrap_or(1); keep(self, Part::Person(i)) }, "crew-asks" => keep(self, Part::Asks), "crew-ranks" => keep(self, Part::Ranks), "crew-rank" => keep(self, Part::Rank(0)), "crew-talk" => keep(self, Part::Talk(0)), "crew-invite" => keep(self, Part::Invite), "crew-rules" => keep(self, Part::Rules),
            _ => panic!("no form is called {name}")
        }
    }
}
