//! What happened to you: it comes in one piece, grows, is seen, and leads to what it is about.
use super::first_screen::{home, long, paths};
use super::*;
use super::super::{over::Over, shelf::Shelf};

/// Signed in, with two that they have not looked at.
fn in_house(w: f32, h: f32) -> App { let mut a = open(sample(), w, h); a.asks(); a.move_in_as(&long(1)); let c = paths(&mut a); let q = c.iter().find(|c| c.1 == "/api/home").expect("the first screen").0; let mut d = home(); d["notes"] = json!({ "new": 2 }); a.answer(q, 200, &d.to_string()); a.socket(true); rest(&mut a); a.asks(); a }
fn note(id: &str, kind: &str, who: &[usize], at: i64, new: bool, more: Value) -> Value { let mut v = json!({ "id": id, "kind": kind, "who": who.iter().map(|k| person(&long(*k), &format!("N{k}"))).collect::<Vec<_>>(), "n": who.len(), "at": at, "new": new }); for (k, x) in more.as_object().expect("an object") { v[k] = x.clone(); } v }
/// One of every kind there is.
fn all_kinds() -> Vec<Value> {
    let (post, crew, room) = (json!({ "id": long(50), "still": null, "text": "from home" }), json!({ "id": "cr-1", "handle": "night", "name": "ยังไม่นอน" }), json!({ "id": "t-1", "name": "ดึกๆ" }));
    vec![note("a", "like", &[2, 4], MS - 1_000, true, json!({ "post": post })), note("b", "comment", &[2], MS - 2_000, true, json!({ "post": post, "text": "hello there" })), note("c", "reply", &[2], MS - 3_000, false, json!({ "post": post, "text": "again" })), note("d", "named", &[2], MS - 4_000, false, json!({ "crew": crew, "room": room, "text": "@me" })), note("e", "named", &[2], MS - 5_000, false, json!({ "post": post, "text": "@me" })), note("f", "friend", &[2], MS - 6_000, false, json!({})), note("g", "asks", &[4], MS - 7_000, false, json!({})), note("h", "wall", &[2], MS - 8_000, false, json!({ "text": "hi" })), note("i", "top", &[2], MS - 9_000, false, json!({})), note("j", "crew_ask", &[4], MS - 10_000, false, json!({ "crew": crew })), note("k", "crew_in", &[2], MS - 11_000, false, json!({ "crew": crew })), note("l", "crew_rank", &[2], MS - 12_000, false, json!({ "crew": crew, "rank": { "id": "r", "name": "ยาม" } })), note("m", "crew_post", &[2], MS - 13_000, false, json!({ "crew": crew, "post": post }))]
}
/// Goes there and gives them these; what is asked of the server after that.
fn look(a: &mut App, list: Vec<Value>, new: u32) -> Vec<(u32, String, String, Value)> { a.act(Act::Notes); shell(a); rest(a); let c = calls(&a.asks()); let q = c.iter().find(|c| c.2 == "/api/notes").unwrap_or_else(|| panic!("asked once: {c:?}")).0; assert_eq!(c.iter().filter(|c| c.2.starts_with("/api/notes")).count(), 1); a.answer(q, 200, &json!({ "notes": list, "new": new }).to_string()); rest(a); calls(&a.asks()) }
fn told(a: &mut App, t: &str) -> bool { a.frame(); a.spoken().iter().any(|s| s.words.contains(t)) }
fn seen(c: &[(u32, String, String, Value)]) -> Vec<Value> { c.iter().filter(|c| c.2 == "/api/notes/seen").map(|c| c.3["at"].clone()).collect() }
fn news(a: &App) -> Vec<bool> { a.news.list.iter().map(|b| b.new).collect() }

#[test] fn the_number_goes_when_it_was_looked_at_and_the_new_ones_stay_apart_until_they_leave() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = in_house(w, h); assert_eq!(a.news_n(), 2, "the first screen says how many"); assert!(a.spoken().iter().any(|s| s.kind == "button" && s.words == "แจ้งเตือน, 2"), "a number alone says nothing: {w}"); let c = look(&mut a, all_kinds(), 2);
        assert_eq!(seen(&c), [json!(MS - 1_000)], "up to the newest of them, once"); assert_eq!(a.news_n(), 0); assert_eq!(news(&a)[..3], [true, true, false]); assert!(told(&mut a, "ก่อนหน้านี้")); rest(&mut a); assert!(seen(&calls(&a.asks())).is_empty());
        // somebody's page from there, and back: they are still the new ones
        a.act(Act::Note(5)); rest(&mut a); assert!(a.place.paged()); a.back(); rest(&mut a); assert_eq!((a.place, news(&a)[0]), (Place::Notes, true)); a.show(Place::Feed); rest(&mut a); a.act(Act::Notes); rest(&mut a); assert!(!news(&a).contains(&true)); assert!(!told(&mut a, "ก่อนหน้านี้"));
    }
}
#[test] fn what_grows_comes_on_top_and_stands_there_once() {
    let mut a = in_house(1470.0, 849.0); say(&mut a, "NOTE", json!({ "note": note("a", "like", &[2], MS, true, json!({})), "new": 3 })); assert_eq!((a.news_n(), a.news.list.len()), (3, 0), "nobody has looked yet: it is asked for then"); a.asks();
    look(&mut a, all_kinds(), 3); let more = note("f", "friend", &[4], MS, true, json!({})); a.show(Place::Feed); rest(&mut a); say(&mut a, "NOTE", json!({ "note": more, "new": 1 })); rest(&mut a); assert_eq!(a.news_n(), 1); assert_eq!((a.news.list.len(), a.news.list[0].id.as_str(), a.news.list.iter().filter(|b| b.id == "f").count()), (13, "f", 1));
    // looked at on another machine
    say(&mut a, "NOTES_SEEN", json!({ "at": MS, "new": 0 })); assert_eq!((a.news_n(), news(&a).contains(&true)), (0, false));
    // and while it is open it is seen as it comes
    a.act(Act::Notes); rest(&mut a); a.asks(); say(&mut a, "NOTE", json!({ "note": note("z", "wall", &[2], MS + 5, true, json!({ "text": "now" })), "new": 1 })); rest(&mut a); assert_eq!(seen(&calls(&a.asks())), [json!(MS + 5)]); assert!(a.news_n() == 0 && told(&mut a, "now"));
}
#[test] fn older_ones_come_as_one_goes_down_and_end() {
    let mut a = in_house(390.0, 844.0); let some = |from: usize| (from..from + 30).map(|k| note(&format!("n{k}"), "friend", &[2], MS - k as i64 * 1_000, false, json!({}))).collect::<Vec<_>>(); look(&mut a, some(0), 0); for _ in 0..30 { a.slide(Pane::Notes, [0.0, -120.0]); a.frame(); }
    let c = calls(&a.asks()); let q: Vec<_> = c.iter().filter(|c| c.2.starts_with("/api/notes")).collect(); assert_eq!(q.len(), 1, "{c:?}"); assert_eq!(q[0].2, format!("/api/notes?before={}", MS - 29_000)); a.answer(q[0].0, 200, &json!({ "notes": some(29), "new": 0 }).to_string()); assert_eq!(a.news.list.len(), 59, "one was there already");
    for _ in 0..60 { a.slide(Pane::Notes, [0.0, -120.0]); a.frame(); } let q = calls(&a.asks())[0].0; a.answer(q, 200, r#"{"notes":[],"new":0}"#); for _ in 0..60 { a.slide(Pane::Notes, [0.0, -120.0]); a.frame(); } assert!(calls(&a.asks()).is_empty(), "there is no more");
}
#[test] fn every_kind_says_what_it_is_everywhere() {
    for (w, h) in [(1470.0, 849.0), (760.0, 400.0), (390.0, 844.0), (320.0, 568.0)] { for lang in ["th", "en"] { for quiet in [0, 2] {
        let mut a = in_house(w, h); a.manner(lang, true); a.house.quiet = quiet; look(&mut a, all_kinds(), 2); let thai = |t: &str| t.chars().any(|c| ('\u{e01}'..='\u{e5b}').contains(&c));
        for b in a.news.list.clone() { let t = a.deed_of(&b); assert!(!t.is_empty(), "{}", b.kind); if lang == "en" { assert!(!thai(&t.replace("ยังไม่นอน", "").replace("ดึกๆ", "").replace("ยาม", "")), "{t}"); } }
        for k in 0..13 { let mut there = false; for _ in 0..60 { if spot(&a, Act::Note(k)).is_some() { there = true; break; } a.slide(Pane::Notes, [0.0, -60.0]); a.frame(); } assert!(there, "{k} at {w}x{h}"); } for x in &a.hits { if matches!(x.act, Act::Note(_)) { assert!(x.c[0] - x.half[0] >= 0.0 && x.c[0] + x.half[0] <= w); } }
    } } }
}
#[test] fn each_leads_to_what_it_is_about() {
    let vex = |a: &App| Place::Page(who(a, &long(2))); let at = |k: usize| { let mut a = in_house(390.0, 844.0); look(&mut a, all_kinds(), 2); a.act(Act::Note(k)); shell(&mut a); rest(&mut a); a };
    for k in [0, 1, 2, 4, 12] { let a = at(k); let Place::Post(n) = a.place else { panic!("{k} leads to {:?}", a.place) }; assert_eq!(a.house.known[n as usize], long(50)); } for k in [5, 8] { let a = at(k); assert_eq!(a.place, vex(&a), "{k}"); } assert_eq!(at(6).place, Place::People); let a = at(7); assert!(a.place == Place::Page(0) && matches!(a.over, Some(Over::Shelf(0, Shelf::Book))));
    // a crew that is not here yet is asked for
    for k in [3, 9, 10, 11] { let mut a = in_house(390.0, 844.0); look(&mut a, all_kinds(), 2); a.act(Act::Note(k)); assert!(paths(&mut a).iter().any(|c| c.1 == "/api/crew-invites/cr-1"), "{k}"); }
    // what one does there is a way back
    let mut a = at(5); a.back(); rest(&mut a); assert_eq!(a.place, Place::Notes);
}
#[test] fn a_post_that_is_not_here_is_asked_for_first_and_one_that_is_gone_says_so() {
    let far = json!({ "id": long(77), "still": null, "text": "far" }); let ask = || { let mut a = in_house(390.0, 844.0); look(&mut a, vec![note("a", "comment", &[2], MS, false, json!({ "post": far, "text": "x" }))], 0); press(&mut a, Act::Note(0)); rest(&mut a); a };
    let get = |a: &mut App| paths(a).into_iter().find(|c| c.1 == format!("/api/posts/{}", long(77))).expect("asked for"); let there = json!({ "post": { "id": long(77), "author": person(&long(2), "Vex"), "caption": "from far", "media": [], "likeCount": 0, "commentCount": 0, "likedByMe": false, "createdAt": MS - 60_000 } }).to_string();
    let mut a = ask(); let q = { a.act(Act::Note(0)); get(&mut a).0 }; a.answer(q, 200, &there); rest(&mut a); assert!(matches!(a.place, Place::Post(_)) && told(&mut a, "from far"));
    let mut a = ask(); a.act(Act::Note(0)); let q = get(&mut a).0; a.answer(q, 404, r#"{"error":{"code":"not_found","message":"no"}}"#); assert!(a.place == Place::Notes && a.notice.is_some());
    // somebody who went elsewhere meanwhile is left alone
    let mut a = ask(); a.act(Act::Note(0)); let q = get(&mut a).0; a.act(Act::Tab(Place::People)); rest(&mut a); a.answer(q, 200, &there); rest(&mut a); assert_eq!(a.place, Place::People);
}
#[test] fn somebody_who_wants_to_be_friends_is_answered_right_there() {
    let mut a = in_house(390.0, 844.0); let i = who(&a, &long(4)); a.house.rooms[i].bond = Bond::Asks; look(&mut a, vec![note("g", "asks", &[4], MS, true, json!({}))], 1); let yes = a.yes(i); assert!(spot(&a, yes).is_some() && spot(&a, Act::Refuse(i)).is_some()); press(&mut a, Act::Refuse(i)); rest(&mut a); assert!(a.house.rooms[i].bond == Bond::None && spot(&a, Act::Refuse(i)).is_none(), "once");
}
#[test] fn with_no_connection_it_says_so_and_tries_again() {
    let mut a = in_house(390.0, 844.0); a.act(Act::Notes); rest(&mut a); let q = paths(&mut a).into_iter().find(|c| c.1 == "/api/notes").expect("asked").0; a.answer(q, 0, ""); rest(&mut a); assert!(paths(&mut a).is_empty() && told(&mut a, "ต่อเน็ตไม่ได้")); a.clock(MS + 20_000, 420); rest(&mut a); assert!(paths(&mut a).iter().any(|c| c.1 == "/api/notes"));
    // and nothing of it is somebody else's after signing out
    let mut a = in_house(390.0, 844.0); look(&mut a, all_kinds(), 2); a.act(Act::SignOut); rest(&mut a); assert!(a.news.list.is_empty() && a.news_n() == 0);
}
#[test] fn an_empty_one_says_what_will_be_there() { let mut a = in_house(320.0, 568.0); look(&mut a, vec![], 0); assert!(told(&mut a, "ยังไม่มีอะไร")); assert!(!a.hits.iter().any(|h| matches!(h.act, Act::Note(_)))); }
/// The app's own side does not know which year you are in: a new one brings nothing for it, and nobody has to look after it.
#[test] fn what_happened_and_settings_are_the_apps_own_whatever_you_wear() {
    let seen = |year: &str, p: Place| { let mut a = phone(); a.house.rooms[0].era = Some(Wear { id: year.into(), ..Wear::default() }); a.news_here(); a.news_only_theirs(); a.show(p); rest(&mut a); a.frame().into_iter().flat_map(|s| s.items).map(|i| format!("{:?}", i.quad)).collect::<Vec<_>>() };
    for p in [Place::Notes, Place::Settings(settings::Set::Warren), Place::Settings(settings::Set::Blocked), Place::Settings(settings::Set::Style)] { let one = seen("1998", p); assert!(one.len() > 3, "{p:?}: {}", one.len()); for y in eras().into_iter().map(|e| e.0).chain([""]) { assert!(seen(y, p) == one, "{p:?} is another one for somebody in {y:?}"); } }
}
#[test] fn what_somebody_did_is_never_cut() {
    for (w, h) in [(320.0, 568.0), (375.0, 667.0), (402.0, 874.0), (760.0, 700.0), (1440.0, 860.0)] { for lang in ["th", "en"] {
        let mut a = open(sample(), w, h); a.manner(lang, false); a.news_here(); a.show(Place::Notes); let mut all = vec![]; for _ in 0..12 { rest(&mut a); a.kit().heard = Some(vec![]); a.frame(); all.extend(a.kit().heard.take().unwrap_or_default().into_iter().map(|h| h.1)); a.slide(Pane::Notes, [0.0, -300.0]); }
        let cut: Vec<_> = all.iter().filter(|t| t.contains('…')).collect(); assert!(cut.is_empty(), "{w} {lang}: {cut:?}"); assert!(all.len() > 40, "{w}: {}", all.len());
    } }
}
/// What a crew is run with is filled in on the app's own side too, whatever its front looks like.
#[test] fn the_forms_of_a_crew_are_the_apps_own_whatever_it_wears() {
    let seen = |year: &str, f: &str| { let mut a = phone(); let i = a.crew_room(0).unwrap(); a.house.rooms[i].era = Some(Wear { id: year.into(), ..Wear::default() }); a.form_shown(f); rest(&mut a); assert!(matches!(a.place, Place::Keep(0, _)) && a.over.is_none(), "{f} is what is looked at"); a.frame().into_iter().flat_map(|s| s.items).map(|i| format!("{:?}", i.quad)).collect::<Vec<_>>() };
    for f in ["crew-menu", "crew-ranks", "crew-rank", "crew-talk", "crew-invite", "crew-rules"] { let one = seen("1998", f); assert!(one.len() > 8, "{f}: {}", one.len()); for (y, _) in eras() { assert!(seen(y, f) == one, "{f} is another one for a crew in {y}"); } }
}
#[test] fn every_form_opens_on_every_window_in_both_languages() {
    for (w, h) in [(320.0, 568.0), (402.0, 874.0), (1440.0, 860.0)] { for lang in ["th", "en"] { let mut a = open(sample(), w, h); a.manner(lang, w > 400.0); for f in suit::trial::FORMS { a.form_shown(f); rest(&mut a); assert!(a.frame().iter().map(|s| s.items.len()).sum::<usize>() > 3, "{f} at {w}"); } } }
}
/// Only what can be seen of a long page is painted.
#[test] fn a_great_many_of_them_cost_no_more_than_a_few() {
    let many = |n: usize| { let mut a = phone(); a.news_many(n); a.show(Place::Notes); rest(&mut a); a.slide(Pane::Notes, [0.0, -900.0]); rest(&mut a); a.frame().iter().map(|s| s.items.len()).sum::<usize>() }; let (few, lots) = (many(40), many(600)); assert!(lots <= few + 4, "{few} for forty, {lots} for six hundred");
}
