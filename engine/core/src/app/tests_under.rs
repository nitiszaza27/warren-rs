//! What is said under a post: a conversation like any other. And the stage, where the things of an open post are looked at one by one.
use super::first_screen::{home, long};
use super::*;
use super::super::{account::{About, Desk, Do, Last}, over::Over};

const BOTH: [(f32, f32); 2] = [(1470.0, 849.0), (390.0, 844.0)];
/// Signed in, with the post of a friend open, and `said` under it as the server tells it.
fn under(w: f32, h: f32, said: Value) -> (App, To, usize) {
    let mut a = open(sample(), w, h); a.asks(); a.move_in_as(&long(1)); let q = calls(&a.asks()).into_iter().find(|c| c.2 == "/api/home").expect("the first screen").0; a.answer(q, 200, &home().to_string()); a.socket(true); say(&mut a, "READY", ready()); rest(&mut a); a.asks();
    let k = a.house.posts.iter().position(|p| p.id == long(50)).expect("vex's"); a.house.posts[k].said = said.as_array().map_or(0, |s| s.len() as u32); a.act(Act::Post(k)); let q = asked(&a.asks()).expect("they are asked for"); a.answer(q, 200, &json!({ "comments": said }).to_string()); rest(&mut a); assert_eq!(visits(&a.asks()).last().map(|v| v["p"].clone()), Some(json!(long(50))), "the server knows which one is open"); rest(&mut a); let to = a.whom("note").expect("it is open"); (a, to, k)
}
fn ready() -> Value { let h = home(); json!({ "me": h["me"], "profile": {}, "ops": ["VISIT"], "relationships": h["relationships"], "presences": [], "channels": h["channels"] }) }
fn asked(v: &[Ask]) -> Option<u32> { calls(v).into_iter().find(|c| c.1 == "GET" && c.2.starts_with(&format!("/api/posts/{}/comments?", long(50)))).map(|c| c.0) }
fn posted(v: &[Ask]) -> Vec<(u32, Value)> { calls(v).into_iter().filter(|c| c.1 == "POST" && c.2 == format!("/api/posts/{}/comments", long(50))).map(|c| (c.0, c.3)).collect() }
fn vex(id: usize, t: &str) -> Value { json!({ "id": long(id), "postId": long(50), "author": person(&long(2), "Vex"), "content": t, "createdAt": MS - 5_000 }) }
fn texts(a: &App, to: To) -> Vec<(&str, State)> { a.house.talk(to).iter().map(|m| (m.text.as_str(), m.state)).collect() }
fn seen(a: &mut App, t: &str) -> bool { a.spoken().iter().any(|s| s.words.contains(t)) }
fn visits(v: &[Ask]) -> Vec<Value> { v.iter().filter_map(|x| if let Ask::Tell { text } = x { serde_json::from_str::<Value>(text).ok().filter(|v| v["op"] == "VISIT").map(|v| v["d"].clone()) } else { None }).collect() }

/// The one line of it that a post shows at home calls people as the conversation does: by their name, not by their handle.
#[test] fn a_comment_on_a_card_calls_people_by_name() {
    for (w, h) in BOTH {
        let (a, to, k) = under(w, h, json!([vex(80, "รอ @mew อยู่")])); let me = a.house.rooms[0].handle.clone(); assert!(!me.is_empty()); let mut a = a; a.house.posts[k].notes[0].text = format!("รอ @{me} อยู่");
        let m = a.house.posts[k].notes[0].clone(); let line = a.said_last_under(k).expect("it is shown").1; assert_eq!(line, a.called_out(to, &m)); assert!(!line.contains(&format!("@{me}")) && line.contains(&format!("@{}", a.house.rooms[0].name)), "{line}");
    }
}
#[test] fn a_comment_is_answered_marked_and_taken_back_as_in_a_chat() {
    for (w, h) in BOTH {
        let (mut a, to, k) = under(w, h, json!([vex(80, "ไปไหนมา"), vex(81, "สวย")])); a.fingers(w < 760.0); rest(&mut a); assert!(seen(&mut a, "ไปไหนมา"));
        // held with a finger, or with a mouse over it
        let r = a.rows.iter().find(|r| r.0 == to && r.1 == 0).expect("it is on the window").2; let at = [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0]; if w < 760.0 { a.down(at[0], at[1]); rest(&mut a); a.up(); } else { a.points(at[0], at[1]); } rest(&mut a);
        press(&mut a, Act::Reply(to, 0)); assert!(seen(&mut a, "ตอบ Vex")); a.asks(); a.typed("ทะเล", true); let c = posted(&a.asks()); assert_eq!(c.len(), 1); let m = a.house.talk(to).last().cloned().expect("said"); assert_eq!((&c[0].1["content"], &c[0].1["replyToId"], &c[0].1["nonce"]), (&json!("ทะเล"), &json!(long(80)), &json!(m.id))); assert_eq!(m.state, State::Going); assert!(!a.re.contains_key(&to));
        a.answer(c[0].0, 200, &json!({ "comment": { "id": long(82), "createdAt": MS } }).to_string()); rest(&mut a); assert_eq!((a.house.talk(to).last().map(|m| m.id.clone()), a.house.posts[k].said), (Some(long(82)), 3)); assert!(seen(&mut a, "ทะเล") && seen(&mut a, "เมื่อกี้"));
        // an emoji, on and off again
        a.asks(); a.act(Act::React(to, 0, 0)); a.act(Act::React(to, 0, 0)); let c: Vec<_> = calls(&a.asks()).into_iter().filter(|c| c.2.contains("/reactions/")).map(|c| (c.1, c.2.starts_with(&format!("/api/posts/{}/comments/{}/reactions/", long(50), long(80))))).collect(); assert_eq!(c, [("PUT".to_string(), true), ("DELETE".to_string(), true)]);
        // one's own is taken back where it stands; somebody else's can be told about
        a.act(Act::Menu(to, 2)); rest(&mut a); press(&mut a, Act::Desk(Do::Open(Desk::Sure(Last::Delete(About::Note(k, 2)))))); rest(&mut a); assert_eq!(a.house.talk(to).len(), 3, "it is asked first"); press(&mut a, Act::Desk(Do::Send)); assert!(calls(&a.asks()).iter().any(|c| c.1 == "DELETE") || a.house.talk(to).len() == 2); assert_eq!((a.house.talk(to).len(), a.house.posts[k].said), (2, 2)); a.act(Act::Menu(to, 1)); rest(&mut a); assert!(spot(&a, Act::Desk(Do::Open(Desk::Sure(Last::Delete(About::Note(k, 1)))))).is_none()); press(&mut a, Act::Desk(Do::Open(Desk::More(About::Note(k, 1))))); assert!(matches!(a.over, Some(Over::Desk(Desk::More(About::Note(..))))));
        a.act(Act::Shut); rest(&mut a); assert!(a.open_post().is_some(), "back where it was asked");
    }
}
#[test] fn what_somebody_says_under_an_open_post_is_there_at_once() {
    for (w, h) in BOTH {
        let (mut a, to, k) = under(w, h, json!([vex(80, "หนึ่ง")])); 
        say(&mut a, "COMMENT_CREATE", vex(81, "สอง")); say(&mut a, "COMMENT_CREATE", vex(81, "สอง")); rest(&mut a); assert_eq!(texts(&a, to), [("หนึ่ง", State::Said), ("สอง", State::Said)]); assert_eq!(a.house.posts[k].said, 2); assert!(seen(&mut a, "สอง")); assert!(a.toast.is_none() && !a.asks().iter().any(|x| matches!(x, Ask::Ring { .. })), "the bell tells of it");
        // from another machine of mine, and what this one sent and the answer to it was lost
        let mut mine = vex(82, "ของฉัน"); mine["author"] = person(&long(1), "Me"); say(&mut a, "COMMENT_CREATE", mine); rest(&mut a); assert!(a.house.talk(to)[2].me);
        a.send_off(to, "สาม"); let name = a.house.talk(to)[3].id.clone(); let mut mine = vex(83, "สาม"); mine["author"] = person(&long(1), "Me"); mine["nonce"] = json!(name); say(&mut a, "COMMENT_CREATE", mine); assert_eq!((a.house.talk(to).len(), a.house.talk(to)[3].id.as_str(), a.house.talk(to)[3].state), (4, long(83).as_str(), State::Said));
        // emoji of others and of mine, and gone again
        say(&mut a, "COMMENT_REACT", json!({ "postId": long(50), "id": long(80), "emoji": "🔥", "n": 2 })); say(&mut a, "COMMENT_REACT", json!({ "postId": long(50), "id": long(80), "emoji": "🔥", "n": 3, "me": true })); assert_eq!(a.house.talk(to)[0].marks.iter().map(|m| (m.e.as_str(), m.n, m.me)).collect::<Vec<_>>(), [("🔥", 3, true)]); say(&mut a, "COMMENT_REACT", json!({ "postId": long(50), "id": long(80), "emoji": "🔥", "n": 0, "me": false })); assert!(a.house.talk(to)[0].marks.is_empty());
        say(&mut a, "COMMENT_DELETE", json!({ "postId": long(50), "id": long(81) })); rest(&mut a); assert_eq!(a.house.posts[k].said, 3); assert!(!seen(&mut a, "สอง")); say(&mut a, "COMMENT_CREATE", json!({ "postId": long(59), "id": long(90), "content": "x" })); assert_eq!(a.house.posts[k].said, 3);
    }
}
#[test] fn under_a_bad_line_it_waits_and_goes_in_order() {
    let (mut a, to, k) = under(390.0, 844.0, json!([vex(80, "หนึ่ง")])); a.act(Act::Reply(to, 0)); a.send_off(to, "a"); a.send_off(to, "b"); let c = posted(&a.asks()); assert_eq!(c.len(), 1, "one after the other"); a.answer(c[0].0, 0, ""); a.socket(false); rest(&mut a); assert_eq!(texts(&a, to)[1..], [("a", State::Failed), ("b", State::Failed)]); assert!(seen(&mut a, "รอเน็ต แล้วจะส่งให้เอง"));
    // the app is closed over it, and opened again when there is a line
    let mut b = App::new(serde_json::from_str(&a.saved()).expect("reads")); b.manner("th", true); b.resize(390.0, 844.0, 1.0, [0.0; 2]); b.clock(MS + 60_000, 420); assert_eq!(b.house.posts.iter().find(|p| p.id == long(50)).expect("kept").notes.len(), 3); b.socket(true); say(&mut b, "READY", ready()); let c = posted(&b.asks()); assert_eq!(c.iter().map(|c| c.1["content"].clone()).collect::<Vec<_>>(), ["a"], "it goes by itself, with nobody looking"); assert_eq!(c[0].1["replyToId"], json!(long(80)));
    // here the line comes back: what was said meanwhile is asked for, and it is said again which post is open
    a.asks(); a.socket(true); say(&mut a, "READY", ready()); rest(&mut a); let v = a.asks(); let q = asked(&v).expect("asked for anew"); assert_eq!(visits(&v).last().map(|v| v["p"].clone()), Some(json!(long(50)))); let c = posted(&v); assert_eq!(c.len(), 1); a.answer(q, 200, &json!({ "comments": [vex(80, "หนึ่ง"), vex(84, "ระหว่างนั้น")] }).to_string()); assert_eq!((a.house.talk(to).len(), a.house.posts[k].said), (4, 4));
    a.answer(c[0].0, 200, &json!({ "comment": { "id": long(85), "createdAt": MS } }).to_string()); let c = posted(&a.asks()); assert_eq!(c[0].1["content"], json!("b")); a.answer(c[0].0, 410, &json!({ "error": { "code": "gone" } }).to_string()); assert!(!a.house.talk(to).iter().any(|m| m.text == "b"), "it did get there, and was taken away since"); assert_eq!(a.house.posts[k].said, 3);
}
#[test] fn under_a_post_that_is_not_out_yet_it_waits_for_the_post() {
    let (mut a, _, _) = under(1470.0, 849.0, json!([])); a.act(Act::Shut); a.act(Act::NewPost); a.typed("วันนี้ฝนตก", false); a.texts.insert("caption", "วันนี้ฝนตก".into()); a.asks(); a.act(Act::Publish); let q = calls(&a.asks()).into_iter().find(|c| c.2 == "/api/posts").expect("on its way"); let k = a.house.posts.iter().position(|p| p.text == "วันนี้ฝนตก").expect("here");
    a.act(Act::Post(k)); let to = a.whom("note").expect("open"); a.send_off(to, "ลืมบอก"); assert!(!calls(&a.asks()).iter().any(|c| c.2.contains("/comments"))); a.answer(q.0, 200, &json!({ "post": { "id": long(70) } }).to_string()); let c = calls(&a.asks()); assert!(c.iter().any(|c| c.1 == "POST" && c.2 == format!("/api/posts/{}/comments", long(70)) && c.3["content"] == "ลืมบอก"), "{c:?}"); assert_eq!(a.open_post(), Some(long(70)), "it is still the one that is open"); assert_eq!(a.whom("note"), Some(to));
}
#[test] fn what_was_said_long_before_is_asked_for() {
    for (w, h) in BOTH {
        let last: Vec<Value> = (200..250).map(|n| vex(n, &format!("ที่ {n}"))).collect(); let (mut a, to, k) = under(w, h, json!(last)); a.house.posts[k].said = 53; rest(&mut a); a.asks(); let pane = if w < 760.0 { Pane::Post } else { Pane::Over }; a.slide(pane, [0.0, 9e4]); a.frame(); let v = press(&mut a, Act::Before(to)); let q = calls(&v).into_iter().find(|c| c.2 == format!("/api/posts/{}/comments?limit=50&before={}", long(50), long(200))).unwrap_or_else(|| panic!("{:?}", calls(&v))).0;
        a.answer(q, 200, &json!({ "comments": [vex(100, "แรก"), vex(101, "b"), vex(102, "c")] }).to_string()); rest(&mut a); assert_eq!((a.house.talk(to).len(), a.house.talk(to)[0].text.as_str()), (53, "แรก")); assert!(spot(&a, Act::Before(to)).is_none(), "that is all of it");
    }
}
#[test] fn photos_and_what_was_begun_belong_to_the_post_they_were_meant_for() {
    for (w, h) in BOTH {
        let (mut a, to, k) = under(w, h, json!([])); a.add_photo("my-1"); a.add_photo("my-2"); assert_eq!(a.laid.get(&to).map(Vec::len), Some(2)); rest(&mut a); press(&mut a, Act::Drop(0)); assert_eq!(a.laid[&to], ["my-2"]); a.typed("ยังไม่จบ", false);
        // looked at another one, and closed the app
        a.act(if w < 760.0 { Act::Back } else { Act::Shut }); let other = a.house.posts.iter().position(|p| p.id != long(50)); if let Some(o) = other { a.act(Act::Post(o)); assert_eq!(a.text("note"), ""); } let b = App::new(serde_json::from_str(&a.saved()).expect("reads")); assert!(b.house.half.values().any(|h| h.text == "ยังไม่จบ" && h.photos == ["my-2"])); a.act(Act::Post(k)); assert_eq!(a.text("note"), "ยังไม่จบ");
        // sent: the photo goes up first, and the words with it
        a.asks(); let v = { a.send_off(to, "ยังไม่จบ"); a.asks() }; let up = v.iter().find_map(|x| if let Ask::Upload { id, kind, key, .. } = x { Some((*id, kind.clone(), key.clone())) } else { None }).expect("the photo"); assert_eq!((up.1.as_str(), up.2.as_str()), ("attachment", "my-2")); a.answer(up.0, 200, r#"{"upload":{"id":"up-1"}}"#); let c = posted(&a.asks()); assert_eq!((&c[0].1["attachmentIds"], &c[0].1["content"]), (&json!(["up-1"]), &json!("ยังไม่จบ"))); assert!(!a.halves().keys().any(|k| k.starts_with("note")));
    }
}
#[test] fn what_is_for_them_alone_goes_into_the_chat() {
    let (mut a, to, k) = under(390.0, 844.0, json!([])); assert!(spot(&a, Act::Alone(true)).is_none(), "nothing to choose before one writes"); press(&mut a, Act::Type("note")); press(&mut a, Act::Alone(true)); assert!(seen(&mut a, "บอก Vex")); a.add_photo("my-1"); a.typed("คิดถึง", true); let v = one(&a, &long(2)); let t: Vec<_> = a.house.talk(v).iter().rev().take(2).map(|m| (m.text.clone(), m.photo.clone(), m.card.as_ref().map(|c| c.id.clone()))).collect(); assert_eq!(t, [(String::new(), Some("my-1".into()), None), ("คิดถึง".into(), None, Some(long(50)))]); assert!(a.house.talk(to).is_empty() && a.house.posts[k].said == 0 && !a.laid.contains_key(&to));
}
#[test] fn whoever_is_called_under_a_post_is_somebody_who_is_there() {
    let (mut a, to, _) = under(1470.0, 849.0, json!([vex(80, "ไง")])); press(&mut a, Act::Type("note")); a.typed("ดูนี่ @ve", false); rest(&mut a); let who = who(&a, &long(2)); assert_eq!(a.offered_names("note").len(), 1); assert!(a.names_at().is_some(), "{to:?} {who}"); a.key("return"); assert_eq!(a.text("note"), "ดูนี่ @vex ");
}

#[test] fn one_can_write_wherever_one_has_scrolled_to() {
    for (w, h) in BOTH {
        let said: Vec<Value> = (200..220).map(|n| vex(n, &format!("ที่ {n}"))).collect(); let (mut a, to, _) = under(w, h, json!(said)); let x = if w < 760.0 { 200.0 } else { a.hits.iter().find(|h| h.act == Act::Type("note")).expect("a field").c[0] };
        for y in [-900.0, 300.0, 900.0] { a.wheel(x, 400.0, 0.0, y, 1); a.wheel(x, 400.0, 0.0, 0.0, 2); rest(&mut a); let v = press(&mut a, Act::Type("note")); assert!(v.contains(&Ask::Focus) && !v.contains(&Ask::Blur), "{v:?}"); assert!(a.typing && a.field().is_some_and(|f| f.id == "note")); a.typed("อ", false); assert_eq!(a.drafts.get(&to).map(String::as_str), Some("อ")); a.is_typing(false); rest(&mut a); }
    }
}

#[test] fn a_colour_can_be_read_on_a_bubble_of_nearly_the_same() {
    let mut bad = vec![]; for (_, id) in eras() { for c in ["#c8001e", "#ff2a2a", "#ff5fa2", "#8a5cff", "#2f6bff", "#ffe600", "#ffffff", "#0b0b0d"] {
        let mut a = open(sample(), 390.0, 844.0); a.show(Place::Chats); let to = one(&a, id); a.act(Act::Open(to)); rest(&mut a); a.send_off(to, &format!("[color={c}]readme[/color]")); rest(&mut a); bad.extend(super::a_year_that_brings_little::faint(&mut a).into_iter().filter(|f| f.contains("readme")).map(|f| format!("{id} {c}: {f}")));
    } } assert!(bad.is_empty(), "{}", bad.join("\n"));
}

// ---- several things in one post
/// A post of a friend's with so many photos, `[w, h]` each, open.
fn many(w: f32, h: f32, shapes: &[[f32; 2]]) -> App {
    let mut a = open(sample(), w, h); a.fingers(w < 760.0); let photos: Vec<String> = (0..shapes.len()).map(|n| format!("p-{n}")).collect(); for (p, s) in photos.iter().zip(shapes) { let q = a.pic(p); a.ratios.insert(q, s[0] / s[1]); a.here.insert(q); } a.house.posts.push(Post { id: "p-many".into(), by: "kittie".into(), photos, when: MS, ..Post::default() }); a.act(Act::Post(a.house.posts.len() - 1)); shell(&mut a); rest(&mut a); a
}
/// Which of them can be seen, and how much of the window each takes: what is drawn on the stage.
fn stands(a: &App) -> usize { a.leaf_now() }
#[test] fn the_things_in_a_post_are_looked_at_one_by_one() {
    for shapes in [vec![[960.0, 1280.0]; 2], vec![[1600.0, 900.0], [900.0, 1600.0], [500.0, 3000.0]], vec![[800.0, 800.0], [3000.0, 700.0]]] {
        let mut a = many(390.0, 844.0, &shapes); let stage = a.hits.iter().find(|h| h.act == Act::Pane(Pane::Looks)).expect("there is more than one"); assert_eq!(stage.half[0] * 2.0, 390.0, "across the whole window"); let foot = stage.c[1] + stage.half[1]; assert!(foot < a.floor(), "and the heart and a place to write are under it: {foot}"); assert!(foot > 250.0);
        // a finger turns to the next one; past the last there is nothing; a tap opens it
        drag(&mut a, [300.0, 200.0], [60.0, 210.0]); assert_eq!(stands(&a), 1); for _ in 0..4 { drag(&mut a, [300.0, 200.0], [60.0, 210.0]); } assert_eq!(stands(&a), shapes.len() - 1); assert!(a.open_post().is_some());
        // back to the first, and from there out of the post
        for _ in 1..shapes.len() { drag(&mut a, [60.0, 200.0], [300.0, 210.0]); assert!(a.open_post().is_some()); } assert_eq!(stands(&a), 0); drag(&mut a, [60.0, 200.0], [360.0, 210.0]); assert!(a.open_post().is_none(), "at the first, it goes back");
    }
    // a little is not enough
    let mut a = many(390.0, 844.0, &[[1.0, 1.0]; 3]); a.down(200.0, 200.0); for n in 0..30 { a.moved(200.0 - n as f32, 200.0); a.tick(1.0 / 60.0); } for _ in 0..20 { a.tick(1.0 / 60.0); } a.up(); rest(&mut a); assert_eq!(stands(&a), 0);
}
#[test] fn with_a_mouse_and_keys_too() {
    let mut a = many(1470.0, 849.0, &[[960.0, 1280.0], [1600.0, 900.0], [900.0, 900.0]]); assert!(spot(&a, Act::Leaf(usize::MAX)).is_none()); let next = |a: &mut App, n: usize| { press(a, Act::Leaf(n)); }; next(&mut a, 1); assert_eq!(stands(&a), 1); a.key("right"); rest(&mut a); a.key("right"); rest(&mut a); assert_eq!(stands(&a), 2); a.key("left"); rest(&mut a); assert_eq!(stands(&a), 1);
    // two fingers on a trackpad: one flick is one thing, however long it glides
    let p = a.hits.iter().find(|h| h.act == Act::Pane(Pane::Looks)).expect("the stage").c; a.wheel(p[0], p[1], 0.0, 0.0, 1); for _ in 0..12 { a.wheel(p[0], p[1], 30.0, 0.0, 1); a.tick(1.0 / 60.0); } a.wheel(p[0], p[1], 0.0, 0.0, 2); for _ in 0..30 { a.wheel(p[0], p[1], 20.0, 0.0, 3); a.tick(1.0 / 60.0); } rest(&mut a); assert_eq!(stands(&a), 0); assert!(a.over.is_some());
    a.key("escape"); assert!(a.over.is_none()); let mut a = many(1470.0, 849.0, &[[960.0, 1280.0]]); assert!(!a.hits.iter().any(|h| h.act == Act::Pane(Pane::Looks)), "one alone does not turn"); a.key("right"); assert_eq!(stands(&a), 0);
}
#[test] fn opened_it_has_the_whole_window_and_the_others_are_beside_it() {
    let mut a = many(390.0, 844.0, &[[960.0, 1280.0], [500.0, 6000.0]]); let q = |a: &mut App, n: usize| { let Pic::Photo(k) = a.pic(&format!("p-{n}")) else { panic!() }; Act::Peek(k) }; let first = q(&mut a, 0); press(&mut a, first); assert!(matches!(a.over, Some(Over::Peek(_)))); drag(&mut a, [300.0, 400.0], [60.0, 410.0]); assert_eq!(stands(&a), 1);
    // it is far longer than the window: one reads down it
    drag(&mut a, [200.0, 700.0], [200.0, 200.0]); let r = a.rolls[&Pane::Strip]; assert!(r[0] > 300.0 && r[1] > 3000.0, "{r:?}"); tap(&mut a, 200.0, 400.0); assert!(a.over.is_none()); assert_eq!(stands(&a), 1, "it is still the one on the stage"); assert!(a.open_post().is_some());
}

// ---- on the plate, in the feed
#[test] fn the_last_thing_said_stands_on_the_plate_and_leads_there() {
    for (w, h) in BOTH {
        let last: Vec<Value> = (200..230).map(|n| vex(n, &format!("ที่ {n}"))).collect(); let (mut a, _, k) = under(w, h, json!(last)); a.act(if w < 760.0 { Act::Back } else { Act::Shut }); rest(&mut a); let words = |a: &mut App| a.spoken().into_iter().find(|s| s.id == format!("{:?}", Act::Below(k))).map(|s| s.words); let was = words(&mut a).expect("it can be pressed"); assert!(was.contains("Vex") && was.contains("ที่ 229") && was.contains("30"), "{was}"); for _ in 0..600 { a.tick(1.0 / 60.0); } a.frame(); assert_eq!(words(&mut a), Some(was), "it stands still");
        press(&mut a, Act::Below(k)); assert_eq!(a.open_post(), Some(long(50))); assert!(seen(&mut a, "ที่ 229") && !seen(&mut a, "ที่ 200"), "at the end of what was said"); assert!(!a.typing);
        // while that is what one looks at, what comes stays in sight; not when one reads further up
        say(&mut a, "COMMENT_CREATE", vex(300, "ใหม่")); rest(&mut a); assert!(seen(&mut a, "ใหม่")); let pane = if w < 760.0 { Pane::Post } else { Pane::Over }; a.slide(pane, [0.0, 9e4]); rest(&mut a); let at = a.rolls[&pane][0]; say(&mut a, "COMMENT_CREATE", vex(301, "อีก")); rest(&mut a); assert_eq!(a.rolls[&pane][0], at);
        // a picture, and nothing at all
        a.act(if w < 760.0 { Act::Back } else { Act::Shut }); a.house.posts[k].notes.push(Msg { id: "x".into(), by: long(2), photo: Some("p".into()), ..Msg::default() }); a.house.posts[k].said += 1; rest(&mut a); assert!(words(&mut a).is_some_and(|w| w.contains("ส่งรูป"))); a.house.posts[k].notes.clear(); a.house.posts[k].said = 0; rest(&mut a); assert!(words(&mut a).is_some_and(|w| w.contains("พูดอะไรกับ Vex"))); let v = press(&mut a, Act::Below(k)); assert!(v.contains(&Ask::Focus) && a.live == "note", "nobody said anything: one begins");
    }
}

// ---- on a phone: the keyboard over it, and a thumb
/// Pressed to write in, with a phone's keyboard coming up under it.
fn write(a: &mut App) { let v = press(a, Act::Type("note")); assert!(v.contains(&Ask::Focus)); keys(a, 336.0); }
/// The keyboard comes, or goes, in a quarter of a second; and then nothing more happens.
fn keys(a: &mut App, to: f32) { let from = a.keys; if to == 0.0 { a.is_typing(false); } for n in 1..=15 { a.keyboard(from + (to - from) * n as f32 / 15.0); a.tick(1.0 / 60.0); a.frame(); } for _ in 0..40 { a.tick(1.0 / 60.0); a.frame(); } }
/// Where that one lies, and between what it can be seen: under the head of the window, over the place to write.
fn lies(a: &App, to: To, m: usize) -> Option<[f32; 2]> { a.rows.iter().find(|r| r.0 == to && r.1 == m).map(|r| [r.2[1], r.2[1] + r.2[3]]) }
fn room(a: &App) -> [f32; 2] { let h = a.hits.iter().rev().find(|h| h.act == Act::Bar("note")).expect("the place to write"); [a.top + super::super::post::HEAD, h.c[1] - h.half[1]] }
fn whole(a: &App, to: To, m: usize) -> bool { let r = room(a); lies(a, to, m).is_some_and(|l| l[0] >= r[0] - 1.0 && l[1] <= r[1] + 1.0) }
/// A phone, with two photos put up and so many things said under them.
fn phone_with(n: usize) -> (App, To) { let said: Vec<Value> = (0..n).map(|k| vex(200 + k, &format!("ที่ {k}"))).collect(); let (mut a, to, k) = under(402.0, 874.0, json!(said)); a.fingers(true); a.resize(402.0, 874.0, 2.0, [62.0, 34.0]); let photos = vec!["p-0".to_string(), "p-1".to_string()]; for p in &photos { let q = a.pic(p); a.ratios.insert(q, 0.75); a.here.insert(q); } a.house.posts[k].photos = photos; rest(&mut a); (a, to) }
#[test] fn whoever_writes_has_the_last_words_over_the_keyboard() {
    for n in [1, 3, 62] {
        let (mut a, to) = phone_with(n); let was = a.rolls[&Pane::Post][0]; write(&mut a); assert!(whole(&a, to, n - 1), "{n}: {:?} in {:?}", lies(&a, to, n - 1), room(&a)); assert!(room(&a)[1] < 874.0 - 336.0);
        // somebody says something meanwhile: that is the last now
        say(&mut a, "COMMENT_CREATE", vex(300, "อีก")); rest(&mut a); assert!(whole(&a, to, n), "{n}"); keys(&mut a, 0.0); if n == 62 { assert_eq!(a.rolls[&Pane::Post][0], was); }
        // and with the keyboard gone one is where one was
        let (mut a, _) = phone_with(n); write(&mut a); a.typed("ยังไม่ส่ง", false); keys(&mut a, 0.0); assert_eq!(a.rolls[&Pane::Post][0], was, "{n}");
        // what one said oneself is what one looks at, before and after
        let (mut a, to) = phone_with(n); write(&mut a); a.typed("ของเรา", true); rest(&mut a); assert!(whole(&a, to, n)); keys(&mut a, 0.0); assert!(whole(&a, to, n), "{n}");
    }
    // on a tablet the sheet gets lower with the keyboard, and it goes the same way
    let said: Vec<Value> = (0..40).map(|k| vex(200 + k, &format!("ที่ {k}"))).collect(); let (mut a, to, _) = under(1024.0, 1366.0, json!(said)); a.fingers(true); rest(&mut a); let was = a.rolls[&Pane::Over][0]; a.act(Act::Type("note")); shell(&mut a); keys(&mut a, 420.0); assert!(lies(&a, to, 39).is_some_and(|l| l[1] <= room(&a)[1] + 1.0), "{:?} {:?}", lies(&a, to, 39), room(&a)); keys(&mut a, 0.0); assert_eq!(a.rolls[&Pane::Over][0], was);
    // with nothing said there is only the photo to look at
    let (mut a, _) = phone_with(0); let k = a.house.posts.iter().position(|p| p.id == long(50)).expect("vex's"); assert_eq!(a.house.posts[k].said, 0); write(&mut a); assert_eq!(a.rolls[&Pane::Post][0], 0.0);
}
#[test] fn whoever_answers_an_older_one_sees_that_one() {
    let (mut a, to) = phone_with(62); a.slide(Pane::Post, [0.0, -1500.0]); rest(&mut a); let was = a.rolls[&Pane::Post][0]; assert!(was > 1000.0); let seen: Vec<usize> = (0..62).filter(|m| whole(&a, to, *m)).collect(); assert!(seen.len() > 4, "{seen:?}");
    // the lowest of those that can be seen would be under the keyboard, the highest stays where it is
    for m in [seen[0], seen[seen.len() - 1]] { let at = lies(&a, to, m); a.act(Act::Reply(to, m)); shell(&mut a); keys(&mut a, 336.0); assert!(whole(&a, to, m), "{m}: {:?} in {:?}", lies(&a, to, m), room(&a)); if m == seen[0] { assert_eq!(lies(&a, to, m), at); } assert!(!whole(&a, to, 61)); keys(&mut a, 0.0); a.act(Act::NoReply); keys(&mut a, 0.0); assert_eq!(a.rolls[&Pane::Post][0], was); }
    // only writing there, whatever stood lowest still does; and it is a talk that moves with its keyboard, not after it
    let last = seen[seen.len() - 1]; press(&mut a, Act::Type("note")); for n in 1..=15 { a.keyboard(336.0 * n as f32 / 15.0); a.tick(1.0 / 60.0); a.frame(); assert!(whole(&a, to, last), "at {n}"); } keys(&mut a, 0.0); assert_eq!(a.rolls[&Pane::Post][0], was);
    // another one is chosen while the keyboard is there, and then none
    press(&mut a, Act::Type("note")); keys(&mut a, 336.0); let up = (0..62).find(|m| whole(&a, to, *m)).expect("some are seen"); a.act(Act::Reply(to, up)); keys(&mut a, 336.0); assert!(whole(&a, to, up)); press(&mut a, Act::NoReply); keys(&mut a, 336.0); assert!(whole(&a, to, last)); 
    // moved by hand it stays where the hand left it
    a.slide(Pane::Post, [0.0, 400.0]); rest(&mut a); let at = a.rolls[&Pane::Post][0]; keys(&mut a, 0.0); assert_eq!(a.rolls[&Pane::Post][0], at);
}
#[test] fn a_thumb_lands_low() {
    let hand = |w: f32, h: f32| { let mut a = open(sample(), w, h); a.fingers(true); a.resize(w, h, 2.0, [62.0, 34.0]); rest(&mut a); a }; let low = |a: &mut App, id: &'static str, what: &str| {
        let f = a.hits.iter().rev().find(|h| h.act == Act::Type(id)).unwrap_or_else(|| panic!("{what}: no {id}")); let (x, foot) = (f.c[0], f.c[1] + f.half[1]); let mut y = foot - 6.0; while y < 873.0 { assert!(matches!(a.aim([x, y]), Act::Type(k) | Act::Bar(k) if k == id), "{what}: {:?} at {y} of 874", a.aim([x, y])); y += 5.0; }
        a.asks(); assert!(tap(a, x, 872.0).contains(&Ask::Focus), "{what}"); assert_eq!(a.live, id, "{what}"); };
    // under a post, in a talk, in a crew's room, answering a story
    let (mut a, _) = phone_with(2); low(&mut a, "note", "a post"); let mut a = hand(402.0, 874.0); a.show(Place::Chats); let to = one(&a, "kittie"); a.act(Act::Open(to)); rest(&mut a); low(&mut a, "talk", "a talk");
    let mut a = hand(402.0, 874.0); let to = (0..a.house.groups.len()).map(To::Many).find(|t| a.crew_of(*t).is_some() && a.crew_silent(*t).is_none()).expect("a crew's room"); a.act(Act::Open(to)); rest(&mut a); assert!(matches!(a.place, Place::Crew(_))); low(&mut a, "talk", "a crew's room");
    let mut a = hand(402.0, 874.0); let k = who(&a, "kittie"); a.act(Act::Story(k)); rest(&mut a); low(&mut a, "reply", "a story");
    // what stands in the bar is still what is meant by a press on it, or just beside it
    let (mut a, _) = phone_with(2); a.typed("มีคำ", false); write(&mut a); let s = a.hits.iter().rev().find(|h| h.act == Act::Send).expect("it can be sent"); assert_eq!(a.aim([s.c[0], s.c[1] + s.half[1] + 5.0]), Act::Send);
    // looking for somebody
    let mut a = hand(402.0, 874.0); a.act(Act::Seek); rest(&mut a); let f = a.hits.iter().rev().find(|h| h.act == Act::Type("find")).expect("it can be looked for"); assert_eq!(a.aim([f.c[0], f.c[1] + f.half[1] + 5.0]), Act::Type("find"));
}
#[test] fn what_one_says_can_be_read_whatever_colour_ones_page_is() {
    for (_, id) in eras() { for d in 0..72 { for me in [true, false] { let mut a = open(sample(), 390.0, 844.0); let mut s = a.suit(who(&a, id)); s.hue = (d as f32 * 5.0).to_radians(); let c = a.cloth(&s); let mut on = [0.0; 3]; a.pen(|a, pen| { a.bubble(pen, &s, [50.0, 100.0, 200.0, 40.0], me, true, true); on = pen.lies([150.0, 120.0]).expect("it lies on something"); }); let k = super::super::chats::contrast(if me { c.mine } else { c.theirs }, on); assert!(k >= 4.5, "{id} turned by {}: {k:.1}", d * 5); } } }
}

// ---- one stays where one reads
/// Everything that can be seen of a conversation, and where: what one reads.
fn page(a: &App, to: To) -> Vec<(String, f32)> { a.rows.iter().filter(|r| r.0 == to && r.2[3] > 0.0).map(|r| (a.house.talk(to)[r.1].text.clone(), r.2[1])).collect() }
/// Frame after frame for a while: what is seen may never move meanwhile.
fn still(a: &mut App, to: To, was: &[(String, f32)], what: &str) { for n in 0..40 { a.tick(1.0 / 60.0); a.frame(); let now = page(a, to); for (t, y) in was { if let Some(o) = now.iter().find(|o| o.0 == *t) { assert!((o.1 - y).abs() < 1.1, "{what}, frame {n}: {t} went from {y} to {}", o.1); } } assert!(was.iter().filter(|w| now.iter().any(|o| o.0 == w.0)).count() + 3 >= was.len(), "{what}: {was:?} {now:?}"); } }
/// In a window with a talk of so many things open, in a place of this kind.
fn talking(w: f32, h: f32, crew: bool, n: usize) -> (App, To) {
    let mut a = open(sample(), w, h); a.fingers(w < 760.0); let to = if crew { (0..a.house.groups.len()).map(To::Many).find(|t| a.crew_of(*t).is_some() && a.crew_silent(*t).is_none()).expect("a crew's room") } else { one(&a, "kittie") };
    let by = if crew { "kittie".to_string() } else { String::new() }; *a.house.talk_mut(to) = (0..n).map(|k| Msg { id: format!("w-{k}"), text: format!("คำที่ {k}"), by: by.clone(), when: MS - 1_000_000 + k as i64, ..Msg::default() }).collect(); a.show(Place::Chats); a.act(Act::Open(to)); rest(&mut a); rest(&mut a); (a, to)
}
fn hears(a: &mut App, to: To, id: &str, t: &str) { let by = if matches!(to, To::Many(_)) { "kittie".to_string() } else { String::new() }; a.hear(to, Msg { id: id.into(), text: t.into(), by, when: MS, ..Msg::default() }); }
#[test] fn whoever_reads_back_in_a_talk_stays_there() {
    for (w, h) in [(1470.0, 849.0), (760.0, 700.0), (390.0, 844.0)] { for crew in [false, true] {
        let (mut a, to) = talking(w, h, crew, 80); let pane = Pane::Talk(to); let news = |a: &App| spot(a, Act::Latest(pane)); assert!(news(&a).is_none());
        // at the end, what comes is there, and nothing has to be said of it
        hears(&mut a, to, "n-0", "ศูนย์"); rest(&mut a); rest(&mut a); assert!(seen(&mut a, "ศูนย์")); assert!(news(&a).is_none());
        a.slide(pane, [0.0, 900.0]); rest(&mut a); let was = page(&a, to); assert!(was.len() > 6, "{was:?}"); still(&mut a, to, &was, "nothing happens"); assert!(news(&a).is_none());
        for n in 1..=3 { hears(&mut a, to, &format!("n-{n}"), &format!("ใหม่ {n}")); still(&mut a, to, &was, "somebody talks on"); } assert!(news(&a).is_some()); assert!(seen(&mut a, "ข้อความใหม่ 3"), "how many");
        // a mark put on something further down, a picture of it that gets its size, the dots of somebody who writes
        let last = a.house.talk(to).len() - 1; a.house.talk_mut(to)[last].marks.push(crate::data::Mark { e: "🔥".into(), n: 1, me: false }); still(&mut a, to, &was, "a mark"); a.house.talk_mut(to)[last - 1].photo = Some("p-late".into()); still(&mut a, to, &was, "a picture"); let q = a.pic("p-late"); a.ratios.insert(q, 0.6); a.here.insert(q); still(&mut a, to, &was, "the picture is there"); a.writing.insert(to, (String::new(), a.time + 0.3)); still(&mut a, to, &was, "somebody writes, and stops");
        // an older page of words
        let mut all: Vec<Msg> = (0..30).map(|k| Msg { id: format!("o-{k}"), text: format!("เก่า {k}"), when: MS - 9_000_000 + k as i64, by: if crew { "kittie".into() } else { String::new() }, ..Msg::default() }).collect(); all.append(a.house.talk_mut(to)); *a.house.talk_mut(to) = all; still(&mut a, to, &was, "an older page");
        // it leads there, and is gone; and there one is at the end again
        press(&mut a, Act::Latest(pane)); for _ in 0..40 { a.tick(1.0 / 60.0); a.frame(); } assert!(seen(&mut a, "ใหม่ 1") || w < 1.0, "{:?}", page(&a, to)); assert!(news(&a).is_none() || a.rolls[&pane][0] > 24.0); a.slide(pane, [0.0, -9e4]); rest(&mut a); assert!(news(&a).is_none()); hears(&mut a, to, "n-9", "จบ"); rest(&mut a); rest(&mut a); assert!(seen(&mut a, "จบ")); assert!(news(&a).is_none());
        // more than there is room for: to the first of it, and what was seen on the way down is not new any more
        a.slide(pane, [0.0, 900.0]); rest(&mut a); for n in 0..60 { hears(&mut a, to, &format!("m-{n}"), &format!("เยอะ {n}")); a.tick(0.05); } rest(&mut a); press(&mut a, Act::Latest(pane)); for _ in 0..40 { a.tick(1.0 / 60.0); a.frame(); } { let on = page(&a, to); let has = |t: &str| on.iter().any(|o| o.0 == t); assert!(has("เยอะ 0") && !has("เยอะ 59"), "{on:?}"); } assert!(news(&a).is_some()); a.typed("ตอบ", true); rest(&mut a); rest(&mut a); assert!(news(&a).is_none() && seen(&mut a, "ตอบ"));
    } }
}
#[test] fn whoever_reads_back_under_a_post_stays_there_too() {
    for (w, h) in BOTH {
        let said: Vec<Value> = (200..260).map(|k| vex(k, &format!("ที่ {k}"))).collect(); let (mut a, to, k) = under(w, h, json!(said)); a.fingers(w < 760.0); a.house.posts[k].said = 90; rest(&mut a); let pane = if w < 760.0 { Pane::Post } else { Pane::Over }; let news = |a: &App| spot(a, Act::Latest(pane));
        assert!(news(&a).is_none(), "nothing is new to whoever only just looks"); a.slide(pane, [0.0, -900.0]); rest(&mut a); let was = page(&a, to); assert!(was.len() > 4); say(&mut a, "COMMENT_CREATE", vex(400, "มาใหม่")); still(&mut a, to, &was, "somebody talks on"); assert!(news(&a).is_some() && seen(&mut a, "ข้อความใหม่"));
        // somebody marks one of those above, and an older page comes in over them
        let up = a.house.talk(to).iter().position(|m| m.text == was[0].0).expect("it is there") - 2; a.house.talk_mut(to)[up].marks.push(crate::data::Mark { e: "🔥".into(), n: 1, me: false }); still(&mut a, to, &was, "a mark above"); a.time += 5.0; a.net_older(to); let q = calls(&a.asks()).into_iter().rfind(|c| c.2.contains("before=")).expect("asked").0; let more: Vec<Value> = (100..130).map(|k| vex(k, &format!("ก่อน {k}"))).collect(); a.answer(q, 200, &json!({ "comments": more }).to_string()); still(&mut a, to, &was, "an older page"); assert_eq!(a.house.talk(to)[0].text, "ก่อน 100");
        press(&mut a, Act::Latest(pane)); for _ in 0..40 { a.tick(1.0 / 60.0); a.frame(); } assert!(seen(&mut a, "มาใหม่")); assert!(news(&a).is_none()); say(&mut a, "COMMENT_CREATE", vex(401, "อีกอัน")); rest(&mut a); rest(&mut a); assert!(seen(&mut a, "อีกอัน") && news(&a).is_none(), "at the end one stays at the end");
    }
}
#[test] fn the_window_of_a_page_too() {
    let mut a = mac(); let i = who(&a, "kittie"); let to = To::One(i); *a.house.talk_mut(to) = (0..80).map(|k| Msg { id: format!("w-{k}"), text: format!("คำที่ {k}"), when: MS - 1_000_000 + k as i64, ..Msg::default() }).collect(); go(&mut a, "kittie"); let pane = Pane::Window(i); assert!(a.rolls.contains_key(&pane), "it has a window to talk in"); a.slide(pane, [0.0, 600.0]); for _ in 0..3 { rest(&mut a); a.boards(); } let was = a.rolls[&pane]; assert!(spot(&a, Act::Latest(pane)).is_none());
    hears(&mut a, to, "n-1", "ใหม่"); a.web.rev += 1; for _ in 0..3 { rest(&mut a); a.boards(); } let now = a.rolls[&pane]; assert!(now[0] > was[0] + 8.0, "{was:?} {now:?}"); assert!(spot(&a, Act::Latest(pane)).is_some()); press(&mut a, Act::Latest(pane)); for _ in 0..60 { a.tick(1.0 / 60.0); a.frame(); a.boards(); } assert!(a.rolls[&pane][0] < 24.0); a.web.rev += 1; rest(&mut a); a.boards(); rest(&mut a); assert!(spot(&a, Act::Latest(pane)).is_none());
}

// ---- what is at an address
#[test] fn an_address_brings_a_card_of_what_is_there() {
    let film = "https://www.youtube.com/watch?v=jfKfPfyJRdk"; let sent = |v: &[Ask], u: &str| calls(v).into_iter().filter(|c| c.2 == format!("/api/links?url={}", super::super::net::encode(u))).map(|c| c.0).collect::<Vec<_>>();
    let there = json!({ "preview": { "url": film, "provider": "youtube", "kind": "video", "site": "YouTube", "title": "lofi hip hop radio", "author": { "name": "Lofi Girl" }, "media": [{ "kind": "image", "src": "/ext/a/b", "width": 480, "height": 360 }], "player": { "src": "https://x", "aspect": 1.7777 } } });
    for (w, h) in BOTH {
        let (mut a, to, _) = under(w, h, json!([vex(80, film)])); let link = |a: &App, k: usize| a.hits.iter().rev().find(|h| h.act == Act::Link(to, k)).map(|h| [h.half[0] * 2.0, h.half[1] * 2.0]); let was = link(&a, 0).expect("the address can be pressed"); let mut asks = a.asks(); rest(&mut a); asks.extend(a.asks()); let q = sent(&asks, film); assert_eq!(q.len(), 1, "asked for once");
        a.answer(q[0], 200, &there.to_string()); rest(&mut a); let is = link(&a, 0).expect("the card can be pressed"); assert!(is[1] > was[1] + 100.0 && is[0] <= 380.0, "{was:?} {is:?}"); assert!(seen(&mut a, "lofi hip hop radio") && seen(&mut a, "YouTube, Lofi Girl")); let v = press(&mut a, Act::Link(to, 0)); assert!(v.iter().any(|x| matches!(x, Ask::Open { url } if url == film)));
        // said with something else those words stay over it; and what is known is not asked for again
        say(&mut a, "COMMENT_CREATE", vex(81, &format!("ฟังนี่ {film}"))); rest(&mut a); assert!(sent(&a.asks(), film).is_empty()); assert!(a.spoken().iter().any(|s| s.words.contains("ฟังนี่")));
        // nothing to be seen there, one that hides itself, and one of ours: an address like any other
        for (n, (u, back)) in [("https://nothing.example/x", json!({ "preview": null })), ("https://bank.example.com/a", json!({ "preview": { "kind": "page", "provider": "web", "site": "PayPal", "title": "Sign in", "media": [] } }))].into_iter().enumerate() {
            say(&mut a, "COMMENT_CREATE", vex(90 + n, u)); rest(&mut a); a.frame(); let mut asks = a.asks(); rest(&mut a); asks.extend(a.asks()); let q = sent(&asks, u); assert_eq!(q.len(), 1, "{u}"); a.answer(q[0], 200, &back.to_string()); rest(&mut a); a.slide(if w < 760.0 { Pane::Post } else { Pane::Over }, [0.0, -9e4]); rest(&mut a); rest(&mut a); assert_eq!(seen(&mut a, "Sign in"), n == 1); assert!(!seen(&mut a, "PayPal"), "whose it is says the address, not the page"); if n == 1 { assert!(seen(&mut a, "bank.example.com")); } }
        say(&mut a, "COMMENT_CREATE", vex(95, "https://warren.watsocial.net/@vex")); rest(&mut a); let mut asks = a.asks(); rest(&mut a); asks.extend(a.asks()); assert!(!calls(&asks).iter().any(|c| c.2.starts_with("/api/links")));
    }
}
#[test] fn an_answer_under_a_post_leads_to_what_it_answers() {
    for (w, h) in BOTH {
        let mut said: Vec<Value> = (200..260).map(|k| vex(k, &format!("ที่ {k}"))).collect(); said[59]["replyTo"] = json!({ "id": long(203), "authorId": long(2), "name": "Vex", "content": "ที่ 203" }); let (mut a, to, _) = under(w, h, json!(said)); let pane = if w < 760.0 { Pane::Post } else { Pane::Over }; a.slide(pane, [0.0, -9e4]); rest(&mut a); assert!(lies(&a, to, 3).is_none());
        let k = a.house.talk(to).len() - 1; press(&mut a, Act::Answered(to, k)); let l = lies(&a, to, 3).expect("in front of you"); assert!(l[0] > a.top && l[1] < a.h && a.stands_out(to, &long(203)) > 0.0, "{w}: {l:?}");
    }
}
