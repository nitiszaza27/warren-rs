//! Several pages, one of them worn (app/sides.rs): pressed, by the clock, without a line, with hands on the page, and with a pretend server.
use super::*;
use super::super::{dress, sides::{self, Do, Leaf}, over::Over};
use crate::data::Begins;
use std::collections::BTreeMap;
use warren_page::{Op, Page};

const SIZES: [(f32, f32); 5] = [(1470.0, 849.0), (390.0, 844.0), (320.0, 568.0), (760.0, 640.0), (844.0, 390.0)];
fn mood(d: Do) -> Act { Act::Mood(d) }
fn year(a: &App) -> String { a.house.rooms[0].era.as_ref().map_or(String::new(), |e| e.id.clone()) }
fn at_home(size: (f32, f32)) -> App { let mut a = open(sample(), size.0, size.1); a.house.rooms[0].era = Some(Page { id: "2007".into(), ..Page::default() }); a.stale[0] = true; a.web.rev += 1; a.show(Place::Page(0)); rest(&mut a); a.boards(); a }
fn says(a: &mut App, slot: &str, t: &str) { a.does_to_page(vec![Op::Say { slot: slot.into(), text: Some(t.into()) }]); rest(a); }
fn title(a: &App) -> String { a.house.rooms[0].era.as_ref().and_then(|e| e.words.get("title")).cloned().unwrap_or_default() }
fn later(a: &mut App, ms: i64) { let now = a.now(); a.clock(now + ms, TZ); a.tick(0.01); a.frame(); }

/// The other end, as worker/sides.ts and worker/page-doc.ts have it: every page with its number, one of them worn, and every request in the order it comes.
struct There { on: String, rev: i64, all: Vec<(String, String, String, Value, Value)>, me: Value, times: Value, until: Value, back: Value, log: Vec<(String, String, Value)> }
impl There {
    fn new(page: &Page) -> There { There { on: "first".into(), rev: 1, all: vec![("first".into(), String::new(), String::new(), page.json_value(), json!({ "displayName": "Me" }))], me: json!({ "displayName": "Me" }), times: json!([]), until: Value::Null, back: Value::Null, log: vec![] } }
    fn one(&mut self, id: &str) -> Option<&mut (String, String, String, Value, Value)> { self.all.iter_mut().find(|s| s.0 == id) }
    fn wears(&mut self, id: &str) { let (on, me) = (self.on.clone(), self.me.clone()); if on != id { self.one(&on).expect("worn").4 = me; self.me = self.one(id).expect("there").4.clone(); self.back = json!(on); self.on = id.into(); self.rev += 1; } }
    fn sides(&self) -> Value { let many = self.all.len() > 1; json!({ "sides": { "now": self.on, "all": if many { self.all.iter().map(|s| json!({ "id": s.0, "name": s.1, "mark": s.2 })).collect() } else { vec![] }, "times": self.times, "until": self.until, "back": self.back, "next": null, "zone": null, "off": TZ }, "rev": self.rev, "undo": 0, "redo": 0, "whole": if many { self.all.iter().map(|s| json!({ "id": s.0, "name": s.1, "mark": s.2, "page": s.3, "self": if s.0 == self.on { &self.me } else { &s.4 } })).collect() } else { vec![] } }) }
    fn page(&self, id: &str) -> Value { json!({ "page": self.all.iter().find(|s| s.0 == id).expect("a page").3, "rev": self.rev, "undo": 0, "redo": 0, "made": { "who": "hand", "via": null, "at": 0 }, "done": [], "wrong": [], "side": id }) }
    fn answer(&mut self, how: &str, path: &str, b: &Value) -> (u32, Value) {
        self.log.push((how.into(), path.into(), b.clone())); let id = path.strip_prefix("/api/me/sides/").map(|p| p.trim_end_matches("/wear").to_string()).unwrap_or_default();
        match (how, path) {
            ("GET", "/api/me/page") => (200, self.page(&self.on.clone())), ("GET", "/api/me/sides") => (200, self.sides()),
            ("POST", "/api/me/sides") => { let id = b["id"].as_str().expect("named here").to_string(); if self.one(&id).is_none() { if self.all.len() == 1 { (self.all[0].1, self.all[0].2) = (b["first"]["name"].as_str().unwrap_or("").into(), b["first"]["mark"].as_str().unwrap_or("").into()); } let me = self.me.clone(); self.all.push((id, b["name"].as_str().unwrap_or("").into(), b["mark"].as_str().unwrap_or("").into(), b["page"].clone(), me)); } (200, self.sides()) }
            ("PUT", "/api/me/sides/times") => { self.times = b["times"].clone(); (200, self.sides()) } ("PUT", "/api/me/sides/zone") => (200, self.sides()),
            ("POST", p) if p.ends_with("/wear") => { if self.one(&id).is_none() { return (404, json!({ "error": { "code": "no_side" } })); } self.wears(&id); self.until = b["until"].clone(); (200, self.sides()) }
            ("PATCH", p) if p.starts_with("/api/me/sides/") => { let Some(s) = self.one(&id) else { return (404, json!({})) }; if let Some(n) = b["name"].as_str() { s.1 = n.into(); } if let Some(m) = b["mark"].as_str() { s.2 = m.into(); } (200, self.sides()) }
            ("DELETE", _) => { self.all.retain(|s| s.0 != id); (200, self.sides()) }
            ("POST", "/api/me/page/edit") | ("PUT", "/api/me/page") => { let id = b["side"].as_str().map_or(self.on.clone(), String::from); if b["base"] != json!(self.rev) { let mut v = self.page(&id); v["error"] = json!({ "code": "page_moved" }); return (409, v); }
                let was = self.one(&id).expect("a page").3.clone(); let new = if how == "PUT" { b["page"].clone() } else { let e = warren_page::edit_json(&was.to_string(), &b["ops"].to_string()); assert!(e.wrong.is_empty(), "{:?}", e.wrong); e.doc.json_value() }; self.one(&id).expect("a page").3 = new; self.rev += 1; (200, self.page(&id)) }
            ("PATCH", "/api/me/profile") => { let id = b["side"].as_str().map_or(self.on.clone(), String::from); let on = id == self.on; let me = if on { &mut self.me } else { &mut self.one(&id).expect("a page").4 }; for (k, v) in b.as_object().expect("an object") { if k != "side" { me[k] = v.clone(); } } (200, json!({ "profile": {} })) }
            _ => panic!("{how} {path}"),
        }
    }
    /// Answers what was asked, until nothing is.
    fn serve(&mut self, a: &mut App) { for _ in 0..80 { a.tick(1.0 / 60.0); a.tick(1.0 / 60.0); let c = mine(a); if c.is_empty() { rest(a); if (c.is_empty(), mine_waits(a)) == (true, false) { return; } continue; } for (id, how, path, body) in c { let (s, v) = self.answer(&how, &path, &body); a.answer(id, s, &v.to_string()); } } panic!("the app never stops asking: {:?}", self.log.iter().rev().take(6).collect::<Vec<_>>()); }
    /// Another machine of theirs, or the clock.
    fn turns(&mut self, a: &mut App, id: &str) { self.wears(id); let me = self.me.clone(); say(a, "USER_UPDATE", json!({ "id": "01a-me", "username": "me", "displayName": me["displayName"], "avatarUrl": null, "page": self.rev, "side": id })); say(a, "SIDES", json!({ "rev": self.rev })); }
    fn title(&self, id: &str) -> String { self.all.iter().find(|s| s.0 == id).expect("a page").3["words"]["title"].as_str().unwrap_or("").into() }
}
fn is_mine(p: &str) -> bool { p.starts_with("/api/me/page") && !p.starts_with("/api/me/page/card") || p.starts_with("/api/me/sides") || p == "/api/me/profile" }
/// What was asked about them and is not answered; everything else is nobody's business here.
fn mine(a: &mut App) -> Vec<(u32, String, String, Value)> { calls(&a.asks()).into_iter().filter(|c| is_mine(&c.2)).collect() }
fn mine_waits(a: &mut App) -> bool { let v: Vec<Ask> = a.asks().into_iter().filter(|x| matches!(x, Ask::Call { path, .. } if is_mine(path))).collect(); let some = !v.is_empty(); a.asks.extend(v); some }
trait Whole { fn json_value(&self) -> Value; }
impl Whole for Page { fn json_value(&self) -> Value { serde_json::to_value(self).expect("a page") } }
/// Signed in, with a page that says "day" and a second one of 2009 that was just made and says "night".
fn two(size: (f32, f32)) -> (App, There) {
    let mut a = inside(); a.resize(size.0, size.1, 1.0, [0.0; 2]); let p = Page { id: "2007".into(), words: BTreeMap::from([("title".to_string(), "day".to_string())]).into_iter().collect(), ..Page::default() }; a.house.rooms[0].era = Some(p.clone()); let mut t = There::new(&p); a.show(Place::Page(0)); rest(&mut a); a.moods.there = true; t.serve(&mut a);
    a.act(mood(Do::Open)); rest(&mut a); a.act(mood(Do::Ready(3))); t.serve(&mut a); a.act(Act::Shut); a.act(Act::Dress); says(&mut a, "title", "night"); a.act(Act::Done); t.serve(&mut a); assert_eq!((title(&a), t.on.clone(), t.all.len()), ("night".into(), a.house.sides.all[1].id.clone(), 2)); (a, t)
}

// ---- pressed
#[test] fn one_press_makes_a_mood_and_one_press_changes_back() {
    for size in [SIZES[0], SIZES[1], SIZES[2]] {
        let mut a = at_home(size); says(&mut a, "title", "day"); a.house.rooms[0].line = "awake".into(); a.frame(); assert!(spot(&a, mood(Do::Open)).is_some(), "{size:?}: {:?}", a.hits.iter().filter(|h| matches!(h.act, Act::Mood(_) | Act::Dress | Act::Seek | Act::Desk(_))).map(|h| (h.act, h.c, h.half)).collect::<Vec<_>>()); press(&mut a, mood(Do::Open)); assert!(matches!(a.over, Some(Over::Moods)), "{size:?}");
        press(&mut a, mood(Do::Ready(0))); assert_eq!((year(&a).as_str(), a.house.sides.all.len(), title(&a).as_str()), ("2008", 2, ""), "{size:?}: worn at once"); assert!(matches!(a.over, Some(Over::Moods)), "and there is more one can say about it"); assert_eq!(a.house.sides.all[0].mark, "🙂");
        press(&mut a, Act::Shut); assert!(a.over.is_none()); says(&mut a, "title", "sunny"); a.house.rooms[0].line = "outside".into();
        // the signs at the foot: one press and it is the other one, all of it
        press(&mut a, mood(Do::Wear(0))); assert_eq!((year(&a).as_str(), title(&a).as_str(), a.house.rooms[0].line.as_str()), ("2007", "day", "awake"), "{size:?}");
        press(&mut a, mood(Do::Wear(1))); assert_eq!((year(&a).as_str(), title(&a).as_str(), a.house.rooms[0].line.as_str()), ("2008", "sunny", "outside"));
        // nothing comes up over the signs: the next press is as near as this one was
        assert!(a.notice.is_none()); press(&mut a, mood(Do::Wear(0))); assert_eq!(year(&a), "2007"); assert!(mine(&mut a).is_empty(), "nobody is signed in");
        // pressed once more the sign of the one that is worn opens it all
        press(&mut a, mood(Do::Wear(0))); assert!(matches!(a.over, Some(Over::Moods)));
    }
}
#[test] fn the_house_that_is_kept_has_them_all() {
    let mut a = at_home(SIZES[1]); says(&mut a, "title", "day"); a.act(mood(Do::Ready(1))); says(&mut a, "title", "songs"); a.set_times(vec![Begins { side: "first".into(), at: 420, days: 127 }]);
    let kept: House = serde_json::from_str(&a.saved()).expect("reads"); let mut b = open(kept, 390.0, 844.0); assert_eq!((title(&b).as_str(), b.house.sides.times.len()), ("songs", 1)); b.act(mood(Do::Wear(0))); assert_eq!(title(&b), "day");
    // whoever has one page has nothing of it in their file
    assert!(!phone().saved().contains("\"sides\""));
}
#[test] fn what_is_said_stands_over_the_signs_and_never_on_them() {
    for size in SIZES { let mut a = at_home(size); a.act(mood(Do::Ready(0))); a.act(Act::Shut); a.tell("อะไรสักอย่าง"); for _ in 0..20 { a.tick(1.0 / 60.0); } a.frame(); let said = a.spoken().into_iter().find(|s| s.words == "อะไรสักอย่าง"); let sign = a.hits.iter().find(|h| h.act == mood(Do::Wear(0))).expect("a sign"); if let Some(s) = said { assert!(s.at[1] + s.at[3] <= sign.c[1] - sign.half[1] + 1.0, "{size:?}: {:?} {:?}", s.at, sign.c); } assert!(spot(&a, mood(Do::Wear(0))).is_some() && spot(&a, mood(Do::Open)).is_some(), "{size:?}"); }
}
#[test] fn who_cannot_see_it_hears_what_each_is_called() {
    let mut a = at_home(SIZES[1]); a.act(mood(Do::Ready(0))); a.act(Act::Shut); rest(&mut a); a.frame(); let said = |a: &mut App| a.spoken().into_iter().map(|s| (s.words, s.on)).collect::<Vec<_>>(); let s = said(&mut a); assert!(s.contains(&("ปกติ".into(), false)) && s.contains(&("สดใส".into(), true)), "{s:?}");
    a.act(mood(Do::Open)); a.act(mood(Do::Time(None))); rest(&mut a); a.frame(); let s = said(&mut a); for w in ["จันทร์", "อาทิตย์", "19 นาฬิกา", "21 นาฬิกา", "นาทีที่ 5"] { assert!(s.iter().any(|x| x.0 == w), "{w} in {s:?}"); }
}
#[test] fn a_step_back_never_leads_into_another_mood() { let mut a = at_home(SIZES[0]); says(&mut a, "title", "day"); a.act(mood(Do::Ready(0))); a.act(mood(Do::Wear(0))); a.act(Act::Dress); rest(&mut a); a.act(Act::Dressing(dress::Do::Undo)); rest(&mut a); assert_eq!((year(&a).as_str(), title(&a).as_str()), ("2007", "day")); }
#[test] fn one_that_is_let_go_is_gone_with_its_times_and_the_last_one_stays() {
    for size in [SIZES[0], SIZES[1], SIZES[2]] {
        let mut a = at_home(size); a.act(mood(Do::Ready(0))); a.act(mood(Do::Open)); let id = a.house.sides.all[1].id.clone(); a.set_times(vec![Begins { side: "first".into(), at: 420, days: 127 }, Begins { side: id, at: 1200, days: 127 }]); rest(&mut a); press(&mut a, mood(Do::Go(Leaf::One))); press(&mut a, mood(Do::Drop)); assert_eq!(a.house.sides.all.len(), 2, "it is asked first"); press(&mut a, mood(Do::Not)); press(&mut a, mood(Do::Drop)); press(&mut a, mood(Do::Sure)); assert_eq!(year(&a), "2007"); assert!(!a.several() && a.house.sides.times.is_empty(), "{size:?}");
    }
}
#[test] fn it_is_called_what_one_writes_and_has_the_sign_one_presses() {
    let mut a = at_home(SIZES[1]); a.act(mood(Do::Ready(2))); press(&mut a, mood(Do::Open)); press(&mut a, mood(Do::Go(Leaf::One))); press(&mut a, Act::Type("mood")); assert_eq!(a.field().map(|f| (f.id, f.text)), Some(("mood".into(), "เหงา".into()))); a.typed("คิดถึงแม่", false); a.frame(); press(&mut a, mood(Do::Mark(11))); press(&mut a, mood(Do::Go(Leaf::Now))); let s = &a.house.sides.all[1]; assert_eq!((s.name.as_str(), s.mark.as_str()), ("คิดถึงแม่", "🥀"));
    // with nothing in it, it stays what it was
    a.act(mood(Do::Go(Leaf::One))); a.texts.insert("mood", "  ".into()); a.act(Act::Shut); assert_eq!(a.house.sides.all[1].name, "คิดถึงแม่");
}
#[test] fn ten_and_no_more() { let mut a = at_home(SIZES[1]); for n in 0..12 { a.act(mood(Do::Ready(n % 8))); } assert_eq!(a.house.sides.all.len(), sides::MOST); a.act(mood(Do::Open)); rest(&mut a); a.frame(); assert!(!a.hits.iter().any(|h| h.act == mood(Do::Go(Leaf::Ready)))); a.act(Act::Shut); rest(&mut a); a.frame(); let on = a.side_at(); assert!(spot(&a, mood(Do::Wear(on))).is_some(), "the one that is worn is always among the signs"); }

// ---- by the clock
/// MS is 2026-12-23 11:26:40 in Bangkok, a Wednesday.
#[test] fn what_begins_next_is_the_same_as_on_the_server() {
    let t = |side: &str, h: u16, days: u8| Begins { side: side.into(), at: h * 60, days }; let day = 86_400_000i64; let midnight = (MS + 7 * 3_600_000).div_euclid(day) * day - 7 * 3_600_000; let at = |d: i64, h: i64| midnight + d * day + h * 3_600_000; let v = [t("day", 7, 127), t("night", 20, 127)];
    assert_eq!(super::super::when::wall(MS, TZ).wd, 3); assert_eq!(sides::next_of(&v, MS, TZ), Some((at(0, 20), "night"))); assert_eq!(sides::next_of(&v, at(0, 20), TZ), Some((at(1, 7), "day")), "the very moment is not to come any more"); assert_eq!(sides::next_of(&[t("a", 9, 1 << 2)], at(0, 9), TZ), Some((at(7, 9), "a")), "Wednesday in a week"); assert_eq!(sides::next_of(&[t("a", 1, 1 << 6)], MS, TZ), Some((at(4, 1), "a")), "Sunday"); assert_eq!(sides::next_of(&[], MS, TZ), None);
    // whoever is east of the date line has another day by then
    assert_eq!(sides::next_of(&[t("a", 1, 1 << 3)], MS, 840).map(|n| super::super::when::wall(n.0, 840).wd), Some(4));
}
#[test] fn signed_out_the_app_looks_at_the_clock_itself() {
    let mut a = at_home(SIZES[1]); a.act(mood(Do::Ready(0))); a.act(mood(Do::Wear(0))); press(&mut a, mood(Do::Open)); press(&mut a, mood(Do::Go(Leaf::Times))); press(&mut a, mood(Do::Both)); assert_eq!(a.house.sides.times.iter().map(|t| t.at).collect::<Vec<_>>(), [420, 1200]); assert_eq!(year(&a), "2007", "saying when changes nothing now"); a.act(Act::Shut); rest(&mut a);
    let to = a.house.sides.next.clone().expect("something comes").0; let left = to - a.now(); later(&mut a, left - 2_000); assert_eq!(year(&a), "2007"); later(&mut a, 3_000); assert_eq!(year(&a), "2008", "eight in the evening"); assert!(a.notice.is_some(), "and it is said");
    // put on by hand it holds until the next begins
    a.act(mood(Do::Wear(0))); later(&mut a, 3_600_000); assert_eq!(year(&a), "2007"); let left = a.house.sides.next.clone().expect("the morning").0 - a.now(); later(&mut a, left + 1); a.act(mood(Do::Wear(1))); later(&mut a, 60_000); assert_eq!(year(&a), "2008"); let left = a.house.sides.next.clone().expect("the evening").0 - a.now(); later(&mut a, left - 1000); assert_eq!(year(&a), "2008");
}
#[test] fn for_an_hour_and_then_it_is_as_it_was() {
    let mut a = at_home(SIZES[1]); a.act(mood(Do::Ready(0))); a.act(mood(Do::Wear(0))); a.act(mood(Do::Open)); rest(&mut a); press(&mut a, mood(Do::Wear(1))); press(&mut a, mood(Do::For(1))); press(&mut a, mood(Do::For(3))); press(&mut a, mood(Do::For(1))); a.act(Act::Shut); let left = a.house.sides.until - a.now(); assert!((3_500_000..=3_600_000).contains(&left), "{left}");
    later(&mut a, left - 1_000); assert_eq!(year(&a), "2008"); later(&mut a, 2_000); assert_eq!((year(&a).as_str(), a.house.sides.until), ("2007", 0));
}
#[test] fn nobody_is_changed_under_their_own_hands() {
    let mut a = at_home(SIZES[0]); a.act(mood(Do::Ready(0))); a.act(mood(Do::Wear(0))); let id = a.house.sides.all[1].id.clone(); a.set_times(vec![Begins { side: id, at: 1200, days: 127 }]); let left = a.house.sides.next.clone().expect("tonight").0 - a.now(); a.act(Act::Dress); rest(&mut a); later(&mut a, left + 5); says(&mut a, "title", "half a wo"); assert_eq!(year(&a), "2007", "not while they are at it"); a.act(Act::Done); rest(&mut a); assert_eq!(year(&a), "2008", "but then"); a.act(mood(Do::Wear(0))); assert_eq!(title(&a), "half a wo", "and nothing is lost");
}
#[test] fn a_time_is_chosen_on_two_wheels_that_come_to_rest() {
    for size in [SIZES[0], SIZES[1], SIZES[2]] {
        let mut a = at_home(size); a.act(mood(Do::Ready(0))); a.act(mood(Do::Open)); a.act(mood(Do::Go(Leaf::Times))); rest(&mut a); press(&mut a, mood(Do::Time(None))); let h = a.hits.iter().find(|h| h.act == Act::Pane(Pane::Wheel(0))).map(|h| h.c).unwrap_or_else(|| panic!("{size:?}: a wheel")); a.asks();
        // twenty to begin with; pushed up by two rows and a bit it is twenty-two, and rests there
        for _ in 0..8 { a.wheel(h[0], h[1], 0.0, -10.5, 0); a.tick(1.0 / 60.0); } rest(&mut a); assert_eq!(a.rolls[&Pane::Wheel(0)][0], 22.0 * 38.0, "{size:?}"); assert!(a.asks().contains(&Ask::Tick), "every hour is felt"); a.frame(); a.act(mood(Do::Turn(1, 1))); rest(&mut a); press(&mut a, mood(Do::Days(31))); press(&mut a, mood(Do::Day(5))); press(&mut a, mood(Do::Keep)); let t = &a.house.sides.times; assert_eq!((t.len(), t[0].at, t[0].days), (1, 22 * 60 + 5, 63), "{size:?}");
        // nothing changes it back: one press sees to that; and it can be opened again and let go
        press(&mut a, mood(Do::Home)); assert_eq!(a.house.sides.times.iter().map(|t| (t.at, t.side == "first")).collect::<Vec<_>>(), [(420, true), (1325, false)]); press(&mut a, mood(Do::Time(Some(1)))); assert_eq!(a.rolls[&Pane::Wheel(0)][0], 22.0 * 38.0); press(&mut a, mood(Do::Away)); assert_eq!(a.house.sides.times.len(), 1);
    }
}
#[test] fn one_notch_of_a_mouse_is_one_row_on_every_machine() {
    let mut a = at_home(SIZES[1]); a.act(mood(Do::Ready(0))); a.act(mood(Do::Open)); a.act(mood(Do::Time(None))); rest(&mut a); a.frame(); let h = a.hits.iter().find(|h| h.act == Act::Pane(Pane::Wheel(0))).expect("a wheel").c; let at = |a: &App| a.rolls[&Pane::Wheel(0)][0] / 38.0;
    assert!(a.by_notch(h[0], h[1]) && !a.by_notch(20.0, 20.0)); assert_eq!(at(&a), 20.0);
    // Windows and most browsers: a hundred points; three quick ones are three
    a.wheel(h[0], h[1], 0.0, -100.0, 0); rest(&mut a); assert_eq!(at(&a), 21.0); for _ in 0..3 { a.wheel(h[0], h[1], 0.0, 100.0, 1); a.tick(1.0 / 60.0); } rest(&mut a); assert_eq!(at(&a), 18.0);
    // a Mac: a slow one goes twelve points, in a browser four, and in Firefox three lines
    for (by, to) in [(-12.0, 19.0), (-4.0, 20.0), (3.0, 19.0), (12.0, 18.0)] { a.wheel(h[0], h[1], 0.0, by, 1); a.wheel(0.0, 0.0, 0.0, 0.0, 2); rest(&mut a); assert_eq!(at(&a), to, "{by}"); }
    // and past midnight there is nothing
    for _ in 0..30 { a.wheel(h[0], h[1], 0.0, 100.0, 0); a.tick(1.0 / 60.0); } rest(&mut a); assert_eq!(at(&a), 0.0); a.wheel(h[0], h[1], 0.0, 4.0, 1); rest(&mut a); assert_eq!(at(&a), 0.0);
}
#[test] fn what_somebody_has_is_not_offered_again() {
    let mut a = at_home(SIZES[1]); a.act(mood(Do::Ready(0))); a.act(mood(Do::Open)); a.act(mood(Do::Go(Leaf::Ready))); rest(&mut a); a.frame(); let has = |a: &App, n: usize| a.hits.iter().any(|h| h.act == mood(Do::Ready(n))); assert!(!has(&a, 0) && has(&a, 1));
    a.act(Act::Shut); a.drop_side(1); a.act(mood(Do::Open)); a.act(mood(Do::Go(Leaf::Ready))); rest(&mut a); a.frame(); assert!(has(&a, 0));
}
#[test] fn with_one_mood_left_no_hour_rings() {
    let mut a = at_home(SIZES[1]); a.act(mood(Do::Ready(0))); let id = a.house.sides.all[1].id.clone(); a.set_times(vec![Begins { side: "first".into(), at: 420, days: 127 }, Begins { side: id, at: 1200, days: 127 }]); assert!(a.house.sides.next.is_some()); a.drop_side(1); assert!(a.house.sides.times.is_empty() && a.house.sides.next.is_none());
}
#[test] fn a_finger_throws_a_wheel_and_the_sheet_stays() {
    let mut a = at_home(SIZES[1]); a.fingers(true); a.act(mood(Do::Ready(0))); a.act(mood(Do::Open)); a.act(mood(Do::Time(None))); rest(&mut a); let h = a.hits.iter().find(|h| h.act == Act::Pane(Pane::Wheel(0))).expect("a wheel").c; a.down(h[0], h[1] - 30.0); for i in 1..=8 { a.moved(h[0], h[1] - 30.0 + i as f32 * 14.0); a.tick(1.0 / 60.0); } a.up(); for _ in 0..240 { a.tick(1.0 / 60.0); } let x = a.rolls[&Pane::Wheel(0)][0]; assert!(x < 18.0 * 38.0 && (x / 38.0).fract() == 0.0, "{x}"); assert!(matches!(a.over, Some(Over::Moods)));
    // at midnight there is nothing further up, and pulling there does not push the sheet away
    a.rolls.insert(Pane::Wheel(0), [0.0, 23.0 * 38.0]); a.frame(); a.down(h[0], h[1]); for i in 1..=12 { a.moved(h[0], h[1] + i as f32 * 16.0); a.tick(1.0 / 60.0); } a.up(); rest(&mut a); rest(&mut a); assert!(matches!(a.over, Some(Over::Moods))); assert_eq!(a.rolls[&Pane::Wheel(0)][0], 0.0);
}
#[test] fn two_cannot_begin_in_the_same_minute() { let mut a = at_home(SIZES[1]); a.act(mood(Do::Ready(0))); let id = a.house.sides.all[1].id.clone(); a.set_times(vec![Begins { side: "first".into(), at: 1200, days: 127 }]); a.act(mood(Do::Open)); a.act(mood(Do::Time(None))); a.act(mood(Do::Whose(1))); a.act(mood(Do::Days(96))); a.rolls.insert(Pane::Wheel(0), [20.0 * 38.0, 23.0 * 38.0]); a.act(mood(Do::Turn(1, 0))); rest(&mut a); a.act(mood(Do::Keep)); let mut v: Vec<_> = a.house.sides.times.iter().map(|t| (t.side.clone(), t.at, t.days)).collect(); v.sort(); let mut w = vec![("first".to_string(), 1200, 31), (id, 1200, 96)]; w.sort(); assert_eq!(v, w); }

// ---- with the server
#[test] fn it_is_made_there_and_worn_there_and_what_is_done_gets_to_the_one_it_was_done_to() {
    let (mut a, mut t) = two(SIZES[1]); assert_eq!((t.title("first").as_str(), a.house.sides.all[0].name.as_str()), ("day", "ปกติ")); let night = t.on.clone(); assert_eq!(t.title(&night), "night"); t.log.clear();
    // done to the one, and in the same breath the other is worn: it still gets to the one
    a.act(Act::Dress); says(&mut a, "title", "night 2"); a.act(Act::Done); a.act(mood(Do::Wear(0))); assert_eq!(title(&a), "day", "before any answer"); t.serve(&mut a); assert_eq!((t.on.as_str(), t.title("first").as_str(), t.title(&night).as_str()), ("first", "day", "night 2")); assert_eq!(title(&a), "day"); assert!(t.log.iter().filter(|l| l.1.ends_with("/edit")).all(|l| l.2["side"] == json!(night)));
    a.act(mood(Do::Wear(1))); t.serve(&mut a); assert_eq!(title(&a), "night 2");
}
#[test] fn however_often_one_presses_only_the_last_is_told() {
    let (mut a, mut t) = two(SIZES[1]); t.log.clear(); for k in [0, 1, 0, 1, 0, 1, 0] { a.act(mood(Do::Wear(k))); a.tick(0.01); } t.serve(&mut a); assert_eq!((t.on.as_str(), title(&a).as_str()), ("first", "day")); assert!(t.log.iter().filter(|l| l.1.ends_with("/wear")).count() <= 2, "{:?}", t.log.iter().map(|l| &l.1).collect::<Vec<_>>()); assert!(!a.house.sides.owed);
}
#[test] fn without_a_line_it_changes_here_and_is_told_later() {
    let (mut a, mut t) = two(SIZES[1]); a.act(mood(Do::Wear(0))); for _ in 0..3 { rest(&mut a); for c in mine(&mut a) { a.answer(c.0, 0, ""); } } assert_eq!(title(&a), "day"); assert!(a.house.sides.owed && a.notice.is_some()); let night = t.on.clone(); assert_ne!(night, "first");
    // the app is closed and opened again: it still has to be told
    let kept: House = serde_json::from_str(&a.saved()).expect("reads"); assert!(kept.account.as_ref().expect("theirs").sides.owed); for _ in 0..700 { a.tick(1.0 / 60.0); } t.serve(&mut a); assert_eq!(t.on, "first"); assert!(!a.house.sides.owed);
}
#[test] fn one_that_was_made_without_a_line_gets_there_with_everything_on_it() {
    let (mut a, mut t) = two(SIZES[1]); a.act(mood(Do::Ready(4))); a.act(Act::Dress); says(&mut a, "title", "made on a train"); a.act(Act::Done); for _ in 0..3 { rest(&mut a); for c in mine(&mut a) { a.answer(c.0, 0, ""); } } a.act(Act::Dress); says(&mut a, "title", "made in a tunnel"); a.act(Act::Done); for _ in 0..700 { a.tick(1.0 / 60.0); } t.serve(&mut a); assert_eq!(t.all.len(), 3); let id = a.side_on().to_string(); assert_eq!((t.on.clone(), t.title(&id)), (id, "made in a tunnel".to_string()));
}
#[test] fn the_clock_there_changes_it_here_too() {
    let (mut a, mut t) = two(SIZES[0]); t.me = json!({ "displayName": "Owl", "statusText": "up" }); t.turns(&mut a, "first"); assert_eq!(title(&a), "day", "with the word, before anything else is asked"); t.serve(&mut a); let night = a.house.sides.all[1].id.clone(); t.turns(&mut a, &night); t.serve(&mut a); assert_eq!((title(&a).as_str(), a.house.rooms[0].name.as_str(), a.house.rooms[0].line.as_str()), ("night", "Owl", "up"));
    // with hands on the page it waits, and what they do gets to the page they do it to
    a.act(Act::Dress); rest(&mut a); t.turns(&mut a, "first"); t.serve(&mut a); assert!(a.dressing()); assert_eq!(title(&a), "night"); says(&mut a, "title", "nearly done"); a.act(Act::Done); rest(&mut a); assert_eq!(title(&a), "day"); t.serve(&mut a); assert_eq!((t.title(&night).as_str(), t.title("first").as_str(), title(&a).as_str()), ("nearly done", "day", "day"));
}
#[test] fn an_answer_from_before_changes_nothing_back() {
    let (mut a, mut t) = two(SIZES[1]); a.ask_sides(); let old = mine(&mut a); let was = t.sides(); a.act(mood(Do::Wear(0))); t.serve(&mut a); assert_eq!(title(&a), "day"); for c in old { a.answer(c.0, 200, &was.to_string()); } rest(&mut a); assert_eq!(title(&a), "day"); t.serve(&mut a); assert_eq!(title(&a), "day");
    // and the first screen, asked for before the press and answered after it
    a.heard_profile(json!({ "side": t.all[1].0, "theme": { "era": t.all[1].3 } })); assert_eq!(title(&a), "day"); t.serve(&mut a); assert_eq!(title(&a), "day");
}
#[test] fn who_one_is_goes_with_it() {
    let (mut a, mut t) = two(SIZES[0]); a.act(Act::Desk(super::super::account::Do::Open(super::super::account::Desk::Me))); shell(&mut a); rest(&mut a); assert!(a.spoken().iter().any(|s| s.words.contains("เฉพาะในอารมณ์")), "it is said which one that is"); a.texts.insert("a-line", "cannot sleep".into()); a.act(Act::Desk(super::super::account::Do::Send)); a.act(Act::Shut); a.act(mood(Do::Wear(0))); t.serve(&mut a); assert_eq!(a.house.rooms[0].line, ""); assert_eq!(t.me["statusText"], Value::Null); a.act(mood(Do::Wear(1))); t.serve(&mut a); assert_eq!((a.house.rooms[0].line.as_str(), &t.me["statusText"]), ("cannot sleep", &json!("cannot sleep")));
}
#[test] fn times_are_told_and_a_refusal_is_said() {
    let (mut a, mut t) = two(SIZES[1]); a.zone("Asia/Bangkok"); a.act(mood(Do::Open)); a.act(mood(Do::Go(Leaf::Times))); rest(&mut a); press(&mut a, mood(Do::Both)); t.serve(&mut a); let night = t.all[1].0.clone(); assert_eq!(t.times, json!([{ "side": "first", "at": 420, "days": [1, 2, 3, 4, 5, 6, 7] }, { "side": night, "at": 1200, "days": [1, 2, 3, 4, 5, 6, 7] }])); assert!(!a.house.sides.late); assert!(t.log.iter().any(|l| l.1.ends_with("/times") && l.2["zone"] == json!("Asia/Bangkok") && l.2["off"] == json!(TZ))); a.set_times(vec![]); let c = mine(&mut a); a.answer(c[0].0, 400, r#"{"error":{"code":"invalid"}}"#); assert!(a.notice.is_some()); t.serve(&mut a); assert_eq!(a.house.sides.times.len(), 2, "as it is there");
}
#[test] fn who_looks_at_somebody_sees_every_one_of_their_moods() {
    let mut a = inside(); let v = who(&a, "01a-vex"); const VEX: &str = "01a1e6a6-ccb5-7e89-b046-be9c78cb5c82"; a.house.rooms[v].id = VEX.into(); let of = |a: &mut App| calls(&a.asks()).into_iter().filter(|c| c.2.starts_with("/api/profiles/by-ids")).map(|c| c.0).collect::<Vec<_>>(); let is = |year: &str| json!({ "profiles": [{ "user": person(VEX, "Vex"), "profile": { "theme": { "era": { "v": 1, "id": year } } } }] }).to_string(); let turns = |a: &mut App| say(a, "USER_UPDATE", person(VEX, "Vex"));
    a.show(Place::Page(v)); for id in of(&mut a) { a.answer(id, 200, &is("2014")); } rest(&mut a); of(&mut a); let year = |a: &App| a.house.rooms[v].era.as_ref().map(|e| e.id.clone()).unwrap_or_default();
    // one after the other, quicker than anybody could answer: the last one is what is seen, and it did not take a question for each
    turns(&mut a); let mut n = 0; for k in 0..240 { if k % 12 == 0 && k < 100 { turns(&mut a); } a.tick(1.0 / 60.0); for id in of(&mut a) { n += 1; a.answer(id, 200, &is(if k < 100 { "2009" } else { "2008" })); } } assert_eq!(year(&a), "2008"); assert!((2..=5).contains(&n), "{n}");
    // whoever is not looked at is asked for once in a while, and is not forgotten
    a.show(Place::Feed); rest(&mut a); of(&mut a); for _ in 0..5 { turns(&mut a); a.tick(0.01); } assert!(of(&mut a).is_empty()); let mut n = 0; for _ in 0..60 * 17 { a.tick(1.0 / 60.0); for id in of(&mut a) { n += 1; a.answer(id, 200, &is("2016")); } } assert_eq!((n, year(&a).as_str()), (1, "2016"));
}
#[test] fn two_machines_in_two_places_do_not_argue() {
    let (mut a, mut t) = two(SIZES[1]); a.zone("Asia/Bangkok"); a.set_times(vec![Begins { side: "first".into(), at: 420, days: 127 }]); t.serve(&mut a); t.log.clear();
    // the other one said it is in Berlin: that is so until this one is somewhere else, or opened again
    for _ in 0..3 { say(&mut a, "SIDES", json!({ "rev": t.rev })); t.serve(&mut a); } assert!(t.log.iter().filter(|l| l.1.ends_with("/zone")).count() == 0, "{:?}", t.log); a.zone("Asia/Tokyo"); a.clock(a.now(), 540); a.ask_sides(); t.serve(&mut a); for _ in 0..3 { a.ask_sides(); t.serve(&mut a); } assert_eq!(t.log.iter().filter(|l| l.1.ends_with("/zone")).map(|l| l.2.clone()).collect::<Vec<_>>(), [json!({ "zone": "Asia/Tokyo", "off": 540 })]);
}
#[test] fn what_was_made_before_signing_up_comes_along() {
    let mut a = at_home(SIZES[1]); says(&mut a, "title", "day"); a.act(mood(Do::Ready(0))); says(&mut a, "title", "sunny"); a.set_times(vec![Begins { side: "first".into(), at: 420, days: 127 }]); a.asks(); a.move_in_as("01a-me"); a.clock(MS, TZ); let mut t = There::new(&Page::default()); t.all[0].3 = Value::Null; assert!(mine(&mut a).is_empty(), "not before it is known what is there"); a.heard_profile(json!({ "side": "first", "theme": {} })); t.serve(&mut a);
    // the one they had on is the one everybody has to begin with, and the other is a second one there
    assert_eq!((t.all.len(), t.title("first").as_str(), t.on.as_str(), title(&a).as_str()), (2, "sunny", "first", "sunny")); let other = t.all[1].0.clone(); assert_eq!((t.title(&other).as_str(), t.all[1].2.as_str(), t.all[0].2.as_str()), ("day", "🙂", "☀️")); assert_eq!(t.times[0]["side"], json!(other)); assert!(a.net.aside.as_ref().is_some_and(|h| h.sides.all.len() == 2), "and the sample has its own");
    // somebody who has a page there already keeps theirs, and only theirs
    let mut a = at_home(SIZES[1]); a.act(mood(Do::Ready(0))); a.move_in_as("01a-me"); a.heard_profile(json!({ "side": "first", "theme": { "era": { "v": 1, "id": "2001" } } })); assert!(!a.several()); assert_eq!(year(&a), "2001");
}
#[test] fn a_server_that_does_not_know_them_is_not_asked() { let mut a = inside(); a.show(Place::Page(0)); rest(&mut a); a.frame(); assert!(spot(&a, mood(Do::Open)).is_none()); a.heard_profile(json!({ "side": "first", "theme": {} })); rest(&mut a); a.frame(); assert!(spot(&a, mood(Do::Open)).is_some()); }

// ---- how it looks
#[test] fn all_of_it_can_be_reached_and_left_in_every_window() {
    for size in SIZES { for lang in ["th", "en"] {
        let mut a = at_home(size); a.manner(lang, true); rest(&mut a); let why = format!("{size:?} {lang}"); a.act(mood(Do::Open)); rest(&mut a); assert!(spot(&a, mood(Do::Ready(0))).is_some(), "{why}"); let all: Vec<usize> = (0..8).collect(); for n in &all { press_in(&mut a, mood(Do::Ready(*n)), Pane::Moods(2)); assert_eq!(a.house.sides.all.len(), n + 2, "{why}"); if *n < 7 { press_in(&mut a, mood(Do::Go(Leaf::Ready)), Pane::Moods(0)); } }
        a.act(mood(Do::Go(Leaf::Times))); rest(&mut a); a.act(mood(Do::Both)); for l in [Leaf::Now, Leaf::Ready, Leaf::Times, Leaf::Time, Leaf::One] { if l == Leaf::Time { a.act(mood(Do::Time(Some(0)))); } else { a.act(mood(Do::Go(l))); } rest(&mut a); a.frame(); assert!(spot(&a, Act::Shut).is_some(), "{why} {l:?}"); for s in a.spoken() { let [x, _, w, _] = s.at; assert!(x > -400.0 && w > 0.0, "{why} {l:?}: {s:?}"); } for h in a.hits.iter().filter(|h| matches!(h.act, Act::Mood(_))) { assert!(h.c[1] - h.half[1] >= -1.0 && h.c[1] + h.half[1] <= size.1 + 1.0, "{why} {l:?}: {:?} is outside at {:?}", h.act, h.c); } }
        for d in [Do::Keep, Do::Away] { a.act(mood(Do::Time(Some(0)))); rest(&mut a); press(&mut a, mood(d)); } a.act(Act::Shut); rest(&mut a); a.frame(); assert!(a.over.is_none());
    } }
}
/// Pressed after it was pushed along the row it is in.
fn press_in(a: &mut App, act: Act, row: Pane) { rest(a); a.frame(); for k in 0..14 { if spot(a, act).is_some() { break; } let end = a.rolls.get(&row).map_or(0.0, |r| r[1]); a.rolls.insert(row, [(k as f32 * 130.0).min(end), end]); a.frame(); if spot(a, act).is_none() { let end = a.rolls.get(&Pane::Over).map_or(0.0, |r| r[1]); a.rolls.insert(Pane::Over, [end * (k % 3) as f32 / 2.0, end]); a.frame(); } } press(a, act); }
#[test] fn each_card_is_a_picture_of_its_page() {
    let mut a = at_home(SIZES[1]); says(&mut a, "title", "ของเช้านี้"); a.act(mood(Do::Ready(0))); a.act(mood(Do::Open)); rest(&mut a); a.frame(); let mut seen = std::collections::BTreeMap::new(); for _ in 0..40 { for (i, s) in a.stills(|_| true) { seen.insert(i as usize, s.items.len()); } a.frame(); } assert!(seen.contains_key(&sides::DOOR) && seen.contains_key(&0), "{seen:?}"); assert_eq!((year(&a).as_str(), title(&a).as_str()), ("2008", ""), "and looking at one puts nothing on");
    a.act(mood(Do::Go(Leaf::Ready))); a.frame(); for _ in 0..40 { for (i, _) in a.stills(|_| true) { seen.insert(i as usize, 1); } a.frame(); } assert!(seen.contains_key(&(sides::READY + 1)) && !seen.contains_key(&sides::READY), "{seen:?}"); assert_eq!(year(&a), "2008");
}
