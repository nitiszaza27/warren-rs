//! What you made and the server does not have: nothing of it is thrown away for you.
use super::first_screen::{home, long, paths};
use super::*;
use super::super::{account::{About, Desk, Do, Wish}, over::Over, shelf::Shelf, write::Do as Put};

/// Signed in, at home, with nothing on its way.
pub(super) fn in_house(w: f32, h: f32) -> App { let mut a = open(sample(), w, h); a.asks(); a.move_in_as(&long(1)); let c = paths(&mut a); let h = c.iter().find(|c| c.1 == "/api/home").expect("the first screen").0; a.answer(h, 200, &home().to_string()); a.socket(true); rest(&mut a); a.asks(); a }
/// Closed and opened again.
pub(super) fn reopened(a: &App) -> App { let mut b = App::new(serde_json::from_str(&a.saved()).expect("reads")); let (w, h) = (a.w, a.top + a.h + a.foot); for f in SMALL { b.kit().ty.add(f, std::fs::read(format!("../fonts/{f}.ttf")).expect("fonts")); } b.manner("th", true); b.resize(w, h, 1.0, [0.0; 2]); b.clock(MS, 420); rest(&mut b); b }
pub(super) fn uploads(asks: &[Ask]) -> Vec<(u32, String, String)> { asks.iter().filter_map(|x| if let Ask::Upload { id, kind, key, .. } = x { Some((*id, kind.clone(), key.clone())) } else { None }).collect() }
pub(super) fn write(a: &mut App, id: &'static str, t: &str) { shell(a); rest(a); if a.field().map(|f| f.id) != Some(id.into()) { press(a, Act::Type(id)); } a.typed(t, false); a.frame(); }
pub(super) fn told(a: &mut App, t: &str) -> bool { for _ in 0..30 { a.tick(1.0 / 60.0); } a.frame(); a.spoken().iter().any(|s| s.words.contains(t)) }
pub(super) fn made(a: &App) -> (Vec<String>, String) { let Some(Over::Make(m)) = &a.over else { panic!("the window is not open") }; (m.photos.clone(), a.text(if m.story { "story" } else { "caption" })) }
/// Makes a post with one photo, and lets its photo go up. The number of the question that is left.
fn post(a: &mut App, words: &str) -> u32 {
    a.act(Act::NewPost); a.add_photo("my-1"); write(a, "caption", words); a.asks(); let asks = press(a, Act::Publish); let u = uploads(&asks); assert_eq!((u.len(), u[0].1.as_str(), u[0].2.as_str()), (1, "post", "my-1")); assert!(a.over.is_none());
    a.answer(u[0].0, 200, &json!({ "upload": { "id": "up-1" } }).to_string()); let c = calls(&a.asks()); let c = c.iter().find(|c| c.2 == "/api/posts").expect("the post itself"); assert_eq!((&c.3["caption"], &c.3["uploadIds"]), (&json!(words), &json!(["up-1"]))); assert_eq!(c.3["nonce"].as_str(), a.house.posts.last().map(|p| p.id.as_str()), "under our own name for it"); c.0
}
const LINK: &str = r#"{"error":{"code":"cannot_link","message":"no"}}"#;

#[test] fn a_post_that_does_not_get_there_stays_and_can_be_sent_again() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = in_house(w, h); let q = post(&mut a, "ฝนตกอีกแล้ว"); let k = a.house.posts.len() - 1; let it = About::Post(k); assert_eq!(a.unsent(it), Some("")); assert!(told(&mut a, "กำลังส่ง")); assert!(spot(&a, Act::Like(k)).is_none(), "nobody can like it yet");
        a.answer(q, 0, ""); rest(&mut a); assert_eq!(a.house.posts[k].photos, ["my-1"]); assert!(a.unsent(it).is_some_and(|t| !t.is_empty())); assert!(told(&mut a, "ยังไม่ได้ส่ง")); assert!(a.over.is_none(), "nothing jumps up over what one is reading");
        // the app was closed over it
        let mut a = reopened(&a); a.asks(); let k = a.house.posts.iter().position(|p| p.text == "ฝนตกอีกแล้ว").expect("still there"); let it = About::Post(k); assert!(a.unsent(it).is_some_and(|t| !t.is_empty()));
        let asks = press(&mut a, Act::Desk(Do::Resend(it))); let u = uploads(&asks); assert_eq!(u.len(), 1); assert_eq!(a.unsent(it), Some("")); a.answer(u[0].0, 200, r#"{"upload":{"id":"up-2"}}"#); let c = calls(&a.asks()); let c = c.iter().find(|c| c.2 == "/api/posts").expect("again").0; a.answer(c, 200, &json!({ "post": { "id": long(70) } }).to_string()); rest(&mut a);
        assert_eq!((a.house.posts[k].id.as_str(), a.unsent(it)), (long(70).as_str(), None)); assert_eq!(a.house.posts.iter().filter(|p| p.text == "ฝนตกอีกแล้ว").count(), 1); assert!(spot(&a, Act::Like(k)).is_some());
    }
}
#[test] fn what_did_not_get_there_goes_back_to_where_it_was_written() {
    let mut a = in_house(1470.0, 849.0); let q = post(&mut a, "หนึ่ง"); a.answer(q, 0, ""); rest(&mut a); let k = a.house.posts.iter().position(|p| p.text == "หนึ่ง").expect("kept");
    // something new was started meanwhile: that is a post of its own, and is put aside whole
    a.act(Act::NewPost); a.add_photo("my-2"); write(&mut a, "caption", "สอง"); a.act(Act::Shut); rest(&mut a); press(&mut a, Act::Desk(Do::Redo(About::Post(k)))); assert_eq!(made(&a), (vec!["my-1".to_string()], "หนึ่ง".into())); assert!(!a.house.posts.iter().any(|p| p.text == "หนึ่ง"));
    let side = a.asides(); assert_eq!(side.len(), 1); assert_eq!((side[0].1.photos.clone(), side[0].1.text.as_str()), (vec!["my-2".to_string()], "สอง"));
    let b = reopened(&a); assert_eq!(b.asides().len(), 1, "it is in the file"); a.act(Act::Shut); a.act(Act::NewPost); assert_eq!(made(&a).1, "หนึ่ง", "what was in the window is still what is begun");
}
#[test] fn a_refusal_says_why_where_it_can_be_changed() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = in_house(w, h); let q = post(&mut a, "ดู example"); a.answer(q, 403, LINK); rest(&mut a); assert_eq!(made(&a), (vec!["my-1".to_string()], "ดู example".into())); assert!(told(&mut a, "ลิงก์นี้ไปเว็บที่เราไม่ให้ลิงก์ไป")); assert!(!a.house.posts.iter().any(|p| p.text == "ดู example"), "it is in one place");
        // a story too, and its place behind it with it
        a.act(Act::Shut); let mut a = in_house(w, h); a.act(Act::NewStory); write(&mut a, "story", "ดู example"); a.act(Act::Look(3)); a.asks(); let asks = press(&mut a, Act::Publish); let u = uploads(&asks); assert_eq!(u[0].1, "story"); a.answer(u[0].0, 200, r#"{"upload":{"id":"up-1"}}"#); let c = calls(&a.asks()); let q = c.iter().find(|c| c.2 == "/api/stories").expect("the story").0; a.answer(q, 403, LINK); rest(&mut a);
        assert_eq!(made(&a), (vec![], "ดู example".into())); assert!(matches!(&a.over, Some(Over::Make(m)) if m.story && m.look == 3)); assert!(told(&mut a, "ลิงก์นี้ไปเว็บที่เราไม่ให้ลิงก์ไป")); assert!(a.house.stories.iter().all(|s| s.text != "ดู example"));
        // a photo that is too large
        let mut a = in_house(w, h); a.act(Act::NewPost); a.add_photo("my-1"); rest(&mut a); a.asks(); let u = uploads(&press(&mut a, Act::Publish)); a.answer(u[0].0, 413, r#"{"error":{"code":"too_large","message":"no"}}"#); assert!(told(&mut a, "รูปนี้ใหญ่เกินไป")); assert_eq!(made(&a).0, ["my-1"]);
    }
    // refused in words we do not know: it is not the net
    let mut a = in_house(1470.0, 849.0); let q = post(&mut a, "อะไรก็ได้"); a.answer(q, 400, r#"{"error":{"code":"invalid"}}"#); rest(&mut a); assert_eq!(made(&a).1, "อะไรก็ได้"); assert!(told(&mut a, "ส่งแบบนี้ไม่ได้"));
    // while something else is open it waits in the feed, and nothing is taken out of anybody's hands
    let mut a = in_house(1470.0, 849.0); let q = post(&mut a, "ดู example"); a.act(Act::NewStory); write(&mut a, "story", "อีกเรื่อง"); a.answer(q, 403, LINK); a.frame(); assert_eq!(made(&a).1, "อีกเรื่อง"); let k = a.house.posts.iter().position(|p| p.text == "ดู example").expect("kept"); assert_eq!(a.unsent(About::Post(k)), Some("ลิงก์นี้ไปเว็บที่เราไม่ให้ลิงก์ไป"));
}
#[test] fn a_story_that_does_not_get_there_waits_among_the_stories() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = in_house(w, h); a.act(Act::NewStory); write(&mut a, "story", "เหนื่อย"); a.asks(); let u = uploads(&press(&mut a, Act::Publish)); a.answer(u[0].0, 0, ""); rest(&mut a); let k = a.house.stories.iter().position(|s| s.text == "เหนื่อย").expect("kept"); let it = About::Story(k); assert!(told(&mut a, "ยังไม่ได้ส่ง"));
        press(&mut a, Act::Story(0)); let u = uploads(&press(&mut a, Act::Desk(Do::Resend(it)))); assert_eq!(u.len(), 1); assert!(told(&mut a, "กำลังส่ง")); a.answer(u[0].0, 0, ""); rest(&mut a); press(&mut a, Act::Desk(Do::Redo(it))); assert_eq!(made(&a).1, "เหนื่อย"); assert!(a.house.stories.iter().all(|s| s.text != "เหนื่อย"));
    }
}
#[test] fn something_said_under_a_post_is_kept_too() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = in_house(w, h); let k = a.house.posts.iter().position(|p| p.id == long(50)).expect("vex's"); let list = |v: Value| json!({ "comments": v }).to_string(); let ask = |a: &mut App| calls(&a.asks()).into_iter().find(|c| c.1 == "GET" && c.2.contains("/comments?")).expect("they are asked for").0;
        a.act(Act::Post(k)); let q = ask(&mut a); a.answer(q, 200, &list(json!([]))); write(&mut a, "note", "สวยมาก"); a.asks(); a.typed("สวยมาก", true); let c = calls(&a.asks()); let q = c.iter().find(|c| c.1 == "POST").expect("said").0; a.answer(q, 0, ""); rest(&mut a); let under = a.whom("note").expect("open"); assert_eq!(a.house.posts[k].notes[0].state, State::Failed); assert!(told(&mut a, "รอเน็ต แล้วจะส่งให้เอง"));
        // the window was closed and opened, and the server's list came: it does not know of it
        a.act(if w < 760.0 { Act::Back } else { Act::Shut }); a.act(Act::Post(k)); let all = calls(&a.asks()); let q = all.iter().find(|c| c.1 == "GET" && c.2.contains("/comments?")).expect("they are asked for").0; a.answer(q, 200, &list(json!([{ "id": long(80), "author": person(&long(2), "Vex"), "content": "ขอบคุณ", "createdAt": MS - 5_000 }]))); rest(&mut a); let p = &a.house.posts[k]; assert_eq!((p.notes.len(), p.said), (2, 2)); let n = p.notes.iter().position(|n| n.text == "สวยมาก").expect("still there");
        // it goes again by itself, or when it is pressed: once, and by the name it had
        let c: Vec<_> = if all.iter().any(|c| c.1 == "POST") { all } else { calls(&press(&mut a, Act::Again(under, n))) }; let q: Vec<_> = c.iter().filter(|c| c.1 == "POST" && c.2.ends_with("/comments")).collect(); assert_eq!(q.len(), 1); let q = q[0]; assert_eq!((q.3["content"].as_str(), q.3["nonce"].as_str()), (Some("สวยมาก"), Some(a.house.posts[k].notes[n].id.as_str()))); a.answer(q.0, 200, &json!({ "comment": { "id": long(81), "createdAt": MS } }).to_string()); assert!(a.house.posts[k].notes.iter().any(|n| n.id == long(81) && n.state == State::Said && n.text == "สวยมาก"), "{:?}", a.house.posts[k].notes);
    }
}
#[test] fn what_was_only_started_is_there_the_next_time() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = in_house(w, h); a.act(Act::NewPost); a.add_photo("my-1"); write(&mut a, "caption", "ยังไม่เสร็จ"); a.act(Act::Shut); assert!(told(&mut a, "เก็บที่เขียนค้างไว้ให้แล้ว")); a.act(Act::NewStory); a.act(Act::Look(4)); write(&mut a, "story", "ครึ่งเดียว");
        // it is closed with the story still open, half a message to vex, and half a thing to say under a post
        let v = one(&a, &long(2)); a.drafts.insert(v, "เดี๋ยวเล่าให้ฟัง".into()); let mut a = reopened(&a); a.socket(true); a.heard(&json!({ "t": "READY", "d": { "me": person(&long(1), "Me"), "profile": {}, "ops": ["TYPING"], "relationships": [{ "type": "friend", "user": person(&long(2), "Vex") }], "presences": [], "channels": [{ "id": "c-vex", "type": "dm", "members": [person(&long(1), "Me"), person(&long(2), "Vex")] }] } }).to_string()); rest(&mut a); assert!(!a.asks().iter().any(|x| matches!(x, Ask::Tell { text } if text.contains("TYPING")) || matches!(x, Ask::Call { path, .. } if path.ends_with("/typing"))), "nobody is told that you are typing"); let v = one(&a, &long(2)); assert_eq!(a.drafts.get(&v).map(String::as_str), Some("เดี๋ยวเล่าให้ฟัง"));
        a.act(Act::NewPost); assert_eq!(made(&a), (vec!["my-1".to_string()], "ยังไม่เสร็จ".into())); a.act(Act::NewStory); assert_eq!(made(&a).1, "ครึ่งเดียว"); assert!(matches!(&a.over, Some(Over::Make(m)) if m.look == 4));
        // begun anew it is gone, and stays gone
        rest(&mut a); press(&mut a, Act::Afresh); assert_eq!(made(&a), (vec![], String::new())); a.act(Act::Shut); let mut a = reopened(&a); a.act(Act::NewStory); assert_eq!(made(&a).1, ""); a.act(Act::Shut);
        let k = a.house.posts.iter().position(|p| p.id == long(50)).expect("vex's"); a.act(Act::Post(k)); write(&mut a, "note", "คือว่า"); a.act(Act::Shut); a.act(Act::NewPost); a.act(Act::Shut); a.act(Act::Post(k)); assert_eq!(a.text("note"), "คือว่า");
        // what went out is not a draft any more
        a.act(Act::Shut); a.act(Act::NewPost); rest(&mut a); a.add_photo("my-1"); press(&mut a, Act::Publish); a.act(Act::NewPost); assert_eq!(made(&a), (vec![], String::new()));
    }
    // typed and left alone, it is in the file without anybody closing anything
    let mut a = in_house(1470.0, 849.0); a.act(Act::NewPost); write(&mut a, "caption", "ฮัลโหล"); a.asks(); for _ in 0..120 { a.tick(1.0 / 60.0); } assert!(a.asks().contains(&Ask::Save)); assert!(a.saved().contains("ฮัลโหล"));
}
#[test] fn without_an_account_nothing_looks_posted() {
    for story in [false, true] {
        let mut a = mac(); a.asks(); let (p, s) = (a.house.posts.len(), a.house.stories.len()); a.act(if story { Act::NewStory } else { Act::NewPost }); if !story { a.add_photo("my-1"); } write(&mut a, if story { "story" } else { "caption" }, "โพสต์แรก"); press(&mut a, Act::Publish);
        assert!(matches!(a.over, Some(Over::Desk(Desk::Up)))); assert_eq!(a.mine.wish.as_ref().map(|w| w.1), Some(Wish::Make)); assert_eq!((a.house.posts.len(), a.house.stories.len()), (p, s));
        // not now: back to what they were making
        a.act(Act::Shut); rest(&mut a); assert_eq!(made(&a).1, "โพสต์แรก"); assert!(a.mine.wish.is_none()); press(&mut a, Act::Publish); a.asks();
        // they join: it goes out, once
        a.move_in_as(&long(1)); let c = paths(&mut a); let h = c.iter().find(|c| c.1 == "/api/home").expect("the first screen").0; a.answer(h, 200, &home().to_string()); let u = uploads(&a.asks()); assert_eq!((u.len(), u[0].1.as_str()), (1, if story { "story" } else { "post" })); let n = a.house.posts.iter().filter(|p| p.text == "โพสต์แรก").count() + a.house.stories.iter().filter(|p| p.text == "โพสต์แรก").count(); assert_eq!(n, 1); assert!(told(&mut a, if story { "กำลังลงสตอรี่ที่ทำไว้" } else { "กำลังโพสต์ที่ทำไว้" }));
        a.act(Act::SignOut); rest(&mut a); a.act(if story { Act::NewStory } else { Act::NewPost }); assert_eq!(made(&a).1, "", "and it is not left behind");
    }
}
#[test] fn an_answer_that_was_lost_on_the_way_does_not_make_two() {
    let mut a = in_house(1470.0, 849.0); let q = post(&mut a, "ครั้งเดียว"); a.answer(q, 0, ""); let me = person(&long(1), "Me"); let name = a.house.posts.last().expect("it").id.clone(); let feed = |id: usize, t: &str, n: &str| json!({ "posts": [{ "id": long(id), "nonce": n, "author": me, "caption": t, "media": [{ "url": "/media/a.jpg", "width": 8, "height": 8 }], "likeCount": 0, "commentCount": 0, "likedByMe": false, "createdAt": MS + 2_000 }] }).to_string();
    a.net_fresh(); let c = paths(&mut a); let q = c.iter().find(|c| c.1.starts_with("/api/feed")).expect("asked").0; a.answer(q, 200, &feed(71, "อย่างอื่น", "m1-1")); assert_eq!(a.house.posts.iter().filter(|p| p.text == "ครั้งเดียว").count(), 1, "another one is another one"); a.clock(MS + 60_000, 420); a.net_fresh(); let c = paths(&mut a); let q = c.iter().find(|c| c.1.starts_with("/api/feed")).expect("asked").0; a.answer(q, 200, &feed(72, "ครั้งเดียว", &name)); let v: Vec<&str> = a.house.posts.iter().filter(|p| p.text == "ครั้งเดียว").map(|p| p.id.as_str()).collect(); assert_eq!(v, [long(72)]);
    // taken away while it was on its way: it is taken away there too
    let q = post(&mut a, "ไม่เอาแล้ว"); let k = a.house.posts.iter().position(|p| p.text == "ไม่เอาแล้ว").expect("there"); a.act(Act::Desk(Do::Delete(About::Post(k)))); a.asks(); a.answer(q, 200, &json!({ "post": { "id": long(73) } }).to_string()); assert!(calls(&a.asks()).iter().any(|c| c.1 == "DELETE" && c.2 == format!("/api/posts/{}", long(73)))); assert!(!a.house.posts.iter().any(|p| p.text == "ไม่เอาแล้ว"));
}
#[test] fn who_nobody_knows_is_not_let_in_from_the_side() {
    let mut a = in_house(1470.0, 849.0); let i = who(&a, &long(4)); (a.house.rooms[i].bond, a.house.rooms[i].asks_far) = (Bond::Asks, true); a.act(Act::Tab(Place::Feed)); rest(&mut a); assert!(spot(&a, Act::Accept(i)).is_none() && spot(&a, Act::Desk(Do::Open(Desk::Let(i)))).is_none(), "they wait with the others nobody knows");
    // with a tie, but no friend that can be named: what a friend may see is said first
    (a.house.rooms[i].asks_far, a.house.rooms[i].why) = (false, String::new()); a.frame(); assert!(spot(&a, Act::Accept(i)).is_none()); press(&mut a, Act::Desk(Do::Open(Desk::Let(i)))); assert!(told(&mut a, "ถ้ารับเป็นเพื่อน")); assert_eq!(a.house.rooms[i].bond, Bond::Asks); a.act(Act::Shut);
    a.house.rooms[i].why = "มีเพื่อนร่วมกัน 2 คน".into(); rest(&mut a); press(&mut a, Act::Accept(i)); assert_eq!(a.house.rooms[i].bond, Bond::Friend);
}
#[test] fn words_alone_are_a_post() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = in_house(w, h); a.act(Act::NewPost); rest(&mut a); press(&mut a, Act::Publish); assert!(told(&mut a, "เขียนอะไรหรือใส่รูปก่อน") && a.over.is_some(), "it says what is missing"); if a.wide() { assert_eq!(a.live, "caption", "and one can write at once"); }
        write(&mut a, "caption", "ฝนตกทั้งวันเลย"); a.asks(); let asks = press(&mut a, Act::Publish); assert!(uploads(&asks).is_empty() && a.over.is_none()); let c = calls(&asks); let q = c.iter().find(|c| c.2 == "/api/posts").expect("sent"); assert_eq!((q.3["caption"].as_str(), &q.3["uploadIds"]), (Some("ฝนตกทั้งวันเลย"), &json!([]))); let k = a.house.posts.len() - 1; let it = About::Post(k);
        // too many at once: it waits where it is, there is nothing in it to change
        a.answer(q.0, 429, r#"{"error":{"code":"rate_limited","message":"no"}}"#); rest(&mut a); assert!(a.over.is_none()); assert!(told(&mut a, "ส่งบ่อยไปหน่อย")); let c = calls(&press(&mut a, Act::Desk(Do::Resend(it)))); let q = c.iter().find(|c| c.2 == "/api/posts").expect("again").0; a.answer(q, 200, &json!({ "post": { "id": long(70), "media": [] } }).to_string()); rest(&mut a); assert_eq!((a.unsent(it), a.house.posts[k].id.as_str()), (None, long(70).as_str())); assert!(told(&mut a, "ฝนตกทั้งวันเลย"));
    }
}
#[test] fn a_photo_lies_in_the_field_before_it_is_sent() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = in_house(w, h); let v = one(&a, &long(2)); a.act(Act::Open(v)); rest(&mut a); let n = a.house.talk(v).len(); a.asks(); for p in ["my-1", "my-2", "my-3"] { a.add_photo(p); } rest(&mut a); assert_eq!(a.house.talk(v).len(), n); assert!(uploads(&a.asks()).is_empty(), "nothing goes by itself");
        press(&mut a, Act::Drop(0)); a.drafts.insert(v, "ดูนี่".into()); let mut a = reopened(&a); a.asks(); let v = one(&a, &long(2)); a.act(Act::Open(v)); rest(&mut a); let n = a.house.talk(v).len(); press(&mut a, Act::Send); let t: Vec<(String, Option<String>)> = a.house.talk(v)[n..].iter().map(|m| (m.text.clone(), m.photo.clone())).collect(); assert_eq!(t, [(String::new(), Some("my-2".into())), ("ดูนี่".into(), Some("my-3".into()))]); assert!(spot(&a, Act::Drop(0)).is_none() && a.text("talk").is_empty());
    }
}
#[test] fn when_they_say_yes_the_first_message_is_one_press_away() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = in_house(w, h); let i = who(&a, &long(4)); a.house.rooms[i].bond = Bond::Asked; a.asks(); say(&mut a, "RELATIONSHIP_ADD", json!({ "type": "friend", "user": person(&long(4), "New") })); assert!(a.asks().iter().any(|x| matches!(x, Ask::Ring { who, text, .. } if who == "New" && text == "เป็นเพื่อนกับคุณแล้ว"))); assert!(told(&mut a, "ทักได้เลย")); let to = To::One(i); let act = if a.wide() { Act::Pop(to) } else { Act::Open(to) }; press(&mut a, act); assert!(a.pop == Some(to) || a.chat == Some(to));
        // you said yes yourself: nobody has to tell you
        let mut a = in_house(w, h); let i = who(&a, &long(4)); a.house.rooms[i].bond = Bond::Asks; a.asks(); say(&mut a, "RELATIONSHIP_ADD", json!({ "type": "friend", "user": person(&long(4), "New") })); assert!(!a.asks().iter().any(|x| matches!(x, Ask::Ring { .. })) && a.toast.is_none());
    }
}
#[test] fn a_chat_place_with_nobody_in_it_says_who_there_is() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = in_house(w, h); let v = one(&a, &long(2)); for r in &mut a.house.rooms { r.talk.clear(); r.last = 0; r.chat = None; } a.act(Act::Tab(Place::Chats)); a.chat = None; rest(&mut a); if a.talks().is_empty() || a.wide() { assert!(told(&mut a, "อยากคุยกับใคร")); press(&mut a, Act::Open(v)); assert_eq!(a.chat, Some(v)); }
        let mut a = in_house(w, h); for r in a.house.rooms.iter_mut().skip(1) { (r.bond, r.chat, r.last) = (Bond::None, None, 0); r.talk.clear(); } a.act(Act::Tab(Place::Chats)); a.chat = None; rest(&mut a); assert!(a.talks().is_empty()); assert!(told(&mut a, "คุยกันด้วยเลขห้อง") && !told(&mut a, "ตัวอย่าง")); assert!(spot(&a, Act::Desk(Do::Pass(0))).is_some() && spot(&a, Act::Seek).is_some());
    }
}
#[test] fn a_story_says_it_where_it_was_put() {
    let mut a = in_house(1470.0, 849.0); let st = |id: usize, l: Value| json!({ "id": long(id), "kind": "image", "media": { "url": "/media/s.jpg", "width": 9, "height": 16 }, "overlay": { "layers": [l] }, "createdAt": MS - 5_000, "seen": false }); a.net_fresh(); let c = paths(&mut a); let q = c.iter().find(|c| c.1.starts_with("/api/stories/feed")).expect("asked").0;
    a.answer(q, 200, &json!({ "feed": [{ "user": person(&long(2), "Vex"), "stories": [st(60, json!({ "type": "text", "text": "คิดถึงทะเล", "x": 0.5, "y": 0.5 })), st(61, json!({ "type": "text", "text": "บนรูป", "x": 0.5, "y": 0.78, "bg": "#00000088" }))] }] }).to_string()); let of = |a: &App, t: &str| a.house.stories.iter().find(|s| s.text == t).map(|s| s.mid); assert_eq!((of(&a, "คิดถึงทะเล"), of(&a, "บนรูป")), (Some(true), Some(false))); rest(&mut a); assert!(told(&mut a, "คิดถึงทะเล"), "on its tile too");
}
#[test] fn what_was_said_under_a_post_is_asked_for_once() {
    let mut a = in_house(1470.0, 849.0); let k = a.house.posts.iter().position(|p| p.id == long(50)).expect("vex's"); a.house.posts[k].said = 2; a.asks(); rest(&mut a); a.frame(); rest(&mut a); let n = paths(&mut a).iter().filter(|c| c.1 == format!("/api/posts/{}/comments?limit=50", long(50))).count(); assert_eq!(n, 1);
}
#[test] fn a_post_says_who_will_see_it() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = in_house(w, h); a.mine.posts = Some(true); a.act(Act::NewPost); write(&mut a, "caption", "แค่เรา"); assert!(!told(&mut a, "ทุกคน") && told(&mut a, "เพื่อน"));
        // you have set that it is for friends: everybody is there to be seen, and leads to where that is set
        press(&mut a, Act::Write(Put::Who)); assert!(told(&mut a, "คุณตั้งไว้ว่าให้แค่เพื่อนเห็น กดเพื่อเปลี่ยน")); press(&mut a, Act::Write(Put::All)); assert!(matches!(a.over, Some(Over::Desk(Desk::Set(super::super::settings::Set::Seen))))); a.act(Act::Shut); rest(&mut a); assert_eq!(made(&a).1, "แค่เรา", "back to what was being written"); 
        // it is said once for each post, and nothing of it is left for the next one
        let mut a = in_house(w, h); a.mine.posts = Some(false); a.act(Act::NewPost); write(&mut a, "caption", "ความลับ"); assert!(told(&mut a, "ทุกคน")); press(&mut a, Act::Write(Put::Who)); press(&mut a, Act::Write(Put::Friends)); assert!(!told(&mut a, "ทุกคน"), "the list is closed, and says it");
        let c = calls(&press(&mut a, Act::Publish)); let b = &c.iter().find(|c| c.2 == "/api/posts").expect("out").3; assert_eq!(b["friends"], json!(true)); a.act(Act::NewPost); rest(&mut a); assert!(told(&mut a, "ทุกคน"));
    }
}
#[test] fn your_page_can_always_be_sent() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = in_house(w, h); a.act(Act::Card(0)); rest(&mut a); press(&mut a, Act::Desk(Do::Pass(0))); rest(&mut a); assert!(a.hits.iter().any(|h| matches!(h.act, Act::Desk(Do::Give(About::Room(0), _)))), "to somebody here"); let asks = press(&mut a, Act::Desk(Do::Share(About::Room(0)))); assert!(asks.iter().any(|x| matches!(x, Ask::Share { .. })), "{asks:?}");
    }
}
/// The app has it in one place on every page, whatever the page itself has; and never on the page.
#[test] fn on_somebodys_page_there_is_one_button_to_add_them() {
    for (year, _) in eras() { for (w, h) in [(390.0, 844.0), (1100.0, 800.0)] { let mut a = in_house(w, h); let i = who(&a, &long(4)); a.house.rooms[i].era = Some(serde_json::from_value(json!({ "id": year })).expect("a year")); a.act(Act::Card(i)); rest(&mut a); a.frame(); let n = a.hits[a.touch.page.1..].iter().filter(|h| h.act == Act::Add(i)).map(|h| h.c[1] + h.half[1]).collect::<Vec<_>>(); assert!(n.len() == 1 && n[0] <= a.view()[0] + a.clear().top, "{year} {w}: {n:?}"); } }
}
#[test] fn sent_twice_it_is_one_thing_under_one_name() {
    let mut a = in_house(1470.0, 849.0); let q = post(&mut a, "ซ้ำไหม"); let name = a.house.posts.last().expect("it").id.clone(); a.answer(q, 0, ""); let mut a = reopened(&a); a.asks(); let k = a.house.posts.iter().position(|p| p.text == "ซ้ำไหม").expect("kept"); let u = uploads(&press(&mut a, Act::Desk(Do::Resend(About::Post(k))))); a.answer(u[0].0, 200, r#"{"upload":{"id":"up-9"}}"#); let c = calls(&a.asks()); let q = c.iter().find(|c| c.2 == "/api/posts").expect("again"); assert_eq!(q.3["nonce"].as_str(), Some(name.as_str()), "after a restart too");
    // it was there, and somebody took it away on another device
    a.answer(q.0, 410, r#"{"error":{"code":"gone"}}"#); rest(&mut a); assert!(!a.house.posts.iter().any(|p| p.text == "ซ้ำไหม") && a.over.is_none());
}
#[test] fn what_came_while_the_line_was_away_is_told_when_it_is_back() {
    let mut a = in_house(1470.0, 849.0); let ready = |last: &str| json!({ "me": person(&long(1), "Me"), "profile": {}, "ops": [], "relationships": [{ "type": "friend", "user": person(&long(2), "Vex") }], "presences": [], "channels": [{ "id": "c-vex", "type": "dm", "members": [person(&long(1), "Me"), person(&long(2), "Vex")], "lastMessageId": last, "lastReadMessageId": long(80) }] }); say(&mut a, "READY", ready(&long(80))); rest(&mut a); a.toast = None;
    a.socket(false); a.socket(false); a.clock(MS + 60_000, 420); a.socket(true); a.asks(); say(&mut a, "READY", ready(&long(95))); let mut asks = a.asks(); for _ in 0..5 { a.tick(0.1); asks.extend(a.asks()); } let c = calls(&asks); let q = c.iter().find(|c| c.2.contains("/channels/c-vex/messages")).unwrap_or_else(|| panic!("{c:?}")).0; a.answer(q, 200, &json!({ "messages": [{ "id": long(95), "channelId": "c-vex", "authorId": long(2), "author": person(&long(2), "Vex"), "content": "ถึงบ้านยัง" }] }).to_string()); assert_eq!(a.toast.map(|t| t.0), Some(one(&a, &long(2)))); assert!(told(&mut a, "ถึงบ้านยัง")); assert!(a.asks().iter().any(|x| matches!(x, Ask::Ring { text, .. } if text.contains("ถึงบ้านยัง"))));
}
/// A page read from top to bottom by somebody who came to see it, in every year and on both sizes. `SAY=1` prints it.
#[test] fn a_page_makes_sense_to_whoever_listens() {
    for (year, _) in eras() { for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = in_house(w, h); let i = who(&a, &long(2)); a.house.rooms[i].era = Some(serde_json::from_value(json!({ "id": year, "song": { "title": "Rainy Bangkok", "by": "Mint", "url": "https://example.com/a.mp3" }, "things": [{ "id": "t1", "kind": "words", "text": "คิดถึงทะเล", "x": 60.0, "y": 180.0, "w": 160.0 }, { "id": "t2", "kind": "link", "text": "ไอจีเรา", "url": "https://example.com/me", "x": 60.0, "y": 260.0, "w": 120.0, "z": 5 }, { "id": "t3", "kind": "photo", "photo": "my-1", "x": 60.0, "y": 420.0, "w": 120.0 }, { "id": "t4", "kind": "song", "x": 60.0, "y": 560.0, "w": 200.0 }] })).expect("a year")); a.act(Act::Card(i)); rest(&mut a); a.boards(); a.frame(); let mut v = a.spoken();
        for down in 1..5 { a.web.down.insert(i, down as f32 * h * 0.6); a.frame(); a.boards(); a.frame(); for s in a.spoken() { if !v.iter().any(|x| x.words == s.words) { v.push(s); } } }
        if std::env::var("SAY").is_ok() { println!("== {year} {w}"); for s in &v { println!("{:>8} {:>4.0} {:>4.0}  {}", s.kind, s.at[0], s.at[1], s.words); } }
        let has = |t: &str| v.iter().any(|s| s.words.contains(t)); assert!(has("คิดถึงทะเล"), "{year} {w}: their own words"); assert!(has("ลิงก์ ไอจีเรา"), "{year} {w}: where a link goes"); assert!(has("Rainy Bangkok"), "{year} {w}: what plays");
        for s in v.iter().filter(|s| !s.id.contains("Key(")) { assert!(s.words.chars().any(char::is_alphanumeric) || s.words.chars().any(|c| c as u32 > 0x1f000), "{year} {w}: nothing but decoration: {s:?}"); assert!(s.words != "ปุ่ม", "{year} {w}: a button without a name: {s:?}"); if s.kind == "button" { assert!(!s.words.chars().any(|c| matches!(c as u32, 0x3040..=0x30ff)), "{year} {w}: {s:?}"); } }
    } }
}
#[test] fn what_only_decorates_is_not_read() { for (t, said) in [("♥", ""), ("★ Vex ★", "Vex"), ("~*~ welcome ~*~", "welcome"), ("I ❤ BKK", "I ❤ BKK"), (">> low rise.", "low rise."), ("me & you", "me & you"), ("🔥 hot", "🔥 hot"), ("ส่งแล้ว!", "ส่งแล้ว!")] { assert_eq!(super::spoken::bare(t), said, "{t}"); } }
#[test] fn the_grey_button_has_a_name_too() { let mut a = in_house(390.0, 844.0); a.act(Act::NewPost); rest(&mut a); let v = a.spoken(); assert!(v.iter().any(|s| s.kind == "button" && s.words == "โพสต์"), "{v:?}"); assert!(!v.iter().any(|s| s.words == "ปุ่ม")); }
/// Lets a story with nothing but a photo go up, and loses its answer.
fn lost_story(a: &mut App, key: &str) -> String { a.act(Act::NewStory); a.add_photo(key); rest(a); a.asks(); let u = uploads(&press(a, Act::Publish)); a.answer(u[0].0, 200, r#"{"upload":{"id":"up-1"}}"#); let c = calls(&a.asks()); let c = c.iter().find(|c| c.2 == "/api/stories").expect("the story"); let (q, name) = (c.0, c.3["nonce"].as_str().unwrap().to_string()); a.answer(q, 0, ""); rest(a); name }
#[test] fn what_only_looks_the_same_is_not_the_same() {
    // a photo of yours is there, a second one is not; a friend makes a story, and the list comes anew
    let mut a = in_house(1470.0, 849.0); let name = lost_story(&mut a, "my-2"); let mine = |id: usize, more: Value| { let mut s = json!({ "id": long(id), "kind": "image", "media": { "url": "/media/s.jpg", "width": 9, "height": 16 }, "overlay": { "layers": [] }, "createdAt": MS - 1_000, "seen": true }); if let Some(n) = more.as_str() { s["nonce"] = json!(n); } json!({ "feed": [{ "user": person(&long(1), "Me"), "stories": [s] }] }) };
    let feed = |a: &mut App, v: Value| { a.net_fresh(); let c = paths(a); let q = c.iter().rev().find(|c| c.1.starts_with("/api/stories/feed")).expect("asked").0; a.answer(q, 200, &v.to_string()); rest(a); }; feed(&mut a, mine(60, Value::Null)); assert!(a.house.stories.iter().any(|s| s.id == name && s.photo.as_deref() == Some("my-2")), "it is still to be sent"); assert!(reopened(&a).house.stories.iter().any(|s| s.id == name), "on the disk too");
    feed(&mut a, mine(60, json!(name))); assert!(!a.house.stories.iter().any(|s| s.id == name), "the server knows it by its name");
    // the same two words under a post, and a post like the last one
    let v = long(50); let k = a.house.posts.iter().position(|p| p.id == v).expect("vex's"); a.asks(); a.act(Act::Post(k)); let q = paths(&mut a).iter().find(|c| c.1.contains("/comments?")).expect("asked").0; write(&mut a, "note", "lol"); let c = calls(&press(&mut a, Act::Send)); let lost = c.iter().find(|c| c.2.ends_with("/comments") && c.1 == "POST").expect("said").0; a.answer(lost, 0, "");
    a.answer(q, 200, &json!({ "comments": [{ "id": long(71), "author": person(&long(1), "Me"), "content": "lol", "createdAt": MS }] }).to_string()); let k = a.house.posts.iter().position(|p| p.id == v).unwrap(); assert_eq!(a.house.posts[k].notes.iter().filter(|n| n.text == "lol").count(), 2);
    let mut a = in_house(1470.0, 849.0); let q = post(&mut a, "เหมือนเดิม"); a.answer(q, 0, ""); rest(&mut a); a.net_fresh(); let c = paths(&mut a); let q = c.iter().rev().find(|c| c.1 == "/api/feed").expect("asked").0; a.answer(q, 200, &json!({ "posts": [{ "id": long(72), "author": person(&long(1), "Me"), "caption": "เหมือนเดิม", "media": [{ "url": "/media/x.jpg" }], "createdAt": MS }] }).to_string()); assert_eq!(a.house.posts.iter().filter(|p| p.text == "เหมือนเดิม").count(), 2);
}
#[test] fn a_page_of_somebody_elses_is_no_answer() {
    let html = "<!DOCTYPE html><html><body>Sign in to CafeWifi</body></html>"; let mut a = in_house(1470.0, 849.0); let q = post(&mut a, "จากร้านกาแฟ"); a.answer(q, 200, html); rest(&mut a); let k = a.house.posts.iter().position(|p| p.text == "จากร้านกาแฟ").expect("kept"); assert_eq!(a.unsent(About::Post(k)), Some("รอเน็ต แล้วจะส่งให้เอง"));
    // nor does it sign anybody out
    a.net_fresh(); let c = paths(&mut a); let q = c.iter().rev().find(|c| c.1 == "/api/feed").expect("asked").0; a.answer(q, 401, html); assert!(a.is_in());
    // the server itself is in trouble: that is not your net
    let asks = press(&mut a, Act::Desk(Do::Resend(About::Post(k)))); assert!(uploads(&asks).is_empty(), "its photo is there since the first time"); let q = calls(&asks).iter().find(|c| c.2 == "/api/posts").expect("only the post itself").0; a.answer(q, 502, "<html>Bad gateway</html>"); rest(&mut a); assert_eq!(a.unsent(About::Post(k)), Some("ฝั่ง Warren ขัดข้องอยู่ จะส่งให้เอง"));
}
/// Writes in somebody's guestbook. The number of what was asked of the server, and the name it went out under.
fn sign(a: &mut App, i: usize, t: &str) -> (u32, String) { a.act(Act::Card(i)); rest(a); a.act(Act::Do(play::Deed::Sign)); rest(a); a.asks(); a.typed(t, true); let c = calls(&a.asks()); let c = c.iter().find(|c| c.1 == "POST" && c.2.ends_with("/guestbook")).expect("signed"); assert_eq!(c.3["content"], t); (c.0, c.3["nonce"].as_str().unwrap().into()) }
#[test] fn what_was_written_in_a_guestbook_is_not_lost() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = in_house(w, h); let (v, d) = (who(&a, &long(2)), who(&a, &long(4))); a.house.rooms[d].bond = Bond::Friend; for i in [v, d] { a.house.rooms[i].era = Some(serde_json::from_value(json!({ "id": "2007" })).unwrap()); }
        // two of them, one after the other, and neither gets there
        let (p, n1) = sign(&mut a, v, "แวะมา"); let (q, n2) = sign(&mut a, v, "มาอีกแล้ว"); assert_ne!(n1, n2); assert_eq!(a.book_there(v).count(), 2, "on their way they hang there"); a.answer(p, 0, ""); a.act(Act::Shut); a.answer(q, 500, r#"{"error":{"code":"internal"}}"#); rest(&mut a); assert_eq!(a.book(v).count(), 2); assert_eq!(a.book_there(v).count(), 0, "nothing hangs there as if it were sent");
        // somebody else's guestbook knows nothing of it
        a.act(Act::Card(d)); rest(&mut a); a.act(Act::Do(play::Deed::Sign)); rest(&mut a); assert_eq!(a.text("sign"), ""); a.typed("ครึ่งเดียว", false); rest(&mut a); a.act(Act::Shut); a.act(Act::Card(v)); a.act(Act::Do(play::Deed::Sign)); rest(&mut a); assert_eq!(a.text("sign"), "");
        // closed and opened: all of it is there, says that it was not sent, and goes out under the name it had
        let mut a = reopened(&a); a.asks(); let (v, d) = (who(&a, &long(2)), who(&a, &long(4))); a.act(Act::Card(d)); a.act(Act::Do(play::Deed::Sign)); rest(&mut a); assert_eq!(a.text("sign"), "ครึ่งเดียว"); a.act(Act::Shut); a.act(Act::Card(v)); a.act(Act::Do(play::Deed::Shelf(Shelf::Book))); rest(&mut a); assert!(told(&mut a, "ยังไม่ได้ส่ง")); let k = a.book(v).position(|n| n.id == n1).expect("kept");
        let c = calls(&press(&mut a, Act::Desk(Do::Resend(About::Wall(v, k))))); let c = c.iter().find(|c| c.1 == "POST" && c.2.ends_with("/guestbook")).expect("again"); assert_eq!((c.3["nonce"].as_str(), c.3["content"].as_str()), (Some(n1.as_str()), Some("แวะมา"))); a.answer(c.0, 200, &json!({ "entry": { "id": long(90) } }).to_string()); rest(&mut a); assert_eq!(a.unsent(About::Wall(v, k)), None); assert_eq!(a.book_there(v).count(), 1);
        // and the other one is changed first
        let k = a.book(v).position(|n| n.id == n2).expect("kept"); press(&mut a, Act::Desk(Do::Redo(About::Wall(v, k)))); assert_eq!(a.text("sign"), "มาอีกแล้ว"); assert_eq!(a.book(v).count(), 1);
    }
}
/// What went out to a conversation: the number of the question, and the words in it.
fn told_them(a: &mut App) -> Vec<(u32, String, String)> { calls(&a.asks()).into_iter().filter(|c| c.1 == "POST" && c.2.ends_with("/messages")).map(|c| (c.0, c.3["content"].as_str().unwrap_or("").to_string(), c.3["nonce"].as_str().unwrap_or("").to_string())).collect() }
fn later(a: &mut App, ms: i64) { let now = a.now(); a.clock(now + ms, 420); a.tick(0.01); }
fn got(a: &mut App, q: u32, id: usize) { a.answer(q, 200, &json!({ "message": { "id": long(id), "createdAt": MS } }).to_string()); }
#[test] fn what_is_said_goes_out_by_itself_and_in_order() {
    let mut a = in_house(1470.0, 849.0); say(&mut a, "READY", json!({ "me": person(&long(1), "Me"), "profile": {}, "ops": [], "relationships": [{ "type": "friend", "user": person(&long(2), "Vex") }], "presences": [], "channels": [{ "id": "c-vex", "type": "dm", "members": [person(&long(1), "Me"), person(&long(2), "Vex")] }] })); rest(&mut a); let v = one(&a, &long(2)); a.act(Act::Open(v)); rest(&mut a); a.asks();
    a.utter(v, "หนึ่ง".into(), None, None); a.utter(v, "สอง".into(), None, None); let c = told_them(&mut a); assert_eq!(c.len(), 1, "one at a time"); assert_eq!(c[0].1, "หนึ่ง"); let name = c[0].2.clone(); a.answer(c[0].0, 0, "");
    // the line was never away. The second does not overtake the first, and a third waits behind them
    assert!(told_them(&mut a).is_empty()); a.utter(v, "สาม".into(), None, None); assert!(told_them(&mut a).is_empty()); assert!(told(&mut a, "รอเน็ต แล้วจะส่งให้เอง")); a.asks();
    for wait in [2_000, 5_000, 15_000, 30_000, 60_000, 60_000] { later(&mut a, wait - 900); assert!(told_them(&mut a).is_empty(), "{wait}: not yet"); later(&mut a, 1_000); let c = told_them(&mut a); assert_eq!((c.len(), c[0].1.as_str(), c[0].2.as_str()), (1, "หนึ่ง", name.as_str()), "{wait}"); a.answer(c[0].0, if wait == 5_000 { 503 } else { 0 }, ""); if wait == 5_000 { assert!(told(&mut a, "ฝั่ง Warren ขัดข้องอยู่ จะส่งให้เอง")); a.asks(); } }
    later(&mut a, 61_000); for (t, id) in [("หนึ่ง", 91), ("สอง", 92), ("สาม", 93)] { let c = told_them(&mut a); assert_eq!((c.len(), c[0].1.as_str()), (1, t)); got(&mut a, c[0].0, id); } assert!(a.house.talk(v).iter().filter(|m| m.me).all(|m| m.state == State::Said)); assert!(a.net.held_there(v).is_empty());
}
#[test] fn what_is_refused_stands_aside_and_what_is_pressed_goes_now() {
    let mut a = in_house(1470.0, 849.0); let v = one(&a, &long(2)); let To::One(i) = v else { panic!() }; a.house.rooms[i].chat = Some("c-vex".into()); a.act(Act::Open(v)); rest(&mut a); a.asks(); a.utter(v, "ดู example".into(), None, None); a.utter(v, "ถึงยัง".into(), None, None); let c = told_them(&mut a); a.answer(c[0].0, 404, r#"{"error":{"code":"not_found"}}"#); let c = told_them(&mut a); assert_eq!(c[0].1, "ถึงยัง", "the next one is not held up by it"); a.answer(c[0].0, 0, "");
    // pressed for: at once, and what was said before it and waits goes first
    let k = a.house.talk(v).iter().position(|m| m.text == "ดู example").unwrap(); a.act(Act::Again(v, k)); let c = told_them(&mut a); assert_eq!(c[0].1, "ดู example"); got(&mut a, c[0].0, 91); let c = told_them(&mut a); assert_eq!(c[0].1, "ถึงยัง"); got(&mut a, c[0].0, 92); assert!(a.net.held_there(v).is_empty());
    // one that has to be changed goes back into the field, to what is being written there
    a.utter(v, "ลิงก์นี้".into(), None, None); let c = told_them(&mut a); a.answer(c[0].0, 403, LINK); a.drafts.insert(v, "กำลังพิมพ์".into()); let k = a.house.talk(v).iter().position(|m| m.text == "ลิงก์นี้").unwrap(); a.act(Act::Again(v, k)); assert_eq!(a.drafts[&v], "ลิงก์นี้\nกำลังพิมพ์"); a.drafts.clear();
    // the list says so when the last thing did not get there
    a.utter(v, "ไม่ถึง".into(), None, None); let c = told_them(&mut a); a.answer(c[0].0, 0, ""); a.act(Act::Tab(Place::Chats)); a.chat = None; rest(&mut a); assert!(told(&mut a, "รอส่ง: ไม่ถึง"));
}
#[test] fn a_login_that_ran_out_takes_nothing_with_it() {
    let mut a = in_house(1470.0, 849.0); let v = one(&a, &long(2)); let To::One(i) = v else { panic!() }; a.house.rooms[i].chat = Some("c-vex".into()); a.act(Act::Open(v)); rest(&mut a); a.asks(); a.utter(v, "ค้างอยู่".into(), None, None); let c = told_them(&mut a); a.answer(c[0].0, 0, ""); let q = post(&mut a, "โพสต์ค้าง"); a.answer(q, 0, ""); let (q, _) = sign(&mut a, i, "สมุดค้าง"); a.answer(q, 0, ""); a.act(Act::Shut); a.drafts.insert(v, "ร่างไว้".into());
    a.house.rooms[i].talk.push(Msg { id: long(99), text: "ความลับของเขา".into(), ..Msg::default() }); a.net_fresh(); let c = paths(&mut a); let q = c.iter().find(|c| c.1 == "/api/feed").expect("asked").0; a.answer(q, 401, r#"{"error":{"code":"unauthorized"}}"#); assert!(!a.is_in()); assert!(told(&mut a, "เก็บไว้ให้แล้ว")); let file = a.saved(); assert!(file.contains("ค้างอยู่") && file.contains("my-1"), "on the disk, with its photo"); assert!(!file.contains("ความลับของเขา"), "and nothing that others said");
    // somebody else signs in: they see nothing of it, and it is still there when they are gone
    let mut a = reopened(&a); a.move_in_as(&long(7)); let all = |a: &App| a.house.posts.iter().any(|p| p.text == "โพสต์ค้าง") || a.house.rooms.iter().any(|r| r.talk.iter().any(|m| m.text == "ค้างอยู่") || r.book.iter().any(|n| n.text == "สมุดค้าง")); assert!(!all(&a)); a.act(Act::SignOut); rest(&mut a); assert!(!a.is_in()); a.asks();
    // they come back: all of it is where it was, and what was said goes out by itself
    a.move_in_as(&long(1)); let c = paths(&mut a); let h = c.iter().find(|c| c.1 == "/api/home").expect("the first screen").0; a.answer(h, 200, &home().to_string()); let v = one(&a, &long(2)); let To::One(i) = v else { panic!() }; assert!(a.house.posts.iter().any(|p| p.text == "โพสต์ค้าง" && p.photos == ["my-1"])); assert_eq!(a.book(i).filter(|n| n.text == "สมุดค้าง").count(), 1); assert_eq!(a.drafts.get(&v).map(String::as_str), Some("ร่างไว้")); a.socket(true); a.asks(); say(&mut a, "READY", json!({ "me": person(&long(1), "Me"), "profile": {}, "ops": [], "relationships": [{ "type": "friend", "user": person(&long(2), "Vex") }], "presences": [], "channels": [{ "id": "c-vex", "type": "dm", "members": [person(&long(1), "Me"), person(&long(2), "Vex")] }] })); assert_eq!(told_them(&mut a).iter().map(|c| c.1.as_str()).collect::<Vec<_>>(), ["ค้างอยู่"]);
    // whoever signs out themselves was asked, and it is gone
    a.act(Act::SignOut); rest(&mut a); a.net_sign_out(); assert!(!a.saved().contains("โพสต์ค้าง"));
}
#[test] fn a_line_that_does_not_open_asks_whether_the_login_is_over() {
    let mut a = in_house(1470.0, 849.0); a.socket(false); assert!(!paths(&mut a).iter().any(|c| c.1 == "/api/me"), "it was open: that is only the net"); a.socket(false); let c = paths(&mut a); let q = c.iter().find(|c| c.1 == "/api/me").expect("asked at once").0; a.socket(false); assert!(!paths(&mut a).iter().any(|c| c.1 == "/api/me"), "once at a time"); a.answer(q, 401, r#"{"error":{"code":"unauthorized"}}"#); assert!(!a.is_in());
}
#[test] fn nothing_lies_under_the_button_on_any_phone() {
    // every way up, with the keyboard and without
    for (w, h, keys) in [(402.0, 874.0, 336.0), (375.0, 667.0, 260.0), (750.0, 402.0, 219.0), (832.0, 440.0, 219.0), (834.0, 1210.0, 402.0), (1210.0, 834.0, 474.0)] { for up in [0.0, keys] { for (story, n) in [(false, 0), (false, 1), (false, 3), (false, 10), (true, 0), (true, 1)] {
        let mut a = in_house(w, h); a.act(if story { Act::NewStory } else { Act::NewPost }); for k in 0..n { a.add_photo(&format!("my-{k}")); } a.keyboard(up); rest(&mut a); let what = format!("{w}x{h}, keyboard {up}, {n} photos, story {story}");
        let all: Vec<(Act, [f32; 4])> = a.hits.iter().filter(|h| matches!(h.act, Act::Publish | Act::Drop(_) | Act::Attach | Act::Look(_) | Act::Type(_) | Act::Desk(Do::Open(Desk::Set(super::super::settings::Set::Seen))))).map(|h| (h.act, [h.c[0] - h.half[0], h.c[1] - h.half[1], h.c[0] + h.half[0], h.c[1] + h.half[1]])).collect();
        assert!(all.iter().any(|x| x.0 == Act::Publish) && all.iter().any(|x| matches!(x.0, Act::Type(_))), "{what}");
        for (k, (x, r)) in all.iter().enumerate() { assert!(r[3] <= h - up + 1.0, "{x:?} is under the keyboard: {what}"); for (y, s) in &all[k + 1..] { if x == y { continue; } let (i, j) = (r[2].min(s[2]) - r[0].max(s[0]), r[3].min(s[3]) - r[1].max(s[1])); assert!(i <= 1.0 || j <= 1.0, "{x:?} lies on {y:?} by {i} x {j}: {what}"); } }
    } } }
}
