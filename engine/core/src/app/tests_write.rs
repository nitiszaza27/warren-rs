//! Writing a post, from the first press until it hangs there and after: nothing jumps, nothing is lost, and what is seen before is what comes out.
use super::first_screen::long;
use super::made_things::{in_house, made, reopened, told, uploads, write};
use super::*;
use super::super::{account::{About, Desk, Do as Desks}, over::Over, write::{coming, Do}};

/// At home in one of the five years.
fn of_year(year: &str, w: f32, h: f32) -> App { let mut a = in_house(w, h); a.house.rooms[0].era = Some(serde_json::from_value(json!({ "id": year })).expect("a year")); rest(&mut a); a }
fn photos(a: &mut App, all: &[&str]) { a.photos_coming(all.len() as u32); for k in all { a.add_photo(k); } rest(a); }
fn last(a: &App) -> &Post { a.house.posts.last().expect("a post") }
/// The answers of the server to a post that goes out: its pictures, then the post under this name.
fn goes_out(a: &mut App, id: &str) -> Value { let mut asks = a.asks(); let mut up = uploads(&asks); while let Some((n, _, key)) = up.pop() { a.answer(n, 200, &json!({ "upload": { "id": format!("up-{key}") } }).to_string()); let more = a.asks(); up.extend(uploads(&more)); asks.extend(more); } let c = calls(&asks); let c = c.iter().find(|c| c.2.starts_with("/api/posts") && (c.1 == "POST" || c.1 == "PATCH")).unwrap_or_else(|| panic!("it does not go out: {asks:?}")); a.answer(c.0, 200, &json!({ "post": { "id": id } }).to_string()); rest(a); c.3.clone() }

#[test] fn photos_have_their_places_before_they_are_ready() {
    for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] {
        let mut a = in_house(w, h); a.act(Act::NewPost); a.photos_coming(3); rest(&mut a); assert_eq!(made(&a).0.iter().filter(|p| coming(p)).count(), 3); a.add_photo("my-1"); a.no_photo(); a.add_photo("my-3"); assert_eq!(made(&a).0, ["my-1", "my-3"], "in the order they were chosen");
        // closed meanwhile, or reading somewhere else: they still go where they were meant for
        a.photos_coming(2); a.act(Act::Shut); rest(&mut a); a.show(Place::Chats); a.add_photo("my-4"); a.add_photo("my-5"); rest(&mut a); assert!(a.over.is_none()); a.act(Act::NewPost); assert_eq!(made(&a).0, ["my-1", "my-3", "my-4", "my-5"]);
        // nothing that was only on its way is in the file
        a.photos_coming(1); let b = reopened(&a); let mut b = b; b.act(Act::NewPost); assert!(!made(&b).0.iter().any(|p| coming(p)), "{:?}", made(&b).0);
    }
}
#[test] fn there_is_room_for_ten() {
    let mut a = in_house(402.0, 874.0); a.act(Act::NewPost); let all: Vec<String> = (0..12).map(|n| format!("my-{n}")).collect(); a.photos_coming(12); assert_eq!(made(&a).0.len(), 10); assert!(told(&mut a, "ใส่ได้ 10 รูป")); for k in &all { a.add_photo(k); } assert_eq!(made(&a).0, all[..10]); a.asks(); a.act(Act::Attach); assert!(!a.asks().iter().any(|x| matches!(x, Ask::Pick { .. })));
    a.act(Act::Drop(0)); a.act(Act::Attach); assert!(a.asks().contains(&Ask::Pick { most: 1, from: "any", files: false }), "as many as there is room for");
}
#[test] fn pictures_dropped_on_the_feed_begin_a_post() {
    let mut a = in_house(1470.0, 849.0); a.drags(true); assert!(told(&mut a, "วางเพื่อใส่ในโพสต์") || a.quill.over); a.dropped(700.0, 400.0); a.photos_coming(2); assert!(!a.quill.over); a.add_photo("my-1"); a.add_photo("my-2"); rest(&mut a); assert_eq!(made(&a).0, ["my-1", "my-2"]);
    // over a conversation they are for whoever one talks with
    let mut a = mac(); let to = one(&a, "raven"); a.act(Act::Open(to)); shell(&mut a); rest(&mut a); a.photos_coming(1); a.add_photo("my-1"); assert_eq!(a.laid.get(&to).map(Vec::len), Some(1)); assert!(a.over.is_none());
}
#[test] fn the_picture_beside_the_words_goes_straight_to_the_pictures() {
    let mut a = phone(); let asks = press(&mut a, Act::Write(Do::Pick)); assert!(asks.iter().any(|x| matches!(x, Ask::Pick { most: 10, .. }))); assert!(!asks.contains(&Ask::Focus), "no keyboard under the pictures"); assert!(matches!(a.over, Some(Over::Make(_)))); a.photos_coming(0); rest(&mut a); assert!(made(&a).0.is_empty());
    let mut a = in_house(402.0, 874.0); let asks = press(&mut a, Act::NewPost); assert!(asks.contains(&Ask::Focus) && !asks.iter().any(|x| matches!(x, Ask::Pick { .. })), "the words: one can write at once"); assert!(a.field().is_some_and(|f| f.page && f.id == "caption"));
    // the camera, where there is one
    assert!(spot(&a, Act::Write(Do::Shoot)).is_none()); a.camera(true); assert!(press(&mut a, Act::Write(Do::Shoot)).contains(&Ask::Pick { most: 10, from: "camera", files: false })); a.photos_coming(1); a.add_photo("my-1"); assert_eq!(made(&a).0, ["my-1"]); assert!(press(&mut a, Act::Attach).contains(&Ask::Pick { most: 9, from: "shelf", files: false }));
}
#[test] fn what_was_taken_out_can_be_had_back() {
    for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] {
        let mut a = in_house(w, h); a.act(Act::NewPost); photos(&mut a, &["my-1", "my-2", "my-3"]); a.act(Act::Drop(1)); rest(&mut a); assert_eq!(made(&a).0, ["my-1", "my-3"]); press(&mut a, Act::Desk(Desks::Undo)); assert_eq!(made(&a).0, ["my-1", "my-2", "my-3"]);
        // put aside, it lies under the next one until it is taken up, or thrown away, and even that can be undone
        write(&mut a, "caption", "ทะเล"); press(&mut a, Act::Afresh); assert_eq!(made(&a), (vec![], String::new())); a.no_keys(); assert_eq!(a.asides().len(), 1); press(&mut a, Act::Write(Do::Toss(0))); assert!(a.asides().is_empty()); press(&mut a, Act::Desk(Desks::Undo)); let mut a = reopened(&a); a.act(Act::NewPost); rest(&mut a); press(&mut a, Act::Write(Do::Side(0))); assert_eq!(made(&a), (vec!["my-1".into(), "my-2".into(), "my-3".into()], "ทะเล".into())); assert!(a.asides().is_empty());
        // what was in the window when another was taken up is put aside in its place
        press(&mut a, Act::Afresh); write(&mut a, "caption", "ภูเขา"); let k = a.asides().len(); a.act(Act::Write(Do::Side(0))); assert_eq!(made(&a).1, "ทะเล"); assert_eq!(a.asides().len(), k); assert_eq!(a.asides()[0].1.text, "ภูเขา");
    }
}
#[test] fn a_photo_is_carried_to_another_place() {
    for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] {
        let mut a = in_house(w, h); a.act(Act::NewPost); photos(&mut a, &["my-1", "my-2", "my-3"]); a.act(Act::Shut); a.act(Act::NewPost); a.no_keys(); a.is_typing(false); a.keyboard(0.0); rest(&mut a); let r = |a: &App, k: usize| { let r = a.quill.cells[k]; [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0] }; let (from, to) = (r(&a, 0), r(&a, 2)); drag(&mut a, from, to); assert_eq!(made(&a).0, ["my-2", "my-3", "my-1"], "{w}"); assert!(matches!(a.over, Some(Over::Make(_))));
        // put down where it was, or beside everything: nothing has changed
        let from = r(&a, 1); drag(&mut a, from, [w / 2.0, h * 0.2]); assert_eq!(made(&a).0, ["my-2", "my-3", "my-1"]);
    }
}
#[test] fn it_hangs_as_it_was_seen_to_hang() {
    for (year, _) in eras() { for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] { for n in 1..=3usize {
        let mut a = of_year(year, w, h); a.act(Act::NewPost); let all: Vec<String> = (0..n).map(|k| format!("my-{k}#0.8")).collect(); photos(&mut a, &all.iter().map(String::as_str).collect::<Vec<_>>()); let way = if n == 1 { 1 } else { 2 }; a.no_keys(); a.is_typing(false); press(&mut a, Act::Write(Do::Hang(way))); assert!(a.write_on(Do::Hang(way))); let Some(Over::Make(m)) = a.over.clone() else { panic!() }; let first = m.hang.clone();
        if way == 2 { press(&mut a, Act::Write(Do::Hang(way))); let Some(Over::Make(m)) = a.over.clone() else { panic!() }; assert_ne!(m.hang, first, "thrown once more they lie another way"); assert!(m.hang.starts_with("pile-")); }
        write(&mut a, "caption", "เมื่อวาน"); let Some(Over::Make(m)) = a.over.clone() else { panic!() }; let seen = m.hang.clone(); a.asks(); a.act(Act::Publish); assert_eq!(last(&a).hang, seen, "{year}"); let sent = goes_out(&mut a, &long(60)); assert_eq!(sent["hang"].as_str(), Some(seen.as_str()), "and so for everybody");
    } } }
}
#[test] fn one_that_was_not_asked_about_hangs_as_it_was_seen_too() {
    for (year, _) in eras() { let mut a = of_year(year, 402.0, 874.0); a.act(Act::NewPost); photos(&mut a, &["my-1#0.75", "my-2#1.5"]); a.act(Act::Publish); let hang = last(&a).hang.clone(); assert!(hang.contains('-'), "{year}: {hang}"); assert_eq!(goes_out(&mut a, &long(60))["hang"].as_str(), Some(hang.as_str())); }
}
#[test] fn sent_before_its_photos_are_ready_it_waits_for_them() {
    let mut a = in_house(402.0, 874.0); let n = a.house.posts.len(); a.act(Act::NewPost); write(&mut a, "caption", "รอแป๊บ"); a.photos_coming(2); a.act(Act::Publish); assert_eq!(a.house.posts.len(), n); assert!(matches!(&a.over, Some(Over::Make(m)) if m.waits)); a.add_photo("my-1"); assert_eq!(a.house.posts.len(), n); a.add_photo("my-2"); assert_eq!(a.house.posts.len(), n + 1); assert_eq!((last(&a).text.as_str(), last(&a).photos.len()), ("รอแป๊บ", 2)); assert!(a.over.is_none());
}
#[test] fn nothing_moves_while_one_writes() {
    for (year, _) in eras() { for with in [0usize, 1, 2] { let mut a = of_year(year, 402.0, 874.0); a.act(Act::NewPost); let all: Vec<String> = (0..with).map(|k| format!("my-{k}#1.4")).collect(); photos(&mut a, &all.iter().map(String::as_str).collect::<Vec<_>>()); shell(&mut a); a.keyboard(336.0); rest(&mut a); if a.field().is_none() { press(&mut a, Act::Type("caption")); rest(&mut a); }
        let line = |a: &App| { let f = a.field().expect("written in"); assert!(f.page && f.band[1] <= a.h + a.top + a.foot - 336.0, "over the keyboard"); (f.x, f.y, f.size, f.face.clone()) }; a.typed("ฝ", false); rest(&mut a); let at = line(&a); let mut size = at.2; let mut t = String::from("ฝ");
        for _ in 0..12 { t.push_str("นตก "); a.typed(&t, false); a.frame(); let now = line(&a); assert_eq!((now.0, now.3.clone()), (at.0, at.3.clone()), "{year} {with}"); assert!(if with > 0 { now.2 == at.2 } else { now.2 <= size }, "{year} {with}: the letters stay as large as they are, and words alone only ever get smaller"); size = now.2; let f = a.field().expect("there"); assert!(f.y + f.h <= f.band[1] + 0.5 || f.h > f.band[1] - f.band[0], "{year} {with}: the last line can be seen: {f:?}"); }
        // on one line, and it was in sight: then it does not move at all
        let mut a = of_year(year, 402.0, 874.0); a.act(Act::NewPost); shell(&mut a); a.keyboard(336.0); rest(&mut a); a.typed("ก", false); rest(&mut a); let y = a.field().expect("there").y; for t in ["กก", "กกก", "กกกก"] { a.typed(t, false); a.frame(); assert_eq!(a.field().expect("there").y, y); }
    } }
}
#[test] fn the_line_one_writes_on_is_the_one_that_is_seen() {
    let mut a = in_house(402.0, 874.0); a.act(Act::NewPost); shell(&mut a); a.keyboard(336.0); rest(&mut a); let t = (1..=30).map(|n| format!("บรรทัดที่ {n}")).collect::<Vec<_>>().join("\n"); a.typed(&t, false); rest(&mut a); a.caret_on(t.encode_utf16().count()); rest(&mut a); let f = a.field().expect("there"); let c = a.quill.caret.expect("a caret"); assert!(f.y + c[1] <= f.band[1] && f.y + c[0] >= f.band[0], "{c:?} {f:?}"); /* rows are drawn on whole pixels: thirty of them add up to a little more or less than what was measured */ assert!((f.h - c[1]).abs() < (c[1] - c[0]) / 2.0, "on the last line of it: {c:?} {}", f.h);
    a.caret_on(0); rest(&mut a); let f = a.field().expect("there"); let c = a.quill.caret.expect("a caret"); assert_eq!(c[0], 0.0); assert!(f.y >= f.band[0], "the first one: {f:?}");
}
#[test] fn a_page_is_written_with_return_and_sent_with_control() {
    let mut a = in_house(1470.0, 849.0); a.words_own(0.5, [0.2, 0.4, 0.9]); let n = a.house.posts.len(); a.act(Act::NewPost); for x in a.asks() { if x == Ask::Focus { a.words_hold(true); } } rest(&mut a); a.words_in("หนึ่ง"); a.words_key("return", false, false); a.words_in("สอง"); assert_eq!(a.text("caption"), "หนึ่ง\nสอง"); assert_eq!(a.house.posts.len(), n); rest(&mut a); assert!(a.quill.caret.is_some_and(|c| c[0] > 0.0)); a.words_key("return", false, true); assert_eq!(a.house.posts.len(), n + 1); assert_eq!(last(&a).text, "หนึ่ง\nสอง");
}
#[test] fn away_goes_first_what_lies_on_top() {
    let mut a = in_house(402.0, 874.0); a.act(Act::NewPost); write(&mut a, "caption", "ลอง"); press(&mut a, Act::Write(Do::Who)); assert!(matches!(&a.over, Some(Over::Make(m)) if m.ask)); a.key("escape"); assert!(matches!(&a.over, Some(Over::Make(m)) if !m.ask)); a.key("escape"); rest(&mut a); assert!(a.over.is_none()); a.act(Act::NewPost); assert_eq!(made(&a).1, "ลอง");
}
#[test] fn what_is_there_can_be_changed() {
    for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] {
        let mut a = in_house(w, h); a.act(Act::NewPost); photos(&mut a, &["my-1"]); write(&mut a, "caption", "ร่มม"); a.act(Act::Publish); goes_out(&mut a, &long(60)); let at = |a: &App| a.house.posts.iter().position(|p| p.id == long(60)).expect("it is there"); let k = at(&a);
        // from its three dots
        a.act(Act::Desk(Desks::Open(Desk::More(About::Post(k))))); rest(&mut a); press(&mut a, Act::Write(Do::Edit(k))); assert_eq!(made(&a), (last(&a).photos.clone(), "ร่มม".into())); assert!(told(&mut a, "แก้โพสต์")); write(&mut a, "caption", "ร่ม"); a.asks(); press(&mut a, Act::Publish); assert_eq!(a.house.posts[at(&a)].text, "ร่ม", "at once");
        a.act(Act::Shut); assert!(a.house.posts[at(&a)].edited > 0);
        // half a change is a draft of that post, and nobody else's
        a.act(Act::Write(Do::Edit(at(&a)))); write(&mut a, "caption", "ร่มสีแดง"); a.act(Act::Shut); a.act(Act::NewPost); assert_eq!(made(&a).1, ""); a.act(Act::Shut); a.act(Act::Write(Do::Edit(at(&a)))); assert_eq!(made(&a).1, "ร่มสีแดง"); rest(&mut a); press(&mut a, Act::Afresh); assert_eq!(made(&a).1, "ร่ม"); press(&mut a, Act::Desk(Desks::Undo)); assert_eq!(made(&a).1, "ร่มสีแดง");
    }
}
#[test] fn a_change_that_is_not_taken_is_not_lost() {
    let mut a = in_house(1470.0, 849.0); a.act(Act::NewPost); write(&mut a, "caption", "เก่า"); a.act(Act::Publish); goes_out(&mut a, &long(60)); let at = |a: &App| a.house.posts.iter().position(|p| p.id == long(60)).expect("it is there"); let change = |a: &mut App, t: &str| { a.act(Act::Write(Do::Edit(at(a)))); write(a, "caption", t); a.asks(); a.act(Act::Publish); let c = calls(&a.asks()); let c = c.iter().find(|c| c.1 == "PATCH").expect("told"); assert_eq!(c.2, format!("/api/posts/{}", long(60))); assert_eq!(c.3["caption"].as_str(), Some(t)); c.0 };
    let q = change(&mut a, "ดู example"); a.answer(q, 403, r#"{"error":{"code":"cannot_link","message":"no"}}"#); rest(&mut a); assert_eq!(a.house.posts[at(&a)].text, "เก่า"); assert_eq!(made(&a).1, "ดู example"); assert!(told(&mut a, "ลิงก์นี้ไปเว็บที่เราไม่ให้ลิงก์ไป")); a.act(Act::Shut); a.act(Act::Write(Do::Edit(at(&a)))); rest(&mut a); press(&mut a, Act::Afresh); a.act(Act::Shut); rest(&mut a);
    // the list comes by while the change is on its way: what one sees does not go back and forth
    let q = change(&mut a, "ใหม่"); assert_eq!(a.house.posts[at(&a)].text, "ใหม่"); a.answer(q, 200, &json!({ "post": { "id": long(60), "caption": "ใหม่", "editedAt": MS } }).to_string()); assert_eq!(a.house.posts[at(&a)].text, "ใหม่");
}
#[test] fn it_goes_by_itself_when_the_line_is_back() {
    let mut a = in_house(1470.0, 849.0); a.act(Act::NewPost); write(&mut a, "caption", "ในลิฟต์"); a.asks(); a.act(Act::Publish); let c = calls(&a.asks()); let q = c.iter().find(|c| c.2 == "/api/posts").expect("sent").0; a.answer(q, 0, ""); let k = a.house.posts.len() - 1; assert!(a.unsent(About::Post(k)).is_some()); a.asks(); say(&mut a, "READY", json!({ "me": person(&long(1), "Me"), "profile": {}, "ops": [], "relationships": [], "presences": [], "channels": [] })); rest(&mut a); let c = calls(&a.asks()); assert!(c.iter().any(|c| c.2 == "/api/posts" && c.3["caption"] == json!("ในลิฟต์")), "{c:?}");
}
#[test] fn it_is_never_white_while_the_servers_picture_comes() {
    let mut a = in_house(402.0, 874.0); a.act(Act::NewPost); photos(&mut a, &["my-1#1.5"]); a.act(Act::Publish); let mine = a.pic("my-1#1.5"); let u = uploads(&a.asks()); a.climbs(u[0].0, 0.4); assert!(told(&mut a, "กำลังส่ง")); assert_eq!(a.not_out(a.house.posts.len() - 1), Some("กำลังส่ง"), "at its head"); a.answer(u[0].0, 200, r#"{"upload":{"id":"up-1"}}"#); let c = calls(&a.asks()); let q = c.iter().find(|c| c.2 == "/api/posts").expect("sent").0;
    a.answer(q, 200, &json!({ "post": { "id": long(60), "authorId": long(1), "caption": "", "createdAt": MS, "photos": [{ "url": "/media/x.jpg", "width": 1500, "height": 1000 }] } }).to_string()); rest(&mut a); let key = last(&a).photos[0].clone(); assert!(!key.is_empty()); assert_eq!(a.pic(&key), mine, "{key}");
}
#[test] fn a_press_beside_the_words_puts_the_keyboard_away_and_a_finger_that_goes_over_them_does_not() {
    let mut a = in_house(402.0, 874.0); a.act(Act::NewPost); photos(&mut a, &["my-1#0.6"]); press(&mut a, Act::Type("caption")); a.keyboard(336.0); rest(&mut a); a.asks(); let f = a.field().expect("written in"); let p = [200.0, f.band[0] + 60.0]; assert!(p[1] < f.y, "on the picture"); a.down(p[0], p[1]); a.moved(p[0], p[1] + 60.0); a.up(); assert!(!a.asks().contains(&Ask::Blur)); rest(&mut a); a.down(p[0], p[1]); a.up(); assert!(a.asks().contains(&Ask::Blur)); assert!(matches!(a.over, Some(Over::Make(_))));
}
#[test] fn what_was_hung_by_somebody_is_not_mixed_with_what_they_put_up_before() {
    let mut a = in_house(1470.0, 849.0); let me = a.house.rooms[0].id.clone(); a.house.posts.push(Post { id: long(58), by: me, photos: vec!["/media/a.jpg".into(), "/media/b.jpg".into()], when: MS - 3_600_000, ..Post::default() }); let n = a.feed_stops().iter().filter(|s| s.0 == 0).count(); a.act(Act::NewPost); photos(&mut a, &["my-1#1.0", "my-2#1.0"]); a.act(Act::Publish); goes_out(&mut a, &long(60)); let mine: Vec<_> = a.feed_stops().into_iter().filter(|s| s.0 == 0).collect(); assert_eq!(mine.len(), n + 1, "{mine:?}"); assert!(mine.iter().all(|s| s.1 == 1));
}
#[test] fn what_was_begun_for_a_crew_is_not_lost_with_it() {
    let mut a = in_house(402.0, 874.0); a.house.half.insert("board nowhere".into(), crate::data::Half { text: "ถึงแก๊งเก่า".into(), when: MS, ..Default::default() }); a.act(Act::NewPost); a.no_keys(); rest(&mut a); assert_eq!(a.asides().len(), 1); press(&mut a, Act::Write(Do::Side(0))); assert_eq!(made(&a).1, "ถึงแก๊งเก่า"); let Some(Over::Make(m)) = &a.over else { panic!() }; assert!(m.seen.all, "and it is for everybody until something else is said"); assert!(a.asides().is_empty());
}
#[test] fn pictures_that_come_while_one_writes_leave_the_words_in_sight() {
    for (w, h, keys) in [(402.0, 874.0, 336.0), (320.0, 568.0, 253.0)] { let mut a = in_house(w, h); a.act(Act::NewPost); shell(&mut a); a.keyboard(keys); rest(&mut a); a.typed("ฝนตก", false); rest(&mut a); a.photos_coming(2); rest(&mut a); a.add_photo("my-1#0.8"); a.add_photo("my-2#0.8"); rest(&mut a); shell(&mut a); rest(&mut a); let f = a.field().expect("still written in"); assert!(f.y >= f.band[0] && f.y + f.h <= f.band[1] + 0.5, "{w}: {f:?}"); }
}
#[test] fn the_keyboard_goes_with_the_app_about_the_page_and_not_with_the_frame() {
    // a frame of dark cloth and one of light, in the app by day and by night
    for (year, own) in [("2007", true), ("2001", false)] { for dark in [false, true] {
        let mut a = of_year(year, 402.0, 874.0); a.manner("th", dark); a.act(Act::NewPost); shell(&mut a); a.keyboard(336.0); rest(&mut a); let f = a.field().expect("written in"); assert_eq!(f.night, dark, "{year}"); assert_eq!(f.ink[0] > 0.5, own, "and the letters are those of {year}");
    } }
}
#[test] fn emoji_and_nothing_else_are_as_large_as_a_picture() {
    let sizes = |a: &mut App| -> Vec<[f32; 4]> { a.frame().iter().flat_map(|s| s.items.iter()).filter(|i| matches!(i.pic, Pic::Photo(n) if n >= crate::pen::EMOJI) && i.quad.b[1] > 15.0).map(|i| { let q = &i.quad; [q.a[1] - q.b[0], q.a[2] - q.b[1], q.b[0] * 2.0, q.b[1] * 2.0] }).collect() };
    for (w, h) in [(1470.0, 849.0), (402.0, 874.0), (320.0, 568.0)] { for (t, hand) in [("😭", ""), ("😭😭😭", ""), ("😭😭😭", "[wave]"), ("🍉🍉🍉🍉🍉", "")] {
        let mut a = in_house(w, h); a.act(Act::NewPost); write(&mut a, "caption", t); if let Some(Over::Make(m)) = &mut a.over { m.hand = hand.into(); } let f = { a.frame(); a.field().expect("the field") }; a.is_typing(false); a.act(Act::Publish); rest(&mut a); let n = t.chars().count(); let v = sizes(&mut a); assert_eq!(v.len(), n, "{w}, {t}, {hand}: {v:?}"); let least = if n < 4 { if w < 400.0 { 60.0 } else { 74.0 } } else if w < 400.0 { 40.0 } else { 50.0 }; assert!(v.iter().all(|r| r[3] >= least), "{w}, {t}: {v:?}"); assert!(f.size > 36.0, "and while one writes it: {}", f.size);
        // in the middle of their frame, and all of it in there
        let (l, r) = v.iter().fold((f32::MAX, 0.0f32), |o, r| (o.0.min(r[0]), o.1.max(r[0] + r[2]))); assert!(l > 0.0 && r < w); if w < 760.0 { assert!(((l + r) / 2.0 - w / 2.0).abs() < 8.0, "{w}, {t}: {l} to {r}"); }
    } }
    // one word with it, and it is words
    let mut a = in_house(402.0, 874.0); a.act(Act::NewPost); write(&mut a, "caption", "😭 ไม่ไหว"); a.frame(); assert!(a.field().expect("the field").size < 30.0);
}
