//! Dressing your page: what hands do is what an AI would send, and the server, the other machine and the next time the app opens agree about it.
use super::*;
use super::dress::{Corner, Do, Tray};
use warren_page::{Kind, Op, Page};

/// The server's side of a page, as docs/api.md says it: the same crate, a number that goes up, the versions before and after, and every press only once.
struct There { page: Page, rev: i64, was: Vec<Page>, next: Vec<Page>, sent: Vec<Value>, ids: Vec<(String, Value)> }
impl There {
    fn new(p: &Page) -> There { There { page: p.clone(), rev: 1, was: vec![], next: vec![], sent: vec![], ids: vec![] } }
    fn ai(&mut self, ops: Value) { let e = warren_page::edit_json(&self.page.json(), &ops.to_string()); assert!(e.wrong.is_empty(), "{:?}", e.wrong); self.is_now(e.doc); }
    fn is_now(&mut self, p: Page) { let mut p = p; p.after(&self.page); self.was.push(std::mem::replace(&mut self.page, p)); self.next.clear(); self.rev += 1; }
    fn say(&self) -> Value { json!({ "page": self.page, "rev": self.rev, "undo": self.was.len(), "redo": self.next.len(), "made": { "who": "ai", "via": "somebody", "at": 0 }, "done": [], "wrong": [] }) }
    /// "เสร็จ", and hands on again at once; then everything that was asked about the page is answered, until nothing is.
    fn serve(&mut self, a: &mut App) { if a.dressing() { a.page_done(); a.try_it(); } self.answer(a); }
    /// Only answers.
    fn answer(&mut self, a: &mut App) { for _ in 0..60 {
        rest(a); let c: Vec<_> = calls(&a.asks()).into_iter().filter(|c| c.2.starts_with("/api/me/page")).collect(); if c.is_empty() { return; }
        for (id, how, path, body) in c { let (status, v) = self.one(&how, &path, body); a.answer(id, status, &v.to_string()); }
    } panic!("the app never stops asking"); }
    /// One request, answered as the server would.
    fn one(&mut self, how: &str, path: &str, body: Value) -> (u32, Value) {
        if let Some(n) = path.strip_prefix("/api/me/page?back=") { let n: usize = n.parse().expect("a number"); return match self.was.len().checked_sub(n) { Some(k) => (200, json!({ "page": self.was[k], "back": n, "undo": k })), None => (404, json!({})) }; }
        if how == "GET" { return (200, self.say()); } let name = body["id"].as_str().filter(|i| (8..=64).contains(&i.len())).expect("every press has a name").to_string(); assert!(body["base"].is_i64(), "and says what it was built on: {body}");
        if let Some((_, was)) = self.ids.iter().find(|i| i.0 == name) { return if *was == body { (200, self.say()) } else { (400, json!({ "error": { "code": "id_used" } })) }; }
        if body["base"] != json!(self.rev) { let mut v = self.say(); v["error"] = json!({ "code": "page_moved" }); return (409, v); } self.ids.push((name, body.clone()));
        match path {
            "/api/me/page/undo" => if let Some(mut p) = self.was.pop() { p.after(&self.page); self.next.push(std::mem::replace(&mut self.page, p)); self.rev += 1; }, "/api/me/page/redo" => if let Some(mut p) = self.next.pop() { p.after(&self.page); self.was.push(std::mem::replace(&mut self.page, p)); self.rev += 1; },
            "/api/me/page" => { self.is_now(Page::read(&body["page"], false).0); self.sent.push(body); } "/api/me/page/edit" => { self.ai(body["ops"].clone()); self.sent.push(body); } _ => panic!("{path}"),
        } (200, self.say())
    }
}
/// Signed in, wearing `year` and nothing else, hands on.
fn dressed(year: &str, w: f32, h: f32) -> (App, There) {
    let mut a = inside(); a.resize(w, h, 1.0, [0.0; 2]); a.house.rooms[0].era = Some(Page { id: year.into(), ..Page::default() }); let t = There::new(&mine(&a)); a.web.rev += 1; a.show(Place::Page(0)); rest(&mut a); a.act(Act::Dress); shell(&mut a); let mut t = t; t.serve(&mut a); assert!(a.dressing() && a.worn(0).is_some()); (a, t)
}
fn mine(a: &App) -> Page { a.house.rooms[0].era.clone().expect("a page") }
fn does(a: &mut App, d: Do) { a.act(Act::Dressing(d)); rest(a); }
fn at(a: &App, id: &str) -> [f32; 2] { a.where_is_it(id).unwrap_or_else(|| panic!("{id} is not on the page")) }
/// The first thing with the place it has on the page that is seen.
fn here(a: &App) -> warren_page::Thing { let e = mine(a); let t = e.things[0].clone(); if !a.small() { return t; } let p = t.on_phone(&e.id).cloned().expect("put there on the phone"); warren_page::Thing { on: p.on, x: p.x, y: p.y, w: p.w, r: p.r, ..t } }
/// A step back or forth; the ones before what everybody sees are the server's, so it is asked.
fn step(a: &mut App, t: &mut There, d: Do) { does(a, d); t.answer(a); }
/// All of it but how it is counted.
fn look(p: &Page) -> Value { let mut v = serde_json::to_value(p).expect("a page"); if let Some(m) = v.as_object_mut() { m.remove("v"); m.remove("named"); } v }
fn same(a: &App, t: &There, why: &str) { assert_eq!(look(&mine(a)), look(&t.page), "{why}"); }

#[test] fn what_hands_do_is_what_an_ai_would_send() { for (year, _) in eras() { hands_and_ai(year); } }
pub(super) fn hands_and_ai(year: &str) {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let (mut a, mut t) = dressed(year, w, h); let why = format!("{year} at {w}");
        // a sticker is put on, dragged, made larger and turned by its corner, and put behind
        does(&mut a, Do::Open(Tray::Stickers)); does(&mut a, Do::Sticker(0)); let id = mine(&a).things[0].id.clone(); let p = at(&a, &id); drag(&mut a, p, [p[0] - 60.0, p[1] + 48.0]); let q = at(&a, &id);
        // (the edge can be near, and two thirds of it stay on the page)
        let edge = { let t = here(&a); crate::settle::loose(&t, ([0.0; 2], t.w, t.r), true).half[0] / 3.0 }; let to = (p[0] - 60.0).max(edge); assert!((q[0] - to).abs() < 2.0 && (q[1] - p[1] - 48.0).abs() < 2.0, "{why}: it goes where the hand goes, {p:?} {q:?}");
        let before = here(&a); let c = spot(&a, Act::Dressing(Do::Corner(Corner::Turn))).unwrap_or_else(|| panic!("{why}: a corner to turn it by")); let far = |k: f32, r: f32| { let d = [c[0] - q[0], c[1] - q[1]]; [q[0] + (d[0] * r.cos() - d[1] * r.sin()) * k, q[1] + (d[0] * r.sin() + d[1] * r.cos()) * k] }; drag(&mut a, c, far(1.3, 0.4)); let after = here(&a);
        assert!((after.w / before.w - 1.3).abs() < 0.06, "{why}: {} {}", before.w, after.w); assert!((after.r - before.r - 0.4).abs() < 0.08, "{why}: {} {}", before.r, after.r); does(&mut a, Do::Corner(Corner::Layer));
        // the first thing on the page goes aside: a mouse takes it at once, a finger holds it first
        let part = a.worn(0).expect("a year").parts.iter().find(|p| p.id == "headline").expect("a headline").id.clone(); a.key("escape"); a.web.down.insert(0, 0.0); rest(&mut a); assert!(a.dressing() && a.picked().is_none()); let mid = at(&a, &part); let p = (0..60).map(|k| [mid[0] + ((k % 12) as f32 - 6.0) * 9.0, mid[1] + ((k / 12) as f32 - 2.0) * 9.0]).chain([mid]).filter(|p| a.meant_at(*p).as_deref() == Some(part.as_str())).min_by(|a, b| (a[0] - mid[0]).hypot(a[1] - mid[1]).total_cmp(&(b[0] - mid[0]).hypot(b[1] - mid[1]))).unwrap_or_else(|| panic!("{why}: nowhere to take the headline"));
        if w < 600.0 { a.down(p[0], p[1]); for _ in 0..40 { a.tick(1.0 / 60.0); } a.moved(p[0] + 9.0, p[1] + 20.0); a.moved(p[0] + 14.0, p[1] + 40.0); a.up(); rest(&mut a); } else { drag(&mut a, p, [p[0] + 40.0, p[1] + 70.0]); } let e = mine(&a); assert_eq!((e.moved.contains_key(&part), e.phone.contains_key(&part)), (w > 600.0, w < 600.0), "{why}: {part} was moved, and only there");
        t.serve(&mut a); same(&a, &t, &why); assert!(!t.sent.is_empty() && t.sent.iter().all(|b| b["ops"].as_array().is_some_and(|o| !o.is_empty())), "{why}: as operations, not as a whole page");
    }
}
#[test] fn every_step_goes_back_and_forth() {
    let (mut a, mut t) = dressed("2007", 1470.0, 849.0); let mut pages = vec![mine(&a)]; for k in 0..4 { does(&mut a, Do::Sticker(k)); pages.push(mine(&a)); } does(&mut a, Do::Corner(Corner::Off)); pages.push(mine(&a)); assert_eq!(mine(&a).things.len(), 3);
    for n in (0..5).rev() { does(&mut a, Do::Undo); assert_eq!(look(&mine(&a)), look(&pages[n]), "back to {n}"); } for n in 1..=5 { does(&mut a, Do::Redo); assert_eq!(look(&mine(&a)), look(&pages[n]), "on to {n}"); } t.serve(&mut a); same(&a, &t, "after all that");
}
#[test] fn words_are_written_where_they_stand_and_empty_ones_do_not_stay() {
    let (mut a, mut t) = dressed("2001", 1470.0, 849.0); let asks = { a.act(Act::Dressing(Do::Words)); shell(&mut a) }; assert!(asks.contains(&Ask::Focus)); assert_eq!(a.field().map(|f| (f.id, f.text)), Some(("word".into(), String::new()))); a.typed("คืนนี้ไปไหน", false); rest(&mut a); a.typed("คืนนี้ไปไหน", true); shell(&mut a); rest(&mut a); let p = mine(&a); assert_eq!((p.things.len(), p.things[0].kind, p.things[0].text.as_str()), (1, Kind::Words, "คืนนี้ไปไหน")); t.serve(&mut a); same(&a, &t, "words");
    a.act(Act::Dressing(Do::Words)); shell(&mut a); rest(&mut a); a.key("escape"); rest(&mut a); assert_eq!(mine(&a).things.len(), 1, "nothing was written"); t.serve(&mut a); same(&a, &t, "nothing");
}
#[test] fn an_ai_dresses_the_page_while_somebody_holds_something() {
    let (mut a, mut t) = dressed("2009", 1470.0, 849.0); does(&mut a, Do::Sticker(1)); t.serve(&mut a); let id = mine(&a).things[0].id.clone(); let p = at(&a, &id);
    a.down(p[0], p[1]); a.moved(p[0] + 30.0, p[1] + 10.0); a.moved(p[0] + 80.0, p[1] + 30.0); a.tick(0.02);
    t.ai(json!([{ "do": "say", "slot": "title", "text": "ฝีมือ AI" }, { "do": "add", "thing": { "kind": "sticker", "of": warren_page::stickers()[0].id, "on": "about" } }])); say(&mut a, "USER_UPDATE", { let mut m = person("01a-me", "Me"); m["page"] = json!(t.rev); m }); for (id, _, path, _) in calls(&a.asks()) { if path == "/api/me/page" { a.answer(id, 200, &t.say().to_string()); } }
    let now = mine(&a); assert_eq!((now.words.get("title").map(String::as_str), now.things.len()), (Some("ฝีมือ AI"), 2), "it is there at once"); assert!(a.press.is_some_and(|p| p.mode == Drag::Hand), "and nothing fell out of the hand"); a.moved(p[0] + 100.0, p[1] + 40.0); a.up(); rest(&mut a); let q = at(&a, &id); assert!((q[0] - p[0] - 100.0).abs() < 2.0 && (q[1] - p[1] - 40.0).abs() < 2.0, "{p:?} {q:?}");
    t.serve(&mut a); same(&a, &t, "both of them"); step(&mut a, &mut t, Do::Undo); step(&mut a, &mut t, Do::Undo); assert!(mine(&a).words.is_empty() && mine(&a).things.len() == 1, "what the AI did can be taken back too"); t.serve(&mut a); same(&a, &t, "and that is so everywhere");
}
#[test] fn two_that_change_the_page_at_once_both_get_their_way() {
    let (mut a, mut t) = dressed("2014", 1470.0, 849.0); t.ai(json!([{ "do": "say", "slot": "quote", "text": "from the other one" }])); does(&mut a, Do::Sticker(0)); t.serve(&mut a); same(&a, &t, "409"); let p = mine(&a); assert_eq!((p.words["quote"].as_str(), p.things.len()), ("from the other one", 1));
}
#[test] fn nothing_is_lost_without_a_line() {
    let (mut a, mut t) = dressed("1998", 1470.0, 849.0); does(&mut a, Do::Sticker(2)); a.act(Act::Done); let mut n = 0; let mut heard = None; for _ in 0..3 { rest(&mut a); for c in calls(&a.asks()) { if c.2.starts_with("/api/me/page") { n += 1; if heard.is_none() { t.one(&c.1, &c.2, c.3.clone()); /* it arrived, and the answer did not */ heard = Some(c.3); } a.answer(c.0, 0, ""); } } } assert_eq!(n, 1, "it does not try every second"); assert!(a.notice.is_some()); a.act(Act::Dress); does(&mut a, Do::Sticker(3)); a.act(Act::Done); let kept: House = serde_json::from_str(&a.saved()).expect("reads"); let p = mine(&a);
    // closed, and opened again where there is a line
    let mut a = App::new(kept); a.resize(1470.0, 849.0, 1.0, [0.0; 2]); a.clock(MS, 420); rest(&mut a); assert_eq!(look(&mine(&a)), look(&p)); let c = calls(&a.asks()).into_iter().find(|c| c.2 == "/api/me/page/edit").expect("it is sent again"); assert_eq!(Some(&c.3), heard.as_ref(), "word for word the same"); let (s, v) = t.one(&c.1, &c.2, c.3); a.answer(c.0, s, &v.to_string()); t.serve(&mut a); same(&a, &t, "all of it"); assert_eq!(t.page.things.len(), 2, "each of them once"); assert!(a.owed().is_none());
}
#[test] fn an_older_server_gets_the_page_the_older_way() {
    let mut a = inside(); a.house.rooms[0].era = Some(Page { id: "2007".into(), ..Page::default() }); a.show(Place::Page(0)); a.act(Act::Dress); rest(&mut a); let none = |a: &mut App| { let c = calls(&a.asks()); for c in &c { if c.2.starts_with("/api/me/page") { a.answer(c.0, 404, "{}"); } } c }; none(&mut a); does(&mut a, Do::Sticker(0)); assert!(!none(&mut a).iter().any(|c| c.1 == "PATCH"), "tried"); a.act(Act::Done); let c = none(&mut a).into_iter().find(|c| c.1 == "PATCH").expect("the whole page, as before"); assert_eq!((c.2.as_str(), &c.3["theme"]["era"]["id"], c.3["theme"]["era"]["things"].as_array().map(Vec::len)), ("/api/me/profile", &json!("2007"), Some(1)));
    a.answer(c.0, 200, "{}"); a.act(Act::Dress); does(&mut a, Do::Sticker(1)); a.act(Act::Done); let c = none(&mut a); assert!(c.iter().any(|c| c.1 == "PATCH") && !c.iter().any(|c| c.2.starts_with("/api/me/page")), "it is not asked again");
}
#[test] fn a_step_back_only_the_server_remembers() {
    let (mut a, mut t) = dressed("2001", 1470.0, 849.0); assert!(!a.can_undo()); a.act(Act::Done); t.ai(json!([{ "do": "say", "slot": "city", "text": "ดวงจันทร์" }])); let mut b = { let mut b = inside(); b.house.rooms[0].era = Some(t.page.clone()); b.show(Place::Page(0)); b.act(Act::Dress); b }; t.serve(&mut b); assert!(b.can_undo()); step(&mut b, &mut t, Do::Undo); assert!(mine(&b).words.is_empty()); assert!(!b.can_undo() && b.can_redo()); assert!(!t.page.words.is_empty(), "only looked at"); does(&mut b, Do::Redo); assert_eq!(mine(&b).words["city"], "ดวงจันทร์"); same(&b, &t, "as it is");
    // there and back again is nothing to tell anybody; back, and done, is
    let n = t.sent.len(); t.serve(&mut b); assert_eq!(t.sent.len(), n); assert!(b.notice.is_none()); step(&mut b, &mut t, Do::Undo); t.serve(&mut b); assert_eq!(t.sent.len(), n + 1); assert!(t.page.words.is_empty()); same(&b, &t, "and so for everybody");
}
#[test] fn a_page_says_nothing_about_somebody_who_wrote_nothing() {
    // these are nobody's: greetings, a poem, a poll, a joke. Everything else a year says for its first owner is about them
    let free = ["hello", "poemname", "poem", "poll", "p1", "p2", "p3", "glitter", "post", "post2", "quote", "n-max", "n-mew", "n-dylan", "badge1", "badge2", "badge3", "badge4", "badge5", "badge6"]; let mut a = inside(); a.house.rooms[0].name = "น้ำฝน".into();
    for (year, _) in eras() { for b in [board::of(year), board::small(year)].into_iter().flatten() { a.house.rooms[0].era = Some(Page { id: year.into(), ..Page::default() }); assert!(a.unwritten(0, "title").contains("น้ำฝน"), "{year}: the page is called by their name"); for w in b.words.iter().filter(|w| !w.id.starts_with('@') && !free.contains(&w.id.as_str())) { assert_ne!(a.unwritten(0, &w.id), w.text, "{year} {}: that is about somebody else", w.id); assert!(!a.unwritten(0, &w.id).contains('{')); } } }
    // renamed, and the page follows
    a.house.rooms[0].name = "ฝน".into(); assert!(a.unwritten(0, "title").starts_with("ฝน") && !a.unwritten(0, "title").contains("น้ำ")); let a = mac(); assert_eq!(a.unwritten(who(&a, "raven"), "title"), "Raven's Midnight Garden", "in the sample house she wrote it herself");
}
#[test] fn the_words_the_app_put_in_their_mouth_are_taken_off_again() {
    let old = json!({ "id": "2014", "words": { "title": "hello", "city": "ที่ไหนสักแห่ง", "age": "ไม่บอก", "wants": "แมว" } }); let p = Page::read(&old, false).0; assert_eq!(p.words.keys().collect::<Vec<_>>(), ["wants"]); let (text, wrong) = warren_page::check(&old.to_string(), ""); assert!(wrong.is_empty() && !text.contains("hello"), "an older app may go on sending them");
    let two = json!({ "id": "2014", "words": { "title": "hello", "about": "mine" } }); assert_eq!(Page::read(&two, false).0.words.len(), 2, "anybody may call their page hello");
}
#[test] fn two_new_things_with_the_same_name_stay_two() {
    // both machines call their next sticker t1; this one goes on moving its own
    let (mut a, mut t) = dressed("2007", 1470.0, 849.0); t.ai(json!([{ "do": "add", "thing": { "id": "t1", "kind": "words", "text": "from the other one", "x": 300, "y": 300 } }])); does(&mut a, Do::Sticker(0)); assert_eq!(mine(&a).things[0].id, "t1"); let p = at(&a, "t1"); drag(&mut a, p, [p[0] + 50.0, p[1] + 20.0]); t.serve(&mut a); same(&a, &t, "both");
    let e = mine(&a); assert_eq!(e.things.iter().map(|t| (t.id.as_str(), t.kind)).collect::<Vec<_>>(), [("t1", Kind::Words), ("t2", Kind::Sticker)]); assert_eq!((e.things[0].x, a.picked().map(|p| p.id)), (300.0, Some("t2".into())), "theirs stays where it was, and ours is still in the hand"); let q = at(&a, "t2"); assert!((q[0] - p[0] - 50.0).abs() < 2.0, "{p:?} {q:?}");
}
#[test] fn arrow_keys_do_not_send_a_hundred_steps() {
    let (mut a, mut t) = dressed("2007", 1470.0, 849.0); does(&mut a, Do::Sticker(0)); t.serve(&mut a); let n = t.sent.len(); for _ in 0..30 { a.key("right"); } t.serve(&mut a); assert!(t.sent.len() - n <= 2, "{}", t.sent.len() - n); same(&a, &t, "thirty points to the right");
}
#[test] fn a_page_from_a_newer_app_can_be_dressed_here_and_loses_nothing() {
    let (mut a, mut t) = dressed("2007", 1470.0, 849.0); let newer = json!({ "v": 3, "id": "2007", "words": {}, "photos": {}, "hue": 0, "weather": "rain", "things": [{ "id": "t1", "kind": "video", "video": "x", "x": 300, "y": 300, "w": 200 }] }); t.is_now(Page::read(&newer, false).0); a.act(Act::Dressing(Do::Sticker(0))); t.serve(&mut a); rest(&mut a); let v = serde_json::to_value(&t.page).expect("a page"); assert_eq!((&v["v"], &v["weather"], &v["things"][0]["kind"], v["things"].as_array().map(Vec::len)), (&json!(3), &json!("rain"), &json!("video"), Some(2))); same(&a, &t, "here too");
    a.house.rooms[0].era = Some(Page::read(&json!({ "v": 9, "id": "2031", "words": {} }), false).0); a.web.rev += 1; rest(&mut a); assert!(a.worn(0).is_some(), "a year that is not here yet is shown as the nearest one");
}
#[test] fn all_of_it_can_be_heard_and_pressed_by_whoever_does_not_see_it() {
    for (year, w, h) in eras().iter().flat_map(|e| [(e.0, 1470.0, 849.0), (e.0, 402.0, 874.0)]) {
        let (mut a, _) = dressed(year, w, h); a.fingers(w < 600.0); does(&mut a, Do::Sticker(0)); a.act(Act::Dressing(Do::Words)); shell(&mut a); a.typed("ฉันเอง", true); shell(&mut a); rest(&mut a); a.key("escape"); let mut heard: Vec<String> = vec![];
        for t in [Tray::None, Tray::Years, Tray::Stickers, Tray::Link, Tray::Song] { if t != Tray::None { does(&mut a, Do::Open(t)); } a.boards(); let said = a.spoken();
            for s in &said { assert_ne!(s.words, "ปุ่ม", "{year} {w} {t:?}: {} {:?} has no name", s.id, s.at); if s.kind == "button" { heard.push(s.words.clone()); } }
            assert!(said.iter().any(|s| s.words == "เสร็จ"), "{year} {w} {t:?}"); }
        for name in ["สติกเกอร์", "ข้อความ", "ลิงก์", "ปี", "ย้อน", "ข้อความ ฉันเอง"] { assert!(heard.iter().any(|h| h == name), "{year} {w}: {name} in {heard:?}"); }
        // a thing of the page pressed by its name is in the hand, and says so; so do its corners
        does(&mut a, Do::Open(Tray::Song)); a.boards(); let s = a.spoken().into_iter().find(|s| s.words.starts_with("สติกเกอร์ ") && s.id.contains("Take")).unwrap_or_else(|| panic!("{year} {w}: the sticker")); tap(&mut a, s.at[0] + s.at[2] / 2.0, s.at[1] + s.at[3] / 2.0); a.boards(); let said = a.spoken();
        assert!(said.iter().any(|x| x.id == s.id && x.on), "{year} {w}: {} is held", s.words); assert!(said.iter().any(|s| s.words == "เอาออก") && said.iter().any(|s| s.words == "ลากเพื่อย่อ ขยาย หรือหมุน"), "{year} {w}: its corners");
    }
}
#[test] fn the_way_in_is_in_sight_and_nothing_stays_open_over_it() {
    for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] { let mut a = open(sample(), w, h); a.show(Place::Page(0)); a.cover.set(0.0); rest(&mut a); assert!(spot(&a, Act::Dress).is_some(), "{w}: said on your page"); a.act(Act::Plus); rest(&mut a); assert!(a.over.is_some()); a.act(Act::Dress); rest(&mut a); assert!(a.over.is_none() && a.dressing(), "{w}: the menu is gone"); }
}
/// Closed and opened again: only what is on the disk is left.
fn opened_again(a: &App) -> App { let mut b = App::new(serde_json::from_str(&a.saved()).expect("reads")); b.resize(1470.0, 849.0, 1.0, [0.0; 2]); b.clock(MS, 420); b }
#[test] fn what_was_written_is_kept_however_the_app_is_closed() {
    // two texts, Return after each: on the way within two seconds, with nobody pressing done
    let (mut a, mut t) = dressed("2001", 1470.0, 849.0); let write = |a: &mut App, slot: &str, text: &str, done: bool| { a.start_words(slot.into()); shell(a); a.typed(text, done); shell(a).contains(&Ask::Save) };
    assert!(write(&mut a, "city", "เชียงใหม่", true) && a.tried().is_some() && a.owed().is_none(), "on the disk at once, and nowhere else"); a.act(Act::Done); assert!(a.owed().is_some()); for _ in 0..60 { a.tick(1.0 / 60.0); } let c = calls(&a.asks()); assert_eq!(c.iter().filter(|c| c.2 == "/api/me/page/edit").count(), 1, "within a second"); for c in c { let (s, v) = t.one(&c.1, &c.2, c.3); a.answer(c.0, s, &v.to_string()); } a.act(Act::Dress); shell(&mut a); write(&mut a, "age", "19", true); t.serve(&mut a); assert_eq!((t.page.words["city"].as_str(), t.page.words["age"].as_str()), ("เชียงใหม่", "19")); assert!(a.dressing(), "and hands are still on it");
    // closed with hands on it, and something half typed: it is there the next time they dress, and nobody saw it meanwhile
    write(&mut a, "wants", "แมว", true); a.asks(); assert!(write(&mut a, "pager", "ทักมาเล", false), "every letter"); let p = mine(&a); let n = t.sent.len(); let mut b = opened_again(&a); t.answer(&mut b); assert_eq!(look(&mine(&b)), look(&t.page), "the page is what everybody sees"); assert_eq!(t.sent.len(), n);
    b.show(Place::Page(0)); b.act(Act::Dress); shell(&mut b); assert_eq!(look(&mine(&b)), look(&p)); t.serve(&mut b); same(&b, &t, "all of it got there"); assert_eq!((t.page.words["wants"].as_str(), t.page.words["pager"].as_str()), ("แมว", "ทักมาเล")); assert_eq!(t.sent.len(), n + 1);
    // it had got there and only the answer was missing: the same name, so it is not done twice
    does(&mut b, Do::Open(Tray::Stickers)); b.show(Place::Page(0)); b.act(Act::Dress); does(&mut b, Do::Sticker(1)); b.act(Act::Done); rest(&mut b); let c = calls(&b.asks()).into_iter().find(|c| c.2 == "/api/me/page/edit").expect("sent"); t.one(&c.1, &c.2, c.3); let mut d = opened_again(&b); t.serve(&mut d); same(&d, &t, "once"); assert_eq!(t.page.things.len(), 1);
}
/// Whoever is new, and a server that has no page of theirs yet.
fn newcomer() -> (App, There) { let mut a = mac(); a.move_in_as("01a-new"); assert!(a.worn(0).is_none()); a.show(Place::Page(0)); a.act(Act::Dress); let mut t = There::new(&Page::default()); t.rev = 0; (a, t) }
fn four_seconds(a: &mut App, t: &mut There) { for _ in 0..8 { for _ in 0..30 { a.tick(1.0 / 60.0); } for c in calls(&a.asks()).into_iter().filter(|c| c.2.starts_with("/api/me/page")) { let (s, mut v) = t.one(&c.1, &c.2, c.3); if t.page.id.is_empty() { v["page"] = Value::Null; } a.answer(c.0, s, &v.to_string()); } } }
#[test] fn a_year_that_is_only_tried_is_nobodys_business() {
    let (mut a, mut t) = newcomer(); a.act(Act::Era(nth("2007"))); four_seconds(&mut a, &mut t); assert_eq!((mine(&a).id.as_str(), t.page.id.as_str(), t.sent.len()), ("2007", "", 0), "seen here, and nowhere else");
    // away without "เสร็จ": what they see of themselves is what others see, they are told that it is kept, and it is
    press(&mut a, Act::Dressing(Do::Leave)); assert!(!a.dressing() && a.place == Place::Page(0), "still on their page"); assert!(a.house.trying.is_some() && a.notice.as_ref().is_some_and(|n| n.0.contains("ยังไม่มีใครเห็น")), "{:?}", a.notice); four_seconds(&mut a, &mut t); assert!(a.worn(0).is_none() && t.sent.is_empty()); assert_eq!(a.to_dress(), "แต่งต่อ");
    let mut a = opened_again(&a); four_seconds(&mut a, &mut t); assert!(a.worn(0).is_none()); a.show(Place::Page(0)); a.act(Act::Dress); assert_eq!(mine(&a).id, "2007", "there again"); assert!(a.can_undo(), "and can be taken back");
    // "เสร็จ" says it once; a step back from there is one for everybody
    a.act(Act::Done); four_seconds(&mut a, &mut t); assert_eq!((t.page.id.as_str(), t.sent.len()), ("2007", 1)); assert!(a.house.trying.is_none() && t.page.words.is_empty()); assert!(matches!(a.undoes(), Some(super::rest::Back::Page(_)))); a.take_it_back(); four_seconds(&mut a, &mut t); assert_eq!(t.page.id, ""); assert!(a.worn(0).is_none(), "as others have it");
}
#[test] fn whoever_picked_nothing_looks_to_themselves_as_they_do_to_others() {
    // a page that is only here (a year tried, and taken back somewhere else) goes when the server has none
    let (mut a, mut t) = newcomer(); a.act(Act::Done); four_seconds(&mut a, &mut t); a.house.rooms[0].era = Some(Page { id: "2007".into(), ..Page::default() }); a.web.rev += 1; a.heard_profile(json!({ "theme": { "era": null } })); four_seconds(&mut a, &mut t); assert!(a.worn(0).is_none());
    // and what stands there is what a friend's app makes of the same answer
    let them = json!({ "displayName": "มะลิ", "bio": "ชอบทะเล", "mood": "ง่วง", "interests": "แมว, ฝน", "theme": {} }); let me = person("01a-new", "มะลิ"); a.heard_of(&me, &them); let mut b = inside(); let i = b.heard_of(&me, &them);
    let (x, y) = (&a.house.rooms[0].page, &b.house.rooms[i].page); assert!(!x.things.is_empty()); assert_eq!(serde_json::to_value(x).expect("a page"), serde_json::to_value(y).expect("a page"));
}
#[test] fn an_empty_place_asks_in_the_language_of_its_owner_and_says_nothing_to_visitors() {
    let thai = |t: &str| t.chars().any(|c| ('\u{e01}'..='\u{e5b}').contains(&c));
    // what stands there for everybody is nobody's language; what is asked is said in both
    for y in warren_page::years() { for s in &y.words { assert!(!thai(s.now), "{} {}: {}", y.id, s.id, s.now); assert_eq!(s.ask[0].is_empty(), s.ask[1].is_empty(), "{} {}", y.id, s.id); assert!(!thai(s.ask[1])); assert!(!s.now.is_empty() || !s.ask[0].is_empty(), "{} {}: an empty place nobody finds", y.id, s.id); } }
    for (lang, other, word) in [("th", "en", "เล่าต่ออีกหน่อยก็ได้"), ("en", "th", "Tell a little more")] {
        let (mut a, mut t) = dressed("2007", 1470.0, 849.0); a.manner(lang, true); rest(&mut a); let seen = |a: &mut App| { a.boards(); a.spoken().into_iter().map(|s| s.words).collect::<Vec<_>>().join("\n") };
        let s = seen(&mut a); assert!(s.contains(word), "asked while dressing: {s}"); a.manner(other, true); rest(&mut a); assert!(!seen(&mut a).contains(word)); a.manner(lang, true); a.act(Act::Done); rest(&mut a); assert!(!seen(&mut a).contains(word), "and to nobody afterwards"); t.serve(&mut a); assert!(t.page.words.is_empty() && mine(&a).words.is_empty(), "it was never something she said");
        // written and taken back: it asks again
        a.act(Act::Dress); shell(&mut a); a.start_words("about2".into()); shell(&mut a); rest(&mut a); assert_eq!(a.field().map(|f| f.text), Some(String::new()), "the place to write begins empty"); a.typed("x", false); a.typed("", true); shell(&mut a); rest(&mut a); assert!(mine(&a).words.is_empty() && seen(&mut a).contains(word));
    }
    // what a board has in Thai besides is said in English to whoever reads English
    for (year, _) in eras() { for b in [board::of(year), board::small(year)].into_iter().flatten() { for (n, d) in b.draw.iter().enumerate() { if let board::What::Word { t, id: None, .. } = &d.what && thai(t) && !b.guests.iter().any(|g| (g.all.0..g.all.1).contains(&n)) && !b.friends.iter().any(|f| f.more.contains(&n)) { assert!(crate::say::on_a_board(t).is_some_and(|e| !thai(e.0)), "{year}: {t}"); } } } }
}
#[test] fn the_page_is_called_what_its_owner_is_called_now() {
    let (mut a, _) = dressed("2014", 1470.0, 849.0); a.act(Act::Done); rest(&mut a); let seen = |a: &mut App| { a.boards(); a.spoken().into_iter().map(|s| s.words).collect::<Vec<_>>().join("\n") }; assert!(!seen(&mut a).contains("Nova"));
    a.socket(true); say(&mut a, "USER_UPDATE", json!({ "id": "01a-me", "username": "me", "displayName": "Nova" })); rest(&mut a); assert!(seen(&mut a).contains("Nova"), "renamed in the settings"); assert_eq!(a.says_now("title"), "Nova");
    a.act(Act::Dress); shell(&mut a); a.start_words("title".into()); shell(&mut a); a.typed("my corner", true); shell(&mut a); a.act(Act::Done); say(&mut a, "USER_UPDATE", json!({ "id": "01a-me", "username": "me", "displayName": "Mina" })); rest(&mut a); assert_eq!(a.says_now("title"), "my corner", "until they wrote another there");
}
#[test] fn an_older_page_is_offered_to_whoever_made_one() {
    for (theme, there) in [(json!({ "accent": "#ff2638", "free": null, "bg": { "color": "#000000", "image": null, "video": null } }), false), (json!({ "bg": { "video": "/kit/scenes/candles.mp4" } }), true)] {
        let (mut a, _) = dressed("2007", 1470.0, 849.0); a.dress_up(&json!({ "user": { "id": "01a-me", "username": "me", "displayName": "Me" }, "profile": { "theme": theme } })); does(&mut a, Do::Open(Tray::Years)); let row = a.hits.iter().find(|h| matches!(h.act, Act::Era(_))).expect("a year").c; a.wheel(row[0], row[1], -3000.0, 0.0, 0); rest(&mut a); a.boards(); assert_eq!(a.spoken().iter().any(|s| s.words == "ห้องเดิม"), there); assert!(a.spoken().iter().any(|s| s.words.starts_with("2014")));
    }
}
#[test] fn new_things_do_not_land_on_each_other() {
    for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] { let (mut a, _) = dressed("2014", w, h); for k in [0, 3, 6] { does(&mut a, Do::Sticker(k)); } let c: Vec<[f32; 2]> = mine(&a).things.iter().map(|t| at(&a, &t.id)).collect(); for (n, p) in c.iter().enumerate() { assert!(p[0] > 0.0 && p[0] < w && p[1] > 0.0 && p[1] < h, "in sight"); for q in &c[..n] { assert!((p[0] - q[0]).hypot(p[1] - q[1]) > 40.0, "{w}: {c:?}"); } } }
}
#[test] fn a_thing_can_be_put_anywhere_and_whatever_can_be_taken_can_be_moved() {
    for (year, _) in eras() { for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] { let (mut a, _) = dressed(year, w, h); does(&mut a, Do::Sticker(0)); let id = mine(&a).things[0].id.clone();
        for y in 1..20 { for x in 1..10 { let p = [w * x as f32 / 10.0, 60.0 + (h - 160.0) * y as f32 / 20.0]; assert!(a.can_lie(&id, false, p), "{year} {w}: nothing can lie at {p:?}"); if let Some(it) = a.meant_at(p).filter(|i| *i != id) { assert!(a.can_lie(&it, true, p), "{year} {w}: {it} is taken and does not move"); } } } } }
}
#[test] fn new_things_look_for_a_free_place() {
    let mut bad = vec![]; for (year, _) in eras() { for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] { let (mut a, _) = dressed(year, w, h); a.texts.insert("link", "example.com".into()); a.texts.insert("linkname", "my shop".into()); a.stick_link(); rest(&mut a); a.texts.insert("tunename", "rain".into()); a.texts.insert("tune", "example.com/r.mp3".into()); a.stick_song(); rest(&mut a); does(&mut a, Do::Sticker(0)); rest(&mut a);
        for t in mine(&a).things { let p = at(&a, &t.id); assert!(p[0] > 0.0 && p[0] < w && p[1] > 0.0 && p[1] < h, "in sight"); let on = a.lies_on(&t.id); if on > 0.15 { bad.push(format!("{year} {w}: {:?} at {p:?} lies on {on:.2}: {}", t.kind, a.what_it_lies_on(&t.id))); } } } }
    assert!(bad.is_empty(), "{bad:#?}");
}
/// Somebody's AI adds a link and says so: it is on the page then, and can be taken like the rest.
#[test] fn a_link_in_the_list_is_on_the_page_and_in_the_hand() {
    for (year, _) in eras() { for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] {
        let (mut a, mut t) = dressed(year, w, h); t.ai(json!([{ "do": "link", "title": "my insta", "url": "https://example.com/a" }, { "do": "link", "title": "shop", "url": "https://example.com/b" }])); say(&mut a, "USER_UPDATE", { let mut m = person("01a-me", "Me"); m["page"] = json!(t.rev); m }); t.serve(&mut a); for _ in 0..4 { rest(&mut a); } let all = a.on_page(); assert_eq!(all.len(), 2, "{year} {w}"); assert!(mine(&a).things.is_empty(), "nothing is written by looking");
        for id in &all { let much = a.lies_on(id); assert!(much < 0.35, "{year} {w}: {id} lies on {much:.2}: {}", a.what_it_lies_on(id)); }
        // the first is dragged: it is a thing now, and the other one still lies where it was
        a.show_there(&all[0]); let (p, q) = (at(&a, &all[0]), at(&a, &all[1])); drag(&mut a, p, [p[0] + 40.0, p[1] + 30.0]); rest(&mut a); t.serve(&mut a); same(&a, &t, year);
        assert_eq!((mine(&a).things.len(), mine(&a).links.len()), (2, 2), "{year} {w}"); let now = at(&a, &mine(&a).things[0].id); assert!((now[0] - p[0] - 40.0).abs() < 8.0 && (now[1] - p[1] - 30.0).abs() < 8.0, "{year} {w}: {p:?} to {now:?}"); let rest_of = a.on_page(); assert_eq!(rest_of.len(), 2); let o = at(&a, rest_of.iter().find(|i| **i != mine(&a).things[0].id).expect("the other")); assert!((o[0] - q[0]).hypot(o[1] - q[1]) < 4.0, "{year} {w}: {q:?} {o:?}");
        step(&mut a, &mut t, Do::Undo); assert!(mine(&a).things.is_empty(), "one step"); let all = a.on_page(); assert_eq!(all.len(), 2); a.take_it(&all[1]); does(&mut a, Do::Corner(Corner::Off)); t.serve(&mut a); same(&a, &t, year); assert_eq!(mine(&a).links.len(), 1, "{year} {w}: taken away is off the list"); assert_eq!(a.on_page().len(), 1);
    } }
}
/// What is typed there is a song or it is said why not, and nothing that was typed is lost.
#[test] fn a_song_without_an_address_says_what_is_missing() {
    let (mut a, _) = dressed("2007", 1470.0, 849.0); does(&mut a, Do::Open(Tray::Song)); a.texts.insert("tunename", "fade into you".into()); a.asks(); does(&mut a, Do::Play); assert!(mine(&a).song.is_none()); let q = calls(&a.asks()).into_iter().find(|c| c.2 == "/api/listen/ug?q=fade%20into%20you").expect("looked for"); a.answer(q.0, 200, r#"{"results":[]}"#); assert_eq!(a.missing().map(|m| m.0), Some("tune")); assert_eq!(a.web.dress.tray, Tray::Song, "it stays open"); assert!(a.missing().is_some());
    for no in ["asdf", "https://example.com/what", "https://www.youtube.com/", "https://open.spotify.com/"] { a.texts.insert("tune", no.into()); does(&mut a, Do::Play); assert!(mine(&a).song.is_none(), "{no}"); assert!(a.missing().is_some(), "{no}"); }
    does(&mut a, Do::Open(Tray::Stickers)); does(&mut a, Do::Open(Tray::Song)); assert_eq!(a.texts.get("tunename").map(String::as_str), Some("fade into you"), "what was typed is still there"); assert!(a.missing().is_none());
    a.texts.insert("tune", "youtu.be/abcdefghijk".into()); does(&mut a, Do::Play); assert_eq!(mine(&a).song.map(|s| s.url), Some("https://youtu.be/abcdefghijk".into())); assert_eq!(a.web.dress.tray, Tray::None);
    for yes in ["https://www.youtube.com/watch?v=abcdefghijk", "https://music.youtube.com/watch?v=abcdefghijk&list=x", "https://open.spotify.com/track/abc", "https://open.spotify.com/intl-th/track/abc", "https://soundcloud.com/a/b", "https://on.soundcloud.com/abc", "https://music.apple.com/th/album/x/1", "https://somebody.bandcamp.com/track/x", "https://example.com/a.mp3"] { assert!(play::a_song(yes), "{yes}"); }
    for no in ["https://notyoutube.com/watch?v=abcdefghijk", "https://example.com/a", "https://soundcloud.com/a", ""] { assert!(!play::a_song(no), "{no}"); }
}
#[test] fn a_link_that_is_not_whole_says_so_and_keeps_what_was_typed() {
    let (mut a, _) = dressed("2014", 402.0, 874.0); does(&mut a, Do::Open(Tray::Link)); a.texts.insert("link", "not a link".into()); a.texts.insert("linkname", "my shop".into()); does(&mut a, Do::Stick); assert!(mine(&a).things.is_empty()); assert_eq!(a.missing().map(|m| m.0), Some("link")); assert_eq!(a.texts.get("linkname").map(String::as_str), Some("my shop"));
    a.texts.insert("link", "example.com/shop".into()); does(&mut a, Do::Stick); assert_eq!(mine(&a).things.len(), 1); does(&mut a, Do::Open(Tray::Link)); assert!(a.text("link").is_empty(), "a new one begins empty");
}
#[test] fn whatever_is_picked_shows_all_its_corners() {
    let mut bad = vec![]; for (year, _) in eras() { for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] { let (mut a, _) = dressed(year, w, h);
        for n in 0..a.web.laid[&0].all.len() { if a.web.laid[&0].all[n].off { continue; } a.web.dress.begin(0.0, Tray::None); let id = a.web.laid[&0].all[n].id.clone(); let Some(p) = a.where_is_it(&id) else { continue }; if p[1] < a.top || p[1] > a.foot_top() + 200.0 { continue; } a.act(Act::Dressing(Do::Take(n))); for _ in 0..3 { rest(&mut a); }
            for c in [Corner::Off, Corner::Layer] { let hit = a.hits.iter().rposition(|x| x.act == Act::Dressing(Do::Corner(c))); let seen = hit.is_some_and(|k| { let c = a.hits[k].c; c[1] < a.foot_top() && a.hits.iter().rposition(|h| App::over_hit(h, c)) == Some(k) }); if !seen { bad.push(format!("{year} {w}: {id} has no {c:?}")); } } } } }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
/// One page, two sizes: what a hand does on one leaves the other alone, and what is new on one has a place on the other.
#[test] fn what_is_moved_on_a_phone_stays_where_it_was_on_the_desk() {
    let turn = |a: &mut App, w: f32, h: f32| { a.resize(w, h, 1.0, [0.0; 2]); for _ in 0..4 { rest(a); } };
    for (year, _) in eras() {
        let (mut a, mut t) = dressed(year, 1470.0, 849.0); does(&mut a, Do::Sticker(0)); let id = mine(&a).things[0].id.clone(); t.serve(&mut a); let lies = |a: &App| { let p = at(a, &id); [p[0], p[1] + a.down_to(0) * a.zoom()] }; let desk = lies(&a); let wide = mine(&a).things[0].clone();
        // on the phone: it is there, and goes where it is dragged
        turn(&mut a, 402.0, 874.0); a.show_there(&id); let p = at(&a, &id); let to = [p[0].clamp(90.0, 300.0) + if p[0] > 200.0 { -40.0 } else { 40.0 }, p[1] + 50.0]; drag(&mut a, p, to); rest(&mut a); t.serve(&mut a); same(&a, &t, year); let now = at(&a, &id); assert!((now[0] - to[0]).hypot(now[1] - to[1]) < 12.0, "{year}: {p:?} to {to:?} is {now:?}");
        let e = mine(&a); let x = e.thing(&id).expect("there"); assert_eq!((x.x, x.y, x.w, x.on.as_str()), (wide.x, wide.y, wide.w, wide.on.as_str()), "{year}: the desk's place is untouched"); assert!(x.on_phone(year).is_some());
        // back on the desk it is where it was; moved there, the phone keeps its own
        turn(&mut a, 1470.0, 849.0); let there = lies(&a); assert!((there[0] - desk[0]).hypot(there[1] - desk[1]) < 3.0, "{year}: {desk:?} is {there:?}"); a.take_it(&id); a.key("right"); a.key("right"); rest(&mut a); let phone = mine(&a).thing(&id).and_then(|t| t.on_phone(year)).cloned(); turn(&mut a, 402.0, 874.0); a.show_there(&id); assert_eq!(mine(&a).thing(&id).and_then(|t| t.on_phone(year)).cloned(), phone);
        // a part goes the same way
        let part = "about"; if a.worn(0).is_some_and(|b| b.parts.iter().any(|p| p.id == part)) { a.web.dress.pick_part(part); rest(&mut a); a.show_there(part); a.key("down"); rest(&mut a); let e = mine(&a); assert!(e.phone.contains_key(part) && !e.moved.contains_key(part), "{year}: {:?} {:?}", e.phone, e.moved); }
        // something new on the phone has a place on the desk that is on nobody's words
        does(&mut a, Do::Sticker(3)); let new = mine(&a).things.last().expect("new").clone(); assert!(new.on_phone(year).is_some(), "{year}"); t.serve(&mut a); same(&a, &t, year); turn(&mut a, 1470.0, 849.0); a.show_there(&new.id); let size = &crate::settle::sizes(year).expect("a year").wide; let p = crate::settle::on_page(&mine(&a), false).into_iter().find(|p| p.id == new.id).expect("there"); let o = size.parts.iter().find(|o| o.id == p.on).expect("a part").at; let on = crate::settle::covers(&size.sheet, [o[0] + o[2] / 2.0 + p.x, o[1] + o[3] / 2.0 + p.y], [p.w * 0.42; 2]); assert!(on.iter().map(|o| o.1).sum::<f32>() < 0.35, "{year}: on the desk it lies on {on:?}");
    }
}
/// A desk full of things is looked at on the phone. Somebody puts one more on it, right on the others, drags one, takes one off: the rest does not move.
#[test] fn what_a_hand_does_on_a_phone_leaves_the_rest_where_it_is() {
    for (year, _) in eras() {
        let (mut a, mut t) = dressed(year, 1470.0, 849.0); for k in [0, 1, 3, 6] { does(&mut a, Do::Sticker(k)); } does(&mut a, Do::Open(Tray::None)); a.resize(402.0, 874.0, 1.0, [0.0; 2]); for _ in 0..4 { rest(&mut a); } t.serve(&mut a);
        let all = |a: &App, but: &str| -> Vec<(String, [i32; 2])> { mine(a).things.iter().filter(|t| t.id != but).map(|t| { let p = at(a, &t.id); (t.id.clone(), [p[0].round() as i32, (p[1] + a.down_to(0) * a.zoom()).round() as i32]) }).collect() };
        let near = |a: &[(String, [i32; 2])], b: &[(String, [i32; 2])]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.0 == b.0 && (a.1[0] - b.1[0]).abs() < 3 && (a.1[1] - b.1[1]).abs() < 3);
        let was = all(&a, ""); let ids: Vec<String> = was.iter().map(|w| w.0.clone()).collect(); a.show_there(&ids[1]); does(&mut a, Do::Sticker(8)); let new = mine(&a).things.last().expect("the new one").id.clone(); let (p, q) = (at(&a, &new), at(&a, &ids[1])); drag(&mut a, p, q); rest(&mut a); assert_eq!(mine(&a).things.len(), 5); let now = all(&a, &new); assert!(near(&was, &now), "{year}, one more on them: {was:?} {now:?}");
        does(&mut a, Do::Corner(Corner::Off)); let now = all(&a, ""); assert!(near(&was, &now), "{year}, and off again: {was:?} {now:?}");
        a.show_there(&ids[0]); let p = at(&a, &ids[0]); drag(&mut a, p, [201.0, 400.0]); rest(&mut a); let (b, now) = (was.iter().filter(|w| w.0 != ids[0]).cloned().collect::<Vec<_>>(), all(&a, &ids[0])); assert!(near(&b, &now), "{year}, one is dragged: {b:?} {now:?}"); t.serve(&mut a); same(&a, &t, year);
    }
}
/// An AI goes by `places`: what the crate says is where the app has it, on both sizes of all years.
#[test] fn the_app_has_everything_where_places_says() {
    for (year, _) in eras() { for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let (mut a, mut t) = dressed(year, 1470.0, 849.0); let on = if year == "2014" { "picture" } else { "photo" }; let on = if warren_page::year(year).is_some_and(|y| y.part(on).is_some()) { on } else { "photo" };
        t.ai(json!([{ "do": "add", "thing": { "kind": "sticker", "of": "bow", "on": on, "x": 90, "y": -100, "w": 120, "r": 0.2 } }, { "do": "add", "thing": { "kind": "words", "text": "ゆき♡", "on": "headline", "x": 60, "y": 30, "w": 150 } }, { "do": "add", "thing": { "kind": "photo", "photo": "/media/a.jpg", "on": "about", "x": 10, "y": 80, "w": 170 } }, { "do": "link", "title": "my insta", "url": "https://example.com/a" }]));
        say(&mut a, "USER_UPDATE", { let mut m = person("01a-me", "Me"); m["page"] = json!(t.rev); m }); t.serve(&mut a); a.resize(w, h, 1.0, [0.0; 2]); for _ in 0..4 { rest(&mut a); }
        let small = a.small(); assert_eq!(small, w < 600.0, "{year}"); let e = mine(&a); let all = crate::settle::on_page(&e, small); assert_eq!(all.len(), 4, "{year} {w}"); let size = crate::settle::sizes(year).expect("a year"); let laid = if small { &size.phone } else { &size.wide };
        for p in &all { let stood = |id: &str, part: bool| a.stands(id, part).unwrap_or_else(|| panic!("{year} {w}: no {id}")); let (is, on) = (stood(&p.id, false), stood(&p.on, true)); let b = laid.parts.iter().find(|b| b.id == p.on).expect("a part").at; let drawn = [on[0] - on[2], on[1] - on[3], on[2] * 2.0, on[3] * 2.0]; let g = a.worn(0).and_then(|l| l.parts.iter().find(|q| q.id == p.on)).expect("a part").g; let (y, high) = a.web.flow[&0].closed(g, b, p.y); let (c, wide, _) = crate::settle::seat(&crate::settle::Place { y, ..p.clone() }, [b[0], b[1], b[2], high], drawn, &warren_page::Way::default());
            assert!((c[0] - is[0]).abs() < 1.0 && (c[1] - is[1]).abs() < 1.0 && (wide - is[2] * 2.0).abs() < 1.0, "{year} {w} {}: `places` says {c:?} {wide}, the app has {is:?}", p.id); }
    } }
}
/// Links nobody gave a place lie on nobody's face, on both sizes, however many friends there are.
#[test] fn a_link_lies_on_no_friend() {
    for (year, _) in eras() { let links: Vec<Value> = ["TikTok", "ig รูปฟิล์ม", "ร้านแผ่นเสียง"].iter().enumerate().map(|(n, t)| json!({ "do": "link", "title": t, "url": format!("https://example.com/{n}") })).collect(); let e = warren_page::edit_at_home(&Page { id: year.into(), ..Page::default() }, &links.iter().map(|o| Op::read(o).unwrap()).collect::<Vec<_>>()).doc;
        for small in [false, true] { let b = if small { board::small(year) } else { board::of(warren_page::like(year)) }.unwrap(); let faces: Vec<[f32; 4]> = b.friends.iter().flat_map(|f| &f.faces).filter_map(|x| b.draw[*x].at).collect(); assert!(faces.len() > 2, "{year}");
            for p in crate::settle::on_page(&e, small) { let o = b.parts.iter().find(|o| o.id == p.on).unwrap(); let (x, y) = (o.at[0] + o.at[2] / 2.0 + p.x, o.at[1] + o.at[3] / 2.0 + p.y); for f in &faces { let over = (x + p.w / 2.0).min(f[0] + f[2]) - (x - p.w / 2.0).max(f[0]); let down = (y + 15.0).min(f[1] + f[3]) - (y - 15.0).max(f[1]); assert!(over < 4.0 || down < 7.0, "{year} {small}: a link at {x} {y}, {} wide, on the face at {f:?}", p.w); } } }
    }
}
/// What was only ever put somewhere on the phone goes along on the desk, at the same corner of the same part, until a hand puts it somewhere there.
#[test] fn what_a_phone_puts_on_a_corner_is_on_that_corner_on_a_desk() {
    for (year, _) in eras() {
        let (mut a, mut t) = dressed(year, 390.0, 844.0); does(&mut a, Do::Open(Tray::Stickers)); does(&mut a, Do::Sticker(0)); let id = mine(&a).things[0].id.clone(); let part = a.stands("photo", true).unwrap(); let p = at(&a, &id); let now = a.stands(&id, false).unwrap(); let to = [part[0] - part[2] + 8.0, part[1] - part[3] + 8.0]; drag(&mut a, p, [p[0] + to[0] - now[0], p[1] + to[1] - now[1]]); rest(&mut a); t.serve(&mut a); same(&a, &t, year);
        let e = mine(&a); let x = &e.things[0]; let hand = x.on_phone(year).unwrap().clone(); assert!(x.loose, "{year}: nobody put it on a desk"); let s = crate::settle::sizes(year).unwrap(); let find = |v: &[crate::settle::Bit]| v.iter().find(|b| b.id == hand.on).unwrap().at; let (wide, here) = (find(&s.wide.parts), find(&s.phone.parts));
        let q = crate::settle::on_page(&e, false).pop().unwrap(); let mid = |b: [f32; 4]| [b[0] + b[2] / 2.0, b[1] + b[3] / 2.0]; let (a0, b0) = (mid(s.wide.parts.iter().find(|b| b.id == q.on).unwrap().at), mid(wide)); let (c, want) = ([a0[0] + q.x, a0[1] + q.y], [b0[0] + hand.x / here[2] * wide[2], b0[1] + hand.y / here[3] * wide[3]]);
        /* (what lies on a name a little there does so here too) */ assert!((c[0] - want[0]).hypot(c[1] - want[1]) < 30.0, "{year}: {q:?} for {hand:?}, {wide:?} {here:?}");
        // moved there by hand it stays there, whatever the phone does then
        let e = warren_page::edit_at_home(&e, &[Op::read(&json!({ "do": "move", "thing": id, "x": 5.0 })).unwrap()]).doc; assert!(!e.things[0].loose); let was = crate::settle::on_page(&e, false); let e = warren_page::edit_at_home(&e, &[Op::read(&json!({ "do": "move", "thing": id, "size": "phone", "x": 1.0, "y": 1.0 })).unwrap()]).doc; assert_eq!(crate::settle::on_page(&e, false), was, "{year}");
    }
}
/// Where a part was put away the page closes up, as where nothing was ever written. Not while it is dressed: then nothing jumps.
#[test] fn a_page_closes_up_where_a_part_was_put_away() {
    for (year, slot, part, under) in [("2009", "r1", "now", "guestbook"), ("2007", "b1", "blog", "guestbook"), ("1998", "poem", "poem", "guestbook")] {
        let (mut a, mut t) = dressed(year, 390.0, 844.0); let mut look = |a: &mut App, ops: Value| -> f32 { t.ai(ops); say(a, "USER_UPDATE", { let mut m = person("01a-me", "Me"); m["page"] = json!(t.rev); m }); t.serve(a); for _ in 0..4 { rest(a); } let s = a.stands(under, true).expect("it is there"); s[1] - s[3] };
        a.act(Act::Done); let empty = look(&mut a, json!([{ "do": "tint", "hue": 0 }])); let there = look(&mut a, json!([{ "do": "say", "slot": slot, "text": "rain" }])); let away = look(&mut a, json!([{ "do": "hide", "part": part }]));
        assert!(there > empty + 40.0 && (away - empty).abs() < 1.0, "{year}: {under} at {empty} with nothing, {there} with it, {away} when it is put away"); a.act(Act::Dress); let shown = look(&mut a, json!([{ "do": "show", "part": part }])); let hidden = look(&mut a, json!([{ "do": "hide", "part": part }])); assert!((shown - hidden).abs() < 1.0, "{year}: {shown} {hidden}");
    }
}
/// Whatever an AI says, two thirds of it are seen: a link, and a part with what is on it.
#[test] fn nothing_is_a_sliver_at_the_edge() {
    for (year, _) in eras() { for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] { for x in [1000.0, -1000.0] {
        let (mut a, mut t) = dressed(year, w, h); t.ai(json!([{ "do": "add", "thing": { "kind": "link", "text": "my film roll", "url": "https://example.com/a", "on": "about", "x": x, "y": 0 } }, { "do": "move", "part": "headline", "x": x }])); say(&mut a, "USER_UPDATE", { let mut m = person("01a-me", "Me"); m["page"] = json!(t.rev); m }); t.serve(&mut a); for _ in 0..4 { rest(&mut a); }
        let wide = crate::settle::sizes(year).map(|s| if a.small() { s.phone.sheet.all[2] } else { s.wide.sheet.all[2] }).unwrap(); let id = a.on_page()[0].clone(); for (id, part) in [(id.as_str(), false), ("headline", true)] { let [c, _, half, _] = a.stands(id, part).unwrap(); let seen = (c + half).min(wide) - (c - half).max(0.0); assert!(seen > half * 2.0 * 0.62, "{year} {w} {x} {id}: {seen} of {}", half * 2.0); }
    } } }
}
/// What stood on a part goes away with it, in the app as in `places`, on both sizes; a link goes to another part. And all of it comes back.
#[test] fn what_stands_on_a_part_goes_away_with_it() {
    for (year, _) in eras() { for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let (mut a, mut t) = dressed(year, w, h); t.ai(json!([{ "do": "add", "thing": { "kind": "sticker", "of": "bow", "on": "about", "x": 40, "y": 10 } }, { "do": "add", "thing": { "kind": "words", "text": "hey", "on": "headline", "x": 0, "y": 30 } }, { "do": "link", "title": "my insta", "url": "https://example.com/a" }])); let hear = |a: &mut App, t: &mut There| { say(a, "USER_UPDATE", { let mut m = person("01a-me", "Me"); m["page"] = json!(t.rev); m }); t.serve(a); for _ in 0..4 { rest(a); } };
        hear(&mut a, &mut t); let said = |a: &App| crate::settle::on_page(&mine(a), a.small()).into_iter().map(|p| p.id).collect::<Vec<_>>(); let was = a.on_page(); assert_eq!((was.len(), was.clone()), (3, said(&a)), "{year} {w}");
        t.ai(json!([{ "do": "hide", "part": "about" }])); hear(&mut a, &mut t); let now = a.on_page(); assert_eq!(now, said(&a), "{year} {w}"); assert_eq!(now, was[1..].to_vec(), "{year} {w}: the bow is away, the link is not"); a.show_there(&now[1]);
        t.ai(json!([{ "do": "show", "part": "about" }])); hear(&mut a, &mut t); assert_eq!(a.on_page(), was, "{year} {w}: and back");
    } }
}
#[test] fn a_long_line_stays_on_the_page_while_it_is_written() {
    for (year, _) in eras() { let (mut a, mut t) = dressed(year, 402.0, 874.0); a.fingers(true); a.act(Act::Dressing(Do::Words)); shell(&mut a); let mut line = String::new(); for c in "คิดถึงทะเลที่สุดเลยย ปีนี้ต้องได้ไปนะ".chars() { line.push(c); a.typed(&line, false); a.frame(); let s = a.stands(&mine(&a).things[0].id, false).expect("there"); assert!(s[0] - s[2] > -1.0 && s[0] + s[2] < 391.0, "{year}: {line} goes from {} to {}", s[0] - s[2], s[0] + s[2]); } a.typed(&line, true); shell(&mut a); t.serve(&mut a); same(&a, &t, year); }
}
/// A visitor is offered a row to press between two parts. Whatever its owner stuck there without knowing of it lies under it.
#[test] fn what_only_visitors_see_lies_over_what_is_stuck_there() {
    for (year, _) in eras() { let b = board::small(year).expect("a phone's page"); let mut rows = 0; for d in b.draw.iter().filter(|d| b.row(&d.on)) { rows += 1; assert_eq!(d.g, 0, "{year}"); } assert!(rows > 0, "{year}"); assert!(b.hits.iter().any(|h| b.row(&h.on)), "{year}: it can be pressed"); let wide = board::of(year).expect("a page"); assert!(!wide.draw.iter().any(|d| wide.row(&d.on)), "{year}: a desk has no such row"); }
}
/// What nobody has written or hung folds away for a visitor. Where something lies it does not, so that it does not come to lie on what is next.
#[test] fn an_empty_place_that_something_lies_on_keeps_its_room() {
    use crate::settle::seat; let mut n = 0;
    for (year, _) in eras() { let b = board::small(year).expect("a phone's page"); let mut ty = crate::text::Type::new(); let has = |_: &str| false; let words = Default::default(); let none = b.flow(&mut ty, &words, &Default::default(), &has, &[]); for k in b.folds.iter().filter(|k| k.up.is_none() && k.h > 60.0) {
        let c = [b.w / 2.0, k.y - k.h / 2.0]; let with = b.flow(&mut ty, &words, &Default::default(), &has, &[(k.g, c, k.h / 2.0)]); let little = b.flow(&mut ty, &words, &Default::default(), &has, &[(k.g, c, 10.0)]); if b.row(&k.on) { assert_eq!(with, none, "{year}: a row is for visitors"); continue; } n += 1; let next = |f: &board::Flow| f.by(k.g, (k.x[0] + k.x[1]) / 2.0, 40.0, k.y + 4.0); /* (the margins of two places overlap: one of them more, at most) */ assert!((next(&with) - next(&none) - k.h).abs() < 16.0, "{year} {:?}: {} {}", k.on, next(&with), next(&none)); assert!((next(&little) - next(&none) - 36.0).abs() < 1.0, "{year} {:?}: no more than it needs", k.on); let large = b.flow(&mut ty, &words, &Default::default(), &has, &[(k.g, [c[0], k.y - k.h - 5.0], 90.0)]); assert!(b.folds.iter().any(|o| o.g == k.g && o.y > k.y - k.h - 5.0 && o.y < k.y - 1.0) || next(&large) - next(&none) < 1.0 || b.folds.iter().any(|o| o.g == k.g && k.y - k.h - 5.0 > o.y - o.h && k.y - k.h - 5.0 < o.y), "{year} {:?}: a large one opens nothing by its edge", k.on); let hangs = b.flow(&mut ty, &words, &Default::default(), &has, &[(k.g, [c[0], k.y - k.h - 5.0], 20.0)]); assert!(b.folds.iter().any(|o| o.g == k.g && o.y > k.y - k.h - 40.0 && o.y < k.y - 1.0) || (next(&hangs) - next(&none) - 23.0).abs() < 1.0, "{year} {:?}: half over its edge", k.on); }
        // there and back again, on a page that is folded: where a hand puts something is where it is drawn
        let some: Vec<(usize, [f32; 2], f32)> = (0..12).map(|n| (0, [195.0, b.h * (n as f32 + 0.4) / 12.0], 30.0)).collect(); let half = b.flow(&mut ty, &words, &Default::default(), &has, &some);
        for none in [&none, &half] { for p in b.parts.iter().filter(|p| p.g == 0) { let drawn = none.at(0, p.at, true); for f in [-0.9f32, -0.5, -0.2, 0.0, 0.3, 0.7, 0.95, 1.6, -1.8] { let want = [drawn[0] + drawn[2] / 2.0 + 20.0, drawn[1] + drawn[3] / 2.0 * (1.0 + f)]; let high = none.closed(0, p.at, 0.0).1; let laid = [p.at[0], p.at[1], p.at[2], high]; let way = warren_page::Way::default(); let (at, w, r) = crate::settle::unseat(want, 60.0, 0.1, laid, drawn, &way); let y = none.opened(0, p.at, at[1]);
            let (back, _) = none.closed(0, p.at, y); let (c, ..) = seat(&crate::settle::Place { x: at[0], y: back, w, r, ..Default::default() }, laid, drawn, &way); assert!((c[0] - want[0]).abs() < 0.6 && (c[1] - want[1]).abs() < 0.6, "{year} {} {f}: {want:?} {c:?} {high} {drawn:?}", p.id); } } }
    } assert!(n > 8, "{n}");
}
#[test] fn letters_grow_alike_on_both_sizes() {
    let (mut a, mut t) = dressed("2009", 402.0, 874.0); a.act(Act::Dressing(Do::Words)); shell(&mut a); a.typed("hi hi", false); a.typed("hi hi", true); shell(&mut a); t.serve(&mut a); let one = mine(&a).things[0].clone(); let small = one.on_phone("2009").expect("put here").w; a.start_words(format!("t:{}", one.id)); shell(&mut a); a.typed("hi hi hi hi", true); shell(&mut a); let two = mine(&a).things[0].clone(); let desk = |t: &warren_page::Thing| crate::settle::on_page(&Page { things: vec![t.clone()], ..mine(&a) }, false)[0].w; let k = desk(&two) / desk(&one); assert!(k > 1.6, "{k}"); assert!((two.on_phone("2009").expect("still here").w / small / k - 1.0).abs() < 0.06, "{one:?} {two:?}"); t.serve(&mut a); same(&a, &t, "the server's too");
}
#[test] fn a_photo_goes_where_it_is_let_go() {
    for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] { let (mut a, mut t) = dressed("2007", w, h); let slot = |a: &mut App, id: &str| { let l = a.worn(0).expect("a page"); let d = l.draw.iter().find_map(|d| if let board::What::Art { id: Some(i), .. } = &d.what && i == id { d.at } else { None }).expect("a place"); let k = l.parts.iter().position(|p| p.at[0] <= d[0] + 5.0 && p.at[1] <= d[1] + 5.0 && p.at[0] + p.at[2] >= d[0] + d[2] - 5.0 && p.at[1] + p.at[3] >= d[1] + d[3] - 5.0).expect("its part"); l.parts[k].id.clone() };
        let face = slot(&mut a, "me"); let p = at(&a, &face); a.dropped(p[0], p[1]); a.add_photo("my-1"); rest(&mut a); assert_eq!(mine(&a).photos.get("me").map(String::as_str), Some("my-1"), "{w}: into the place under it"); assert!(mine(&a).things.is_empty());
        // on no place it hangs where it fell, and one let go over that takes its place
        let (q, free) = (0..30).map(|k| [w * 0.5, 250.0 + k as f32 * 15.0]).map(|q| (q, a.meant_at(q))).find(|(_, f)| !matches!(f.as_deref(), None | Some("picture" | "photo"))).expect("a place where no photo hangs"); a.dropped(q[0], q[1]); a.add_photo("my-2"); rest(&mut a); { let e = mine(&a); assert_eq!(e.things.len(), 1, "{w}: {free:?}"); let c = at(&a, &e.things[0].id); assert!((c[0] - q[0]).hypot(c[1] - q[1]) < 90.0, "{w}: {c:?}"); a.dropped(c[0], c[1]); a.add_photo("my-3"); rest(&mut a); assert_eq!(mine(&a).things.len(), 1); assert_eq!(mine(&a).things[0].photo, "my-3"); }
        // the one after it is a new one again
        a.add_photo("my-4"); rest(&mut a); assert!(mine(&a).things.iter().any(|t| t.photo == "my-4")); t.serve(&mut a);
    }
}
#[test] fn a_photo_of_yourself_can_be_your_picture_everywhere_and_you_are_asked_once() {
    let (mut a, _) = dressed("2009", 1470.0, 849.0); a.house.rooms[0].face = String::new(); a.web.swap = Some("me".into()); a.add_photo("my-1"); rest(&mut a); a.tick(0.4); a.frame(); assert!(a.web.dress.face.is_some()); assert!(a.spoken().iter().any(|s| s.words == "ใช้เลย"), "it can be pressed"); let asks = a.asks(); assert!(!format!("{asks:?}").contains("avatar"), "nothing before they say so");
    does(&mut a, Do::Mine); assert!(format!("{:?}", a.asks()).contains("avatar")); a.web.swap = Some("me".into()); a.add_photo("my-2"); rest(&mut a); assert!(a.web.dress.face.is_none(), "once");
    let (mut a, _) = dressed("2009", 1470.0, 849.0); a.house.rooms[0].face = "/media/x.jpg".into(); a.web.swap = Some("me".into()); a.add_photo("my-1"); rest(&mut a); assert!(a.web.dress.face.is_none(), "they have one");
    let (mut a, _) = dressed("2009", 1470.0, 849.0); a.house.rooms[0].face = String::new(); a.web.swap = Some("me".into()); a.add_photo("my-1"); for _ in 0..660 { a.tick(1.0 / 60.0); } assert!(a.web.dress.face.is_none(), "it does not stand there for ever");
}
#[test] fn tab_goes_to_the_next_place_to_write_in() {
    for (year, _) in eras() { let (mut a, _) = dressed(year, 1470.0, 849.0); a.start_words("title".into()); shell(&mut a); let mut seen = vec![a.web.edit.clone().expect("the title")]; for _ in 0..40 { a.key("tab"); shell(&mut a); let now = a.web.edit.clone().expect("somewhere to write"); if now == seen[0] { break; } assert!(!seen.contains(&now), "{year}: {now} twice"); seen.push(now); } let n = a.worn(0).expect("a page").words.iter().filter(|w| w.p > 0 && !w.id.starts_with('@') && !w.id.starts_with("n-")).map(|w| &w.id).collect::<std::collections::HashSet<_>>().len(); assert!(seen.len() + 3 > n && seen.len() > 3, "{year}: {} of {n}: {seen:?}", seen.len()); a.key("backtab"); shell(&mut a); assert_eq!(a.web.edit.as_ref(), seen.last(), "{year}: and back"); }
}
#[test] fn everything_on_a_page_has_a_name_for_the_ear_where_it_is_seen() {
    let (mut a, mut t) = dressed("2007", 1470.0, 849.0); t.ai(json!([{ "do": "add", "thing": { "kind": "photo", "photo": "/media/a.jpg", "on": "about", "x": 30, "y": 90, "w": 160 } }, { "do": "add", "thing": { "kind": "link", "text": "my insta", "url": "https://example.com/a", "on": "photo", "x": 200, "y": 120, "w": 130, "r": 0.3 } }, { "do": "add", "thing": { "kind": "words", "text": "mixtapes", "on": "photo", "x": 260, "y": 20, "w": 150, "r": -0.4 } }]));
    say(&mut a, "USER_UPDATE", { let mut m = person("01a-me", "Me"); m["page"] = json!(t.rev); m }); t.serve(&mut a); a.act(Act::Done); for _ in 0..4 { rest(&mut a); } let said = a.spoken(); for want in ["my insta", "mixtapes", "รูปที่ 1"] { let s = said.iter().find(|s| s.words.contains(want)).unwrap_or_else(|| panic!("nobody says {want}: {:?} {:?}", a.on_page().iter().map(|i| at(&a, i)).collect::<Vec<_>>(), said.iter().map(|s| &s.words).collect::<Vec<_>>())); assert!(s.at[0] > 0.0 && s.at[0] + s.at[2] < 1470.0 && s.at[1] > 0.0 && s.at[1] + s.at[3] < 849.0, "{want} at {:?}", s.at); }
}
#[test] fn a_new_line_is_a_new_line() {
    let (mut a, _) = dressed("2014", 1470.0, 849.0); a.start_words("about".into()); shell(&mut a); let one = a.field().expect("a place to write"); assert!(one.lines); a.typed("one\ntwo\n", false); a.frame(); let more = a.field().expect("still there"); assert!(more.h > one.h * 1.8, "it grows with what is written"); a.typed("one\ntwo", true); shell(&mut a); assert_eq!(mine(&a).words["about"], "one\ntwo"); assert!(a.field().is_none_or(|f| f.id != "word"));
    a.start_words("title".into()); shell(&mut a); assert!(!a.field().expect("the title").lines, "one line is one line");
}
#[test] fn where_no_photo_hangs_yet_there_is_a_letter_and_you_are_told_you_can_hang_one() {
    for (year, _) in eras() { let (mut a, _) = dressed(year, 1470.0, 849.0); a.house.rooms[0].name = "เฟิร์น".into(); a.house.rooms[0].face = String::new(); a.web.rev += 1; rest(&mut a); let b = a.worn(0).expect("a page"); let asks = |a: &mut App| a.cast_of(0, b, true).is_some_and(|c| c.none.values().any(|v| v.1)); assert!(asks(&mut a), "{year}"); a.act(Act::Done); rest(&mut a); assert!(!asks(&mut a), "{year}: nobody else is asked"); let c = a.cast_of(0, b, true).expect("a cast"); assert!(c.none.values().all(|v| v.0 == "ฟ") && (!c.none.is_empty() || !c.hide.is_empty()), "{year}"); }
}
#[test] fn a_long_name_is_written_whole() {
    for (year, w, h) in eras().iter().flat_map(|e| [(e.0, 1470.0, 849.0), (e.0, 402.0, 874.0)]) { for name in ["ภัทรวดี สุวรรณศรี", "Mina Park"] {
        let (mut a, _) = dressed(year, w, h); a.act(Act::Done); a.house.rooms[0].name = name.into(); a.web.rev += 1; rest(&mut a); a.boards(); let said: Vec<String> = a.spoken().into_iter().map(|s| s.words.replace('\n', " ")).collect(); let first = name.split(' ').next().expect("a name");
        assert!(said.iter().any(|s| s.contains(name)), "{year} {w}: {name}"); for s in &said { assert!(!(s.contains(&first[..3]) && s.contains('…')), "{year} {w}: {s}"); }
    } }
}
#[test] fn words_keep_the_size_of_their_letters_while_they_grow() {
    let (mut a, _) = dressed("2009", 1470.0, 849.0); a.act(Act::Dressing(Do::Words)); shell(&mut a); a.typed("hi", false); let one = mine(&a).things[0].w; a.typed("hi hi hi hi", false); let four = mine(&a).things[0].w; assert!(four > one * 2.5, "{one} {four}"); a.typed("hi", true); shell(&mut a); assert!((mine(&a).things[0].w - one).abs() < 2.0); assert_eq!(mine(&a).things.len(), 1);
}
fn no(word: &str, op: &Value) -> bool { op.to_string().contains(word) }
/// The server as it is, but `word` may not be written.
fn serve_but(t: &mut There, a: &mut App, word: &str) { for _ in 0..12 { for _ in 0..30 { a.tick(1.0 / 60.0); } let asks = a.asks(); for x in &asks { match x { Ask::Focus => a.is_typing(true), Ask::Blur => a.is_typing(false), _ => {} } } let all: Vec<_> = calls(&asks).into_iter().filter(|c| c.2.starts_with("/api/me/page")).collect(); if all.is_empty() { continue; } for c in all { let (s, v) = if no(word, &c.3["ops"]) { (400, json!({ "error": { "code": "cannot_post", "about": "slur", "word": word, "message": "no", "fields": { "ops": "no" } } })) } else { t.one(&c.1, &c.2, c.3) }; a.answer(c.0, s, &v.to_string()); } } }
#[test] fn what_may_not_be_written_comes_back_to_whoever_wrote_it_with_the_reason() {
    let (mut a, mut t) = dressed("2001", 1470.0, 849.0); a.start_words("city".into()); shell(&mut a); a.typed("BADWORD town", true); shell(&mut a); a.act(Act::Done); serve_but(&mut t, &mut a, "BADWORD"); assert!(t.page.words.is_empty()); assert!(a.dressing(), "in the hand again"); a.frame(); assert_eq!(a.field().map(|f| f.text), Some("BADWORD town".into()), "what was typed is there to be mended"); a.boards(); assert!(a.spoken().iter().any(|s| s.words.contains("มีคำที่ใช้ตรงนี้ไม่ได้")), "beside it too");
    a.typed("nice town", true); shell(&mut a); a.act(Act::Done); serve_but(&mut t, &mut a, "BADWORD"); assert_eq!(t.page.words["city"], "nice town"); same(&a, &t, "mended");
    // the same again is not asked for again: nobody is kept from leaving
    a.act(Act::Dress); a.start_words("age".into()); shell(&mut a); a.typed("BADWORD", true); shell(&mut a); a.act(Act::Done); serve_but(&mut t, &mut a, "BADWORD"); assert!(a.dressing()); a.act(Act::Done); serve_but(&mut t, &mut a, "BADWORD"); assert!(!a.dressing()); same(&a, &t, "without it");
    // new words, and a link
    a.act(Act::Dress); a.act(Act::Dressing(Do::Words)); shell(&mut a); a.typed("BADWORD!", true); shell(&mut a); a.act(Act::Done); serve_but(&mut t, &mut a, "BADWORD"); a.frame(); assert_eq!(a.field().map(|f| f.text), Some("BADWORD!".into())); a.typed("hello!", true); shell(&mut a); a.act(Act::Done); serve_but(&mut t, &mut a, "BADWORD"); assert_eq!(t.page.things.iter().map(|t| t.text.as_str()).collect::<Vec<_>>(), ["hello!"]); same(&a, &t, "one, not two");
    a.act(Act::Dress); does(&mut a, Do::Open(Tray::Link)); a.texts.insert("link", "BADWORD.example.com".into()); a.texts.insert("linkname", "mine".into()); does(&mut a, Do::Stick); a.act(Act::Done); serve_but(&mut t, &mut a, "BADWORD"); assert!(a.web.dress.tray == Tray::Link && a.text("link").contains("BADWORD") && a.text("linkname") == "mine"); same(&a, &t, "it is not on the page");
}
#[test] fn one_refused_thing_does_not_take_the_others_with_it() {
    let (mut a, mut t) = dressed("2001", 1470.0, 849.0); let ops: Vec<Op> = [("city", "one"), ("age", "BADWORD"), ("wants", "three")].iter().map(|(s, w)| Op::Say { slot: (*s).into(), text: Some((*w).into()) }).collect(); a.does_to_page(ops); a.act(Act::Done); serve_but(&mut t, &mut a, "BADWORD"); assert_eq!((t.page.words.get("city").map(String::as_str), t.page.words.get("age"), t.page.words.get("wants").map(String::as_str)), (Some("one"), None, Some("three")));
}
#[test] fn new_words_are_nobodys_before_they_are_written() {
    let (mut a, mut t) = dressed("2014", 1470.0, 849.0); let n = t.sent.len(); a.act(Act::Dressing(Do::Words)); shell(&mut a); t.answer(&mut a); assert_eq!((t.sent.len(), mine(&a).things.len()), (n, 1), "seen here and nowhere else"); let b = opened_again(&a); assert!(mine(&b).things.is_empty(), "and not kept");
    a.act(Act::Dressing(Do::Face(3))); a.typed("สวัสดี", false); let mut b = opened_again(&a); a.typed("สวัสดี", true); shell(&mut a); t.serve(&mut a); assert_eq!(t.sent.len(), n + 1, "one thing done, sent once"); assert!(!t.page.things[0].face.is_empty()); same(&a, &t, "there"); step(&mut a, &mut t, Do::Undo); assert!(mine(&a).things.is_empty(), "one step back"); b.show(Place::Page(0)); b.act(Act::Dress); rest(&mut b); assert_eq!(mine(&b).things.len(), 1, "closed in the middle of it, it is there");
    a.act(Act::Dressing(Do::Words)); shell(&mut a); a.act(Act::Done); assert!(mine(&a).things.is_empty());
}
#[test] fn whoever_signs_out_leaves_nothing_but_what_was_not_sent() {
    let me = json!({ "id": "01a-me", "username": "me", "displayName": "Me" }); let (mut a, mut t) = dressed("2009", 1470.0, 849.0); does(&mut a, Do::Sticker(0)); t.serve(&mut a); a.leave(); let s = a.saved(); assert!(!s.contains("01a-me") && a.house.wore.is_empty() && a.house.left.is_empty(), "the server has all of it");
    a.move_in(&me); a.heard_profile(json!({ "theme": { "era": t.page } })); a.show(Place::Page(0)); a.act(Act::Dress); t.serve(&mut a); does(&mut a, Do::Sticker(1)); let n = t.page.things.len(); a.start_words("city".into()); shell(&mut a); a.typed("ทะเล", false); a.leave(); assert!(a.house.tries.contains_key("01a-me") && a.house.left.is_empty()); let mut b = opened_again(&a); b.move_in(&me); t.answer(&mut b); assert!(!b.house.rooms[0].era.as_ref().is_some_and(|e| e.words.contains_key("city")), "nobody was shown it"); b.show(Place::Page(0)); b.act(Act::Dress); t.answer(&mut b); assert_eq!(mine(&b).words["city"], "ทะเล"); t.serve(&mut b); assert_eq!((t.page.things.len(), t.page.words["city"].as_str()), (n + 1, "ทะเล")); same(&b, &t, "it went the next time");
    // said to be done without a line: that is owed, and goes when they are back
    does(&mut b, Do::Sticker(2)); b.act(Act::Done); b.leave(); assert!(b.house.left.contains_key("01a-me") && b.house.tries.is_empty()); let mut c = opened_again(&b); c.move_in(&me); t.answer(&mut c); assert_eq!(t.page.things.len(), n + 2); same(&c, &t, "and that too"); c.leave(); assert!(c.house.wore.is_empty() && c.house.left.is_empty());
}
#[test] fn a_song_is_one_step_with_its_player() {
    let (mut a, mut t) = dressed("2014", 1470.0, 849.0); let song = |a: &mut App, url: &str| { does(a, Do::Open(Tray::Song)); a.texts.insert("tunename", "ฝน".into()); a.texts.insert("tune", url.into()); does(a, Do::Play); }; song(&mut a, "example.com/rain.mp3"); t.serve(&mut a); assert!(t.page.song.is_some()); assert_eq!((t.sent.len(), t.page.things.iter().filter(|t| t.kind == Kind::Song).count()), (1, usize::from(!a.worn(0).unwrap().parts.iter().any(|p| p.id == "song")))); same(&a, &t, "there"); step(&mut a, &mut t, Do::Undo); assert!(mine(&a).song.is_none() && mine(&a).things.is_empty(), "one step back");
    t.serve(&mut a); song(&mut a, "javascript:alert(1)"); assert!(mine(&a).song.is_none_or(|s| s.url.is_empty()) , "that leads nowhere"); assert!(a.missing().is_some());
}
/// Phones and a small tablet, held in the hand.
const HANDS: [(f32, f32); 4] = [(375.0, 667.0), (402.0, 874.0), (744.0, 1133.0), (834.0, 1210.0)];
fn by_hand(year: &str, w: f32, h: f32) -> (App, There) { let (mut a, t) = dressed(year, w, h); a.fingers(true); for _ in 0..3 { rest(&mut a); } a.tick(2.0); a.frame(); (a, t) }
#[test] fn nothing_to_press_while_dressing_is_smaller_than_a_thumb() {
    let mut small = vec![]; for (year, _) in eras() { for (w, h) in HANDS { for tray in [Tray::None, Tray::Years, Tray::Stickers, Tray::Link, Tray::Song] {
        let (mut a, _) = by_hand(year, w, h); if tray == Tray::None { does(&mut a, Do::Sticker(0)); does(&mut a, Do::Open(Tray::None)); a.boards(); a.frame(); } else { does(&mut a, Do::Open(tray)); }
        for d in a.hits.iter().filter(|d| matches!(d.act, Act::Dressing(k) if !matches!(k, Do::Take(_))) || d.act == Act::Done) {
            // what is cut off by the side of the window is reached by pushing the row along
            let cut = d.c[0] + d.half[0] >= w - 1.0 || d.c[0] - d.half[0] <= 1.0; let (x, y) = (d.half[0] * 2.0, d.half[1] * 2.0); if (x < 44.0 && !cut) || y < 44.0 {
                // (a finger beside a button is on it, as far as twelve points away)
                let p = [[0.0, -21.5], [0.0, 21.5], [-21.5, 0.0], [21.5, 0.0]].map(|o| [d.c[0] + o[0], d.c[1] + o[1]]); let gone = p.iter().filter(|p| (0.0..w).contains(&p[0]) && (0.0..h).contains(&p[1]) && a.aim(**p) != d.act).count(); if gone > 0 { small.push(format!("{year} {w}x{h} {tray:?}: {:?} is {x:.0} by {y:.0}", d.act)); } } }
    } } }
    small.sort(); small.dedup(); assert!(small.is_empty(), "{} of them: {small:#?}", small.len());
}
#[test] fn a_finger_on_the_page_scrolls_it_and_changes_nothing() {
    for (year, _) in eras() { for (w, h) in HANDS { for x in [0.2, 0.5, 0.8] {
        let (mut a, t) = by_hand(year, w, h); if a.end(0) <= 40.0 { continue; } let was = a.down_to(0); a.down(w * x, h * 0.62); for i in 1..=12 { a.moved(w * x, h * 0.62 - 15.0 * i as f32); a.tick(1.0 / 60.0); a.frame(); } a.up(); assert!(a.down_to(0) > was + 20.0, "{year} {w}x{h} at {x}: the page stands still"); rest(&mut a); same(&a, &t, "a page that is only looked at");
        // held long enough it is in the hand, and the page stays where it is
        let (mut a, _) = by_hand(year, w, h); let was = a.down_to(0); a.down(w * 0.5, h * 0.4); for _ in 0..50 { a.tick(1.0 / 60.0); } a.frame(); if a.press.is_some_and(|p| p.mode == Drag::Hand) { a.moved(w * 0.5 + 40.0, h * 0.4 + 30.0); a.up(); assert_eq!(a.down_to(0), was, "{year} {w}x{h}"); let e = mine(&a); assert_eq!((e.moved.len(), e.phone.len()), (0, 1), "{year} {w}x{h}"); }
    } } }
}
#[test] fn two_fingers_move_turn_and_size_what_is_between_them() {
    for (w, h) in HANDS { let (mut a, mut t) = by_hand("2014", w, h); does(&mut a, Do::Sticker(0)); does(&mut a, Do::Open(Tray::None)); t.serve(&mut a); let sent = t.sent.len(); let (first, was) = (mine(&a).things[0].clone(), here(&a)); let c = at(&a, &was.id);
        // the second finger comes down, they go apart to twice as far, a quarter of a right angle round, and thirty to the right
        a.down(c[0] - 30.0, c[1]); assert!(a.pinch([c[0] - 30.0, c[1]], [c[0] + 30.0, c[1]]), "{w}"); let turn = 0.4f32; for i in 1..=10 { let f = i as f32 / 10.0; let (r, d, m) = (turn * f, 30.0 + 30.0 * f, 30.0 * f); let o = [r.cos() * d, r.sin() * d]; assert!(a.pinch([c[0] + m - o[0], c[1] - o[1]], [c[0] + m + o[0], c[1] + o[1]])); a.tick(1.0 / 60.0); a.frame(); } a.up(); rest(&mut a); t.serve(&mut a);
        let now = here(&a); assert!((now.w / was.w - 2.0).abs() < 0.02, "{w}: {} {}", was.w, now.w); assert!((now.r - was.r - turn).abs() < 0.02, "{w}: {} {}", was.r, now.r); let e = at(&a, &was.id); assert!((e[0] - c[0] - 30.0).abs() < 1.5 && (e[1] - c[1]).abs() < 1.5, "{w}: {c:?} {e:?}");
        assert_eq!(t.sent.len(), sent + 1, "one step"); same(&a, &t, "there"); step(&mut a, &mut t, Do::Undo); assert_eq!(mine(&a).things[0], first);
        // where there is nothing for two, the first finger goes on alone
        a.act(Act::Done); rest(&mut a); a.down(w * 0.5, h * 0.6); assert!(!a.pinch([w * 0.5, h * 0.6], [w * 0.5 + 60.0, h * 0.6])); a.up(); assert_eq!(mine(&a).things[0], first);
    }
}
#[test] fn a_small_thing_is_taken_by_a_finger_beside_it() {
    let (mut a, _) = by_hand("2014", 402.0, 874.0); does(&mut a, Do::Sticker(0)); let id = mine(&a).things[0].id.clone(); a.shrink(&id); let c = at(&a, &id); a.fingers(true); assert_eq!(a.meant_at([c[0] + 18.0, c[1] + 18.0]).as_deref(), Some(id.as_str())); a.fingers(false); assert_ne!(a.meant_at([c[0] + 18.0, c[1] + 18.0]).as_deref(), Some(id.as_str()), "a mouse is exact");
}
/// Dressing opens places nobody filled. What the year has written in some of them ("BFFz 4eva" in 2007, a poem in 1998) nobody else sees, so it is not shown as if they did: the place asks, and is faint.
#[test] fn what_you_see_while_dressing_is_what_others_see_or_it_asks() {
    for (year, never) in [("1998", vec!["The Rose That", "I planted"]), ("2001", vec!["which phone", "i hate being found"]), ("2007", vec!["BFFz"]), ("2014", vec!["me at 10pm", "anyone else awake", "not a chapter"])] { for (w, h) in [(1470.0, 7000.0), (402.0, 7000.0)] {
        let (mut a, _) = dressed(year, w, h); a.boards(); let said: Vec<String> = a.spoken().into_iter().map(|s| s.words).collect(); for t in &never { assert!(!said.iter().any(|s| s.contains(t)), "{year} {w}: {t}"); } assert!(said.iter().any(|s| s.contains("เขียนตรงนี้")), "{year} {w}: it asks");
    } }
    let how = |a: &mut App| { let z = a.zoom_of(0); let p = at(a, "glitter"); let top = a.view()[0]; a.web.seen[&0].1.iter().filter(|t| matches!(t.quad.a[0] as i32, 15 | 16)).filter(|t| (t.quad.a[1] * z - p[0]).abs() < 50.0 && (t.quad.a[2] * z + top - p[1]).abs() < 14.0).map(|t| t.quad.b[3]).fold(0.0, f32::max) };
    for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] {
        let (mut a, _) = dressed("2007", w, h); a.show_there("glitter"); rest(&mut a); a.frame(); let k = how(&mut a); assert!(k > 0.2 && k < 0.6, "{w}: {k}, only there to be filled"); assert_eq!(a.says_now("glitter"), "", "and one begins with nothing");
        a.start_words("glitter".into()); shell(&mut a); a.typed("my crew", true); shell(&mut a); rest(&mut a); a.show_there("glitter"); rest(&mut a); a.frame(); let k = how(&mut a); assert!(k > 0.9, "{w}: {k}, written");
        a.start_words("glitter".into()); shell(&mut a); a.typed("", true); shell(&mut a); assert!(mine(&a).words.is_empty(), "taken away again it asks again");
    }
}

#[path = "tests_theirs.rs"] mod theirs;
/// A name is enough: whoever has a song of that name on UG COLDTER is shown, and one of them is chosen.
#[test] fn a_song_is_found_by_its_name() {
    for (w, h) in [(402.0, 874.0), (1470.0, 849.0)] {
        let (mut a, mut t) = dressed("2009", w, h); does(&mut a, Do::Open(Tray::Song)); a.frame(); a.texts.insert("tunename", "สวยจัง".into()); a.asks(); does(&mut a, Do::Play); let q = calls(&a.asks()).into_iter().find(|c| c.2.starts_with("/api/listen/ug?q=")).expect("looked for"); assert!(mine(&a).song.is_none());
        a.answer(q.0, 200, &json!({ "results": [{ "title": "สวยจัง", "by": "Flahar", "link": "https://ug.coldter.com/track/QDqneN" }, { "title": "ที่อื่น", "by": "x", "link": "https://example.com/what" }, { "title": "สวยจัง (สด)", "by": "", "link": "https://ug.coldter.com/track/b" }] }).to_string()); a.boards(); let said = a.spoken(); assert!(said.iter().any(|s| s.words.contains("Flahar")) && !said.iter().any(|s| s.words.contains("ที่อื่น")), "{w}: only what is a song");
        for s in said.iter().filter(|s| s.words.contains("สวยจัง")) { assert!(s.at[1] + s.at[3] <= h && s.at[0] + s.at[2] <= w, "{w}: {s:?}"); } press(&mut a, Act::Dressing(Do::Found(0))); assert_eq!(mine(&a).song.map(|s| (s.title, s.by, s.url)), Some(("สวยจัง".into(), "Flahar".into(), "https://ug.coldter.com/track/QDqneN".into()))); assert_eq!(a.web.dress.tray, Tray::None); t.serve(&mut a); same(&a, &t, "2009");
    }
}
