//! A crew before there is one: it is looked at, gone about in, made one's own, and never anything real until it is made. And the first minutes of the one that is.
use super::*;
use super::super::crews::{Do, Part};
use super::crews_by_hand::{crew, sent};

/// Signed in, in no crew, and the server knows of these that anybody can see.
fn none(w: f32, h: f32, open: &[Value]) -> App {
    let mut a = inside(); a.resize(w, h, 2.0, [0.0; 2]); a.den.known = true; a.is_typing(false); a.act(Act::Tab(Place::Crews)); rest(&mut a); let q = calls(&a.asks()).into_iter().rfind(|c| c.2.starts_with("/api/crews/find")).expect("asked").0; a.answer(q, 200, &json!({ "crews": open }).to_string()); rest(&mut a); a.asks(); a
}
const WINDOWS: [(f32, f32); 5] = [(1440.0, 860.0), (1100.0, 760.0), (820.0, 700.0), (390.0, 844.0), (320.0, 568.0)];
fn on_it(a: &mut App, what: &str, f: impl Fn(&Act) -> bool) -> Act { a.rolls.retain(|k, _| !matches!(k, Pane::Before(_))); for _ in 0..40 { a.frame(); if let Some(x) = a.before_act(&f).filter(|x| a.hits.iter().any(|h| h.act == *x)) { return x; } a.slide(Pane::Before(0), [0.0, -120.0]); a.slide(Pane::Before(1), [0.0, -60.0]); } panic!("{}: {what} is there to press", a.w) }
fn its(a: &App) -> &House { a.before_house().expect("looked at") }
fn said(a: &App, t: usize) -> usize { its(a).groups[t].talk.len() }

fn words(a: &mut App) -> Vec<String> { rest(a); a.frame(); a.spoken().iter().map(|s| s.words.clone()).collect() }
fn says(a: &mut App, t: &str) -> bool { words(a).iter().any(|s| s.contains(t)) }
fn types(a: &mut App, id: &'static str, t: &str) { a.act(Act::Type(id)); shell(a); a.is_typing(true); a.frame(); assert_eq!(a.field().map(|f| f.id.clone()).as_deref(), Some(id)); a.typed(t, false); rest(a); }

#[test] fn whoever_is_in_none_looks_at_one_and_can_begin_theirs_in_every_window() {
    for (code, lang) in [("th", crate::say::Lang::Thai), ("en", crate::say::Lang::English)] { for (w, h) in WINDOWS { let mut a = none(w, h, &[]); a.manner(code, false); rest(&mut a); assert!(a.no_crew_yet() && a.before_on(), "{w}"); let its_name = its(&a).rooms.last().expect("the crew").name.clone(); for t in [lang.say("ตัวอย่าง"), lang.say("ตั้งแก๊งนี้"), its_name.as_str()] { assert!(says(&mut a, t), "{w}: {t} {:?}", words(&mut a)); }
        assert!(spot(&a, Act::Type("crew-name")).is_some() && spot(&a, Act::Crew(Do::Save)).is_some(), "{w}: the first step is there"); for y in 0..2 { assert!(spot(&a, Act::Crew(Do::Year(y))).is_some(), "{w}: and its years"); }
        // all that can be pressed on it is on it, and none of it is a press on somebody or something of yours
        assert!(!a.hits.iter().any(|h| matches!(h.act, Act::Who(_) | Act::Open(_) | Act::Like(_) | Act::Crew(Do::To(_)))), "{w}"); } }
}
#[test] fn what_is_typed_and_chosen_is_on_it_at_once_and_goes_out_only_when_it_is_made() {
    for (w, h) in WINDOWS { let mut a = none(w, h, &[]); let was = (a.house.rooms.len(), a.house.crews.len(), a.house.posts.len(), a.house.groups.len()); types(&mut a, "crew-name", "ไม่ตื่นสาย"); let c = its(&a).rooms.last().expect("the crew").clone(); assert_eq!((c.name.as_str(), c.face.as_str()), ("ไม่ตื่นสาย", ""), "{w}"); assert!(its(&a).crews[0].about.is_empty(), "what the others said of theirs is not said of yours");
        a.is_typing(false); rest(&mut a); let y = nth("2014"); a.act(Act::Crew(Do::Year(y))); rest(&mut a); assert_eq!(its(&a).rooms.last().and_then(|r| r.era.as_ref()).map(|e| e.id.as_str()), Some("2014")); assert_eq!((a.house.rooms.len(), a.house.crews.len(), a.house.posts.len(), a.house.groups.len()), was, "nothing of it is among what is real"); assert!(sent(&mut a).is_empty(), "{w}: and nobody was told");
        a.act(Act::Crew(Do::Save)); let c = calls(&a.asks()); let (id, _, path, b) = c.into_iter().find(|c| c.1 == "POST").expect("made"); assert_eq!((path.as_str(), b["name"].as_str(), b["year"].as_str(), b["join"].as_str(), b["listed"].as_bool()), ("/api/crews", Some("ไม่ตื่นสาย"), Some("2014"), Some("invite"), Some(false)));
        let mut k = crew(json!(["post", "invite", "rooms"]), true); k["members"] = json!(1); k["faces"] = json!([person("01a-me", "Me")]); a.answer(id, 201, &json!({ "crew": k }).to_string()); rest(&mut a); assert_eq!((a.place, a.text("crew-name").as_str()), (Place::Crew(0), ""), "{w}: one stands in it"); assert!(!a.before_on() && a.den.before.is_none(), "and the other is gone"); a.act(Act::Tab(Place::Crews)); rest(&mut a); assert!(!a.no_crew_yet()); }
}
#[test] fn one_goes_about_in_it_and_nothing_of_that_leaves_the_window() {
    for (w, h) in WINDOWS { let mut a = none(w, h, &[]); a.asks(); let open = on_it(&mut a, "a talk", |x| matches!(x, Act::Open(To::Many(0)))); a.act(open); rest(&mut a); let reads = |a: &mut App| { let heard = words(a).join("\n"); its(a).groups[0].talk.iter().filter(|m| heard.contains(&m.text)).count() }; assert!(reads(&mut a) > 1, "{w}: a talk opens"); let n = said(&a, 0); let t = on_it(&mut a, "where to write", |x| matches!(x, Act::Type("talk"))); a.act(t); shell(&mut a); a.is_typing(true); a.frame(); assert_eq!(a.field().map(|f| f.id.clone()).as_deref(), Some("talk"), "{w}"); a.typed("ขอด้วยถ้วยนึง", true); rest(&mut a); assert!(its(&a).groups[0].talk.iter().any(|m| m.me && m.text == "ขอด้วยถ้วยนึง") && said(&a, 0) > n, "{w}: it is said there");
        a.is_typing(false); assert!(a.house.groups.iter().all(|g| g.talk.iter().all(|m| m.text != "ขอด้วยถ้วยนึง"))); assert!(a.drafts.is_empty()); a.key("escape"); rest(&mut a); assert!(a.before_on() && reads(&mut a) < 2, "{w}: and out of it again");
        // a heart is a heart, and what only a real one can do leads to the making of it
        let like = on_it(&mut a, "a heart", |x| matches!(x, Act::Like(_))); let hearts = |a: &App| its(a).posts.iter().filter(|p| p.liked).count(); let was = hearts(&a); a.act(like); rest(&mut a); assert_ne!(hearts(&a), was, "{w}"); let who = on_it(&mut a, "people", |x| matches!(x, Act::Crew(Do::Part(..)) | Act::Who(_))); a.act(who); assert!(a.notice.is_some(), "{w}: it is said that it is an example"); rest(&mut a); assert!(a.before_on());
        assert!(sent(&mut a).is_empty(), "{w}: nobody heard of any of it"); }
}
#[test] fn its_stories_open_and_close_and_it_rests_when_all_was_said() {
    for (w, h) in WINDOWS { let mut a = none(w, h, &[]); let t = on_it(&mut a, "a story", |x| matches!(x, Act::Crew(Do::Tale(..)))); a.act(t); rest(&mut a); let shut = a.before_act(|x| matches!(x, Act::Shut)).expect("open"); assert!(spot(&a, shut).is_some() || a.hits.iter().any(|h| h.act == shut), "{w}"); a.key("escape"); rest(&mut a); assert!(a.before_on() && !a.before_open(), "{w}: and shut again");
        for _ in 0..1200 { a.tick(1.0 / 60.0); } let n = said(&a, 0); a.frame(); a.asks(); let mut busy = 0; for _ in 0..600 { if a.tick(1.0 / 60.0) { busy += 1; } } assert_eq!((said(&a, 0), busy), (n, 0), "{w}: nothing goes on by itself"); assert_eq!(n, 6 + 2, "{w}: what they said meanwhile is there"); }
}
#[test] fn an_open_door_and_an_invitation_come_before_an_example() {
    let mut k = crew(json!([]), false); for f in ["me", "rooms"] { k.as_object_mut().expect("a crew").remove(f); } k["id"] = json!("cr-5"); k["join"] = json!("open"); k["name"] = json!("ใครก็ได้");
    for (w, h) in WINDOWS { let mut a = none(w, h, &[k.clone()]); assert!(says(&mut a, "ประตูเปิดอยู่") && says(&mut a, "ใครก็ได้"), "{w}"); assert_eq!(says(&mut a, "ตัวอย่าง"), w >= 1080.0, "{w}: beside it where there is room, else in its place"); a.act(Act::Crew(Do::New)); rest(&mut a); assert_eq!(a.place, if w >= 1080.0 { Place::Crews } else { Place::Keep(usize::MAX, Part::Make) }); assert!(a.before_on() && says(&mut a, "ตัวอย่าง"), "{w}: a new one is made on the same page"); if a.place != Place::Crews { a.act(Act::Back); rest(&mut a); } assert_eq!(a.place, Place::Crews); }
    // the link somebody sent lies in a chat, and is found there
    let mut a = none(390.0, 844.0, &[]); let v = who(&a, "01a-vex"); let site = a.net.site.clone(); let to = To::One(v); a.act(Act::Tab(Place::Chats)); rest(&mut a); a.house.talk_mut(to).push(Msg { id: "i1".into(), when: 5, text: format!("{}/crew/abcd23", if site.is_empty() { play::HOME.to_string() } else { site }), ..Msg::default() }); a.asks(); a.act(Act::Tab(Place::Crews)); rest(&mut a); let c = calls(&a.asks()); let q = c.iter().find(|c| c.2 == "/api/crew-invites/abcd23").unwrap_or_else(|| panic!("asked what it leads to {c:?}")).0; a.answer(q, 200, &json!({ "crew": k }).to_string()); rest(&mut a);
    assert_eq!(a.asked_in().map(|c| c.1).as_deref(), Some("abcd23")); assert!(says(&mut a, "ชวนคุณเข้าแก๊งนี้") && a.den.asker == Some(v)); let (c, _) = a.asked_in().expect("asked"); a.asks(); a.act(Act::Crew(Do::Join(c))); let s = sent(&mut a); assert!(s.iter().any(|c| c.0 == "PUT" && c.2["code"] == json!("abcd23")), "{s:?}");
}
#[test] fn looking_for_one_says_what_became_of_it_and_a_link_goes_where_it_leads() {
    for (w, h) in WINDOWS { let mut a = none(w, h, &[]); if spot(&a, Act::Type("crew-find")).is_none() { a.act(Act::Crew(Do::Find)); shell(&mut a); rest(&mut a); } types(&mut a, "crew-find", "นกฮูก"); assert!(!says(&mut a, "ไม่เจอแก๊งชื่อ"), "{w}: not before it is known"); let q = calls(&a.asks()).into_iter().rfind(|c| c.2.starts_with("/api/crews/find?q=%")).expect("looked for").0; a.answer(q, 200, r#"{"crews":[]}"#); assert!(says(&mut a, "ไม่เจอแก๊งชื่อ “นกฮูก”"), "{w}: {:?}", words(&mut a));
        a.act(Act::Crew(Do::Called)); rest(&mut a); assert_eq!((a.text("crew-name").as_str(), a.text("crew-find").as_str()), ("นกฮูก", ""), "{w}"); assert!(a.before_on());
        a.is_typing(false); if spot(&a, Act::Type("crew-find")).is_none() { a.act(Act::Crew(Do::Find)); shell(&mut a); rest(&mut a); } a.asks(); let site = if a.net.site.is_empty() { play::HOME.to_string() } else { a.net.site.clone() }; types(&mut a, "crew-find", &format!("มาๆ {site}/crew/zz9")); let c = calls(&a.asks()); assert!(c.iter().any(|c| c.2 == "/api/crew-invites/zz9"), "{w}: {c:?}"); assert_eq!(a.text("crew-find"), ""); }
}
#[test] fn a_new_crew_waits_for_its_first_picture_and_a_friend_is_asked_with_one_press() {
    for (w, h) in WINDOWS { let mut a = inside(); a.resize(w, h, 2.0, [0.0; 2]); let mut k = crew(json!(["post", "invite", "rooms"]), true); k["here"] = json!(1); k["members"] = json!(1); k["asks"] = json!(0); k["faces"] = json!([person("01a-me", "Me")]); for r in k["rooms"].as_array_mut().expect("rooms") { r["last"] = Value::Null; r["here"] = json!([]); } say(&mut a, "CREW", json!({ "crew": k })); let pal = "0190eeee-0000-7000-8000-000000000009"; a.house.rooms.push(Room { id: pal.into(), name: "นิด".into(), handle: "nid".into(), bond: Bond::Friend, ..Room::default() }); a.stale.push(true); let v = who(&a, pal); a.den.seen.insert(0); a.show(Place::Crew(0)); rest(&mut a); a.asks();
        for _ in 0..30 { if spot(&a, Act::Crew(Do::Tell(0))).is_some() { break; } a.slide(Pane::Crew(0), [0.0, -60.0]); a.frame(); } assert!(spot(&a, Act::Crew(Do::Tell(0))).is_some() && spot(&a, Act::Write(super::super::write::Do::Board(0))).is_some(), "{w}: {:?}", words(&mut a)); for _ in 0..30 { if spot(&a, Act::Crew(Do::Ask(0, v))).is_some() { break; } a.slide(Pane::Crew(0), [0.0, -80.0]); a.frame(); } assert!(says(&mut a, "ชวนเพื่อนเข้ามา") && spot(&a, Act::Crew(Do::Ask(0, v))).is_some(), "{w}: {:?}", words(&mut a)); a.act(Act::Crew(Do::Ask(0, v))); a.act(Act::Crew(Do::Ask(0, v))); let c = calls(&a.asks()); let q: Vec<_> = c.iter().filter(|c| c.2.ends_with("/invites")).collect(); assert_eq!(q.len(), 1, "{w}: {c:?}"); a.answer(q[0].0, 201, r#"{"url":"https://warren.example/crew/abc"}"#); rest(&mut a); assert_eq!(a.house.talk(To::One(v)).last().map(|m| m.text.as_str()), Some("https://warren.example/crew/abc"), "{w}: it went to them"); assert!(says(&mut a, "ชวนแล้ว"));
        let g = a.where_is("0190cccc-0000-7000-8000-000000000001").expect("its talk"); a.house.talk_mut(g).clear(); a.act(Act::Open(g)); rest(&mut a); assert!(!says(&mut a, "ยังไม่เคยคุยกัน"), "{w}: nobody is a stranger to a room"); }
}
#[test] fn without_a_connection_it_is_there_all_the_same_and_says_what_did_not_work() {
    for (w, h) in WINDOWS { let mut a = inside(); a.is_typing(false); a.resize(w, h, 2.0, [0.0; 2]); a.den.known = true; a.act(Act::Tab(Place::Crews)); rest(&mut a); let q = calls(&a.asks()).into_iter().rfind(|c| c.2.starts_with("/api/crews/find")).expect("asked").0; assert!(!a.before_on(), "{w}: not before it is known whether there are others"); a.answer(q, 0, ""); rest(&mut a); a.asks(); assert!(a.before_on() && says(&mut a, "ตัวอย่าง"), "{w}"); if w >= 1080.0 || w < 760.0 { assert!(spot(&a, Act::Crew(Do::Again(usize::MAX, None))).is_some() && says(&mut a, "ต่อเน็ตไม่ได้"), "{w}: {:?}", words(&mut a)); }
        // no name yet: that is said, wherever it is made; and so is what became of it
        a.act(Act::Crew(Do::Save)); assert!(calls(&a.asks()).is_empty() && says(&mut a, "ตั้งชื่อก่อน"), "{w}"); a.texts.insert("crew-name", "ลมแรง".into()); a.act(Act::Crew(Do::Save)); let q = calls(&a.asks()).into_iter().find(|c| c.1 == "POST").expect("made").0; a.answer(q, 0, ""); assert!(says(&mut a, "ต่อเน็ตไม่ได้") && !a.den.busy && a.text("crew-name") == "ลมแรง", "{w}: what was typed stays"); }
}
#[test] fn a_new_chat_with_nobody_to_choose_from_says_how_the_first_one_comes() {
    use super::super::account::Do as Desk;
    for (w, h) in WINDOWS { for friend in [false, true] { let mut a = inside(); a.is_typing(false); a.resize(w, h, 2.0, [0.0; 2]); for r in a.house.rooms.iter_mut().skip(1) { r.bond = Bond::None; } if friend { a.house.rooms[1].bond = Bond::Friend; } a.act(Act::NewChat); rest(&mut a); a.frame(); a.asks();
        assert_eq!(spot(&a, Act::Desk(Desk::Pass(0))).is_some(), !friend, "{w}"); assert_eq!(a.hits.iter().any(|x| x.act == Act::Type("who")), friend, "{w}: nothing to look through"); assert_eq!(spot(&a, Act::Number(super::super::number::Do::Open)).is_some(), !friend, "{w}: a room with a number is one press away"); } }
}
#[test] fn with_no_friend_to_ask_the_invitation_is_seen_as_it_will_lie_before_them() {
    for (w, h) in WINDOWS { let mut a = inside(); a.resize(w, h, 2.0, [0.0; 2]); for r in a.house.rooms.iter_mut().skip(1) { r.bond = Bond::None; } a.house.groups.clear(); let mut k = crew(json!(["post", "invite", "rooms"]), true); k["here"] = json!(1); k["members"] = json!(1); k["asks"] = json!(0); k["faces"] = json!([person("01a-me", "Me")]); say(&mut a, "CREW", json!({ "crew": k })); a.den.seen.insert(0); a.show(Place::Crew(0)); rest(&mut a); a.asks();
        let there = |a: &mut App| says(a, "ส่งลิงก์ไป เขาจะเห็นแบบนี้") && says(a, "ส่งลิงก์ชวน"); for _ in 0..30 { if there(&mut a) { break; } a.slide(Pane::Crew(0), [0.0, -60.0]); a.frame(); } assert!(there(&mut a), "{w}: {:?}", words(&mut a)); assert!(!a.hits.iter().any(|x| matches!(x.act, Act::Lone(_))), "{w}: it leads to the invitation and nowhere else"); a.act(Act::Crew(Do::Part(0, Part::Invite))); rest(&mut a); assert_eq!(a.place, Place::Keep(0, Part::Invite), "{w}"); }
}
#[test] fn a_link_written_letter_by_letter_is_not_taken_before_it_is_all_there() {
    let mut a = none(1440.0, 860.0, &[]); let site = if a.net.site.is_empty() { play::HOME.to_string() } else { a.net.site.clone() }; a.act(Act::Type("crew-find")); shell(&mut a); a.is_typing(true); a.frame(); a.asks(); let went = |a: &mut App| calls(&a.asks()).into_iter().filter(|c| c.2.starts_with("/api/crew-invites/")).map(|c| c.2).collect::<Vec<_>>();
    let link = format!("{site}/crew/QtMYbhh1lr"); let mut t = String::new(); for c in link.chars() { t.push(c); a.typed(&t, false); assert_eq!(a.text("crew-find"), t); } assert!(went(&mut a).is_empty()); rest(&mut a); for _ in 0..60 { a.tick(1.0 / 60.0); std::thread::sleep(std::time::Duration::from_millis(8)); } assert_eq!(went(&mut a), ["/api/crew-invites/QtMYbhh1lr"]); assert_eq!(a.text("crew-find"), "");
    // what a crew is called is as long as it is: that is gone to at Enter
    let mut a = none(1440.0, 860.0, &[]); a.act(Act::Type("crew-find")); shell(&mut a); a.is_typing(true); a.frame(); let mut t = String::new(); for c in format!("{site}/crew/nok").chars() { t.push(c); a.typed(&t, false); } for _ in 0..60 { a.tick(1.0 / 60.0); std::thread::sleep(std::time::Duration::from_millis(8)); } assert!(went(&mut a).is_empty()); a.typed(&t, true); assert_eq!(went(&mut a), ["/api/crew-invites/nok"]);
}
#[test] fn what_moves_in_an_example_rests_and_wakes_with_the_window() {
    for (w, h) in WINDOWS { let mut a = none(w, h, &[]); for _ in 0..600 { a.tick(0.05); } a.stir(); rest(&mut a); a.frame(); assert!(a.before_on());
        let both = |a: &App| { let b = a.den.before.as_ref().expect("looked at"); (a.beat().is_some(), b.beats()) }; assert_eq!(both(&a), (true, true), "{w}"); for _ in 0..500 { a.tick(0.05); } a.frame(); assert_eq!(both(&a), (false, false), "{w}: nobody did anything"); a.stir(); a.frame(); assert_eq!(both(&a), (true, true), "{w}: somebody did"); }
}

// ---- whoever is quiet, and comes alone
fn alone_in(w: f32, h: f32) -> App { let mut a = inside(); a.is_typing(false); a.resize(w, h, 2.0, [0.0; 2]); for r in a.house.rooms.iter_mut().skip(1) { (r.bond, r.chat, r.last) = (Bond::None, None, 0); r.talk.clear(); } a.house.groups.clear(); a.chat = None; a }
#[test] fn whoever_comes_alone_can_let_themselves_be_found_where_they_look_for_somebody() {
    use super::super::account::{Desk as Sheet, Do as Desk};
    for (w, h) in WINDOWS {
        let mut a = alone_in(w, h); a.house.rooms[0].era = Some(Wear { id: "2001".into(), ..Wear::default() }); let ask = Act::Desk(Desk::Open(Sheet::Open));
        a.act(Act::Tab(Place::Chats)); a.chat = None; rest(&mut a); assert!(spot(&a, ask).is_none() && spot(&a, Act::Seek).is_some(), "{w}: nothing to choose where the server has no such thing");
        a.settings_are(&json!({ "discover": false, "viaFriends": true })); a.web.rev += 1; rest(&mut a); a.frame(); assert!(spot(&a, ask).is_some(), "{w}"); a.asks();
        press(&mut a, ask); rest(&mut a); assert!(calls(&a.asks()).iter().all(|c| c.2 != "/api/me/settings"), "{w}: it is said what that means first, and nothing is switched on by looking");
        let v = press(&mut a, Act::Desk(Desk::Send)); let c: Vec<_> = calls(&v).into_iter().chain(calls(&a.asks())).filter(|c| c.2 == "/api/me/settings").collect(); assert_eq!(c.len(), 1, "{w}"); assert_eq!(c[0].3, json!({ "discover": true })); rest(&mut a); assert!(spot(&a, ask).is_none() && spot(&a, Act::Seek).is_some(), "{w}: asked no more");
        // the server shows nobody whose page is the one everybody begins with: that is not offered as if it did
        a.settings_are(&json!({ "discover": false, "viaFriends": true })); a.house.rooms[0].era = None; assert_eq!(a.way_to_meet().1, Act::Seek, "{w}");
    }
}
