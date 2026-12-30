//! What one writes with, and what others wrote with.
use super::first_screen::long;
use super::made_things::{in_house, reopened, uploads, write};
use super::*;
use super::super::{account::About, hands::Do};

fn written_by(raw: &str) -> (App, To) { let mut a = inside(); let to = one(&a, "01a-vex"); let mut m = message("0190aaaa-0000-7000-8000-000000000001", "01a-vex", raw, 1_700_000_000_000); m["channelId"] = json!(a.chat_of(to).expect("a chat")); say(&mut a, "MESSAGE_CREATE", m); rest(&mut a); a.asks(); (a, to) }
#[test] fn what_somebody_wrote_some_way_is_kept_with_its_marks_and_said_without() {
    let (a, to) = written_by("[font=gothic][color=#ece6da]goth[/color][/font] **ไง** ||ลับ||"); let m = a.house.talk(to).last().expect("it came").clone(); assert_eq!(m.text, "goth ไง ▒▒▒▒"); assert!(m.raw.starts_with("[font=gothic]")); assert_eq!(a.last(to).0, "goth ไง ▒▒▒▒");
    let (a, to) = written_by("ธรรมดา 5*3"); assert_eq!(a.house.talk(to).last().map(|m| (m.text.as_str(), m.raw.as_str())), Some(("ธรรมดา 5*3", "")));
}
#[test] fn it_is_painted_in_every_window_and_only_plainly_for_who_wants_that() {
    for (w, h) in [(1470.0, 849.0), (900.0, 640.0), (402.0, 874.0), (320.0, 568.0)] { let (mut a, to) = written_by("[font=impact][big][color=#ff2a2a][shake]หิว[/shake][/color][/big][/font]"); a.resize(w, h, 2.0, [0.0; 2]); a.act(Act::Open(to)); rest(&mut a); let inks = |a: &mut App| a.frame().iter().flat_map(|s| s.items.iter()).filter(|i| i.quad.a[0] == 16.0 && i.quad.tint[0] > 0.95 && (0.1..0.3).contains(&i.quad.tint[1])).count(); assert!(inks(&mut a) > 0, "{w}"); a.house.quiet = 2; assert_eq!(inks(&mut a), 0, "{w}: plain"); }
}
#[test] fn what_is_hidden_opens_for_whoever_presses_it() { let (mut a, to) = written_by("ตอนจบ ||ตายหมด||"); a.act(Act::Open(to)); rest(&mut a); let k = a.house.talk(to).len() - 1; let act = Act::Bare(About::Said(to, k)); assert!(spot(&a, act).is_some()); press(&mut a, act); a.frame(); assert!(spot(&a, act).is_none()); }
#[test] fn you_choose_a_way_once_and_everything_you_say_is_in_it_until_you_take_it_off() {
    let mut a = inside(); a.resize(402.0, 874.0, 3.0, [47.0, 34.0]); let to = one(&a, "01a-vex"); a.act(Act::Open(to)); shell(&mut a); rest(&mut a); press(&mut a, Act::Type("talk")); press(&mut a, Act::Hand(Do::Open(Some(to)))); assert!(a.typing, "the words stay in hand"); press(&mut a, Act::Hand(Do::Look(Some(0)))); a.asks(); a.typed("ไปมั้ย", true); let c = calls(&a.asks()); let b = &c.iter().find(|c| c.1 == "POST" && c.2.ends_with("/messages")).expect("sent").3; assert_eq!(b["content"], "[font=drip][color=#c8001e]ไปมั้ย[/color][/font]"); assert_eq!(a.house.talk(to).last().expect("there").text, "ไปมั้ย");
    // one thing more, then nothing
    press(&mut a, Act::Hand(Do::More)); a.act(Act::Hand(Do::Move(0))); assert!(a.hand(Some(to)).ends_with("[wave]")); a.act(Act::Hand(Do::Colour(0))); assert!(a.hand(Some(to)).contains("#ffffff") && !a.hand(Some(to)).contains("#c8001e")); a.act(Act::Hand(Do::Look(None))); assert!(a.hand(Some(to)).is_empty()); assert_eq!(a.in_hand(to, "ok"), "ok"); a.act(Act::Back); assert!(!a.shelf.open);
    let k = format!("talk {}", a.house.rooms[1].id); a.house.hands.insert(k, "[script]".into()); let to = To::One(1); assert_eq!(a.in_hand(to, "ok"), "ok", "nothing that is no way of writing");
}
#[test] fn the_shelf_fits_wherever_one_writes() { for (w, h) in [(1470.0, 849.0), (700.0, 500.0), (402.0, 874.0), (320.0, 568.0)] { let mut a = open(sample(), w, h); let to = one(&a, "kittie"); a.act(Act::Open(to)); rest(&mut a); a.act(Act::Hand(Do::Open(Some(to)))); a.act(Act::Hand(Do::More)); rest(&mut a); a.frame(); for k in 0..4u8 { if let Some(r) = a.hits.iter().find(|h| h.act == Act::Pane(Pane::Hands(k))) { assert!(r.c[1] + 4.0 < a.top + a.h + a.foot, "{k} at {w}"); } } assert!(spot(&a, Act::Hand(Do::Look(None))).is_some(), "{w}"); } }
#[test] fn a_comment_and_a_post_may_be_written_some_way_too() { let mut a = inside(); a.act(Act::NewPost); shell(&mut a); a.act(Act::Type("caption")); a.typed("[wave]โพสต์[/wave] :skull:", false); a.act(Act::Publish); let p = a.house.posts.last().expect("there").clone(); assert_eq!((p.text.as_str(), p.raw.as_str()), ("โพสต์ 💀", "[wave]โพสต์[/wave] :skull:")); let c = calls(&a.asks()); assert_eq!(c.iter().find(|c| c.2 == "/api/posts").expect("sent").3["caption"], "[wave]โพสต์[/wave] :skull:"); }
/// What was sent to the server the last time.
#[track_caller] fn went(a: &mut App, path: &str) -> Value { let c = calls(&a.asks()); c.iter().rev().find(|c| c.1 == "POST" && c.2.contains(path)).unwrap_or_else(|| panic!("nothing went to {path}: {c:?}, {:?} {:?}", a.field().map(|f| f.id), a.notice)).3.clone() }
#[test] fn a_way_of_writing_stays_where_it_was_chosen_and_the_field_shows_it() {
    for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] {
        let mut a = in_house(w, h); let (vex, crow) = (one(&a, &long(2)), one(&a, &long(3))); let green = "[font=creepy][flicker][color=#b8ff3c]"; let wears = |a: &mut App| { a.frame(); let f = a.field().expect("a field"); (f.face, f.ink) }; let plain = |a: &mut App| wears(a).0.is_empty();
        a.act(Act::Open(vex)); shell(&mut a); rest(&mut a); press(&mut a, Act::Type("talk")); assert!(plain(&mut a)); press(&mut a, Act::Hand(Do::Open(Some(vex)))); press(&mut a, Act::Hand(Do::Look(Some(1)))); let (face, ink) = wears(&mut a); assert!(!face.is_empty() && ink[1] > 0.95 && ink[2] < 0.3, "{w}: {face} {ink:?}"); a.asks(); a.typed("เขียว", true); assert_eq!(went(&mut a, "/messages")["content"], format!("{green}เขียว[/color][/flicker][/font]"));
        // whoever else one talks with
        a.act(Act::Open(crow)); shell(&mut a); rest(&mut a); press(&mut a, Act::Type("talk")); assert!(plain(&mut a) && !a.shelf.open); a.asks(); a.typed("ธรรมดา", true); assert_eq!(went(&mut a, "/messages")["content"], "ธรรมดา");
        // under somebody's post, and there it can have one of its own
        let k = a.house.posts.iter().position(|p| p.id == long(50)).expect("vex's"); a.act(Act::Post(k)); let under = a.under_post(&long(50)); write(&mut a, "note", "ดี"); assert!(plain(&mut a), "{w}"); a.asks(); a.typed("ดี", true); assert_eq!(went(&mut a, "/comments")["content"], "ดี");
        press(&mut a, Act::Hand(Do::Open(Some(under)))); press(&mut a, Act::Hand(Do::Look(Some(0)))); press(&mut a, Act::Type("note")); assert!(!plain(&mut a)); a.typed("เลือด", true); assert_eq!(a.house.talk(under).last().expect("said").raw, "[font=drip][color=#c8001e]เลือด[/color][/font]");
        // what one makes begins without, and so does the next
        a.act(if w < 760.0 { Act::Back } else { Act::Shut }); for (new, id) in [(Act::NewPost, "caption"), (Act::NewStory, "story")] { a.act(new); write(&mut a, id, "ใหม่"); assert!(plain(&mut a), "{id}"); a.act(Act::Shut); }
        // and all of it is there tomorrow
        let mut b = reopened(&a); assert_eq!((b.hand(Some(vex)), b.hand(Some(crow))), (green, "")); let under = b.under_post(&long(50)); assert_eq!(b.hand(Some(under)), "[font=drip][color=#c8001e]");
    }
}
#[test] fn the_one_way_from_before_stays_where_it_was_last_used() {
    let mut a = in_house(402.0, 874.0); let (vex, crow) = (one(&a, &long(2)), one(&a, &long(3))); for (to, t) in [(vex, "[wave]หวัดดี[/wave]"), (crow, "ธรรมดา")] { a.act(Act::Open(to)); a.utter(to, t.into(), None, None); }
    a.house.hand = "[wave]".into(); let b = reopened(&a); assert_eq!((b.hand(Some(vex)), b.hand(Some(crow))), ("[wave]", "")); assert!(b.house.hand.is_empty());
}
#[test] fn in_two_talks_at_once_the_shelf_is_open_for_one_of_them() {
    let mut a = in_house(1470.0, 849.0); let (vex, crow) = (one(&a, &long(2)), one(&a, &long(3))); a.act(Act::Pop(vex)); shell(&mut a); rest(&mut a); press(&mut a, Act::Hand(Do::Open(Some(vex)))); a.act(Act::Hand(Do::Look(Some(2)))); assert_eq!((a.hand(Some(vex)).is_empty(), a.hand(Some(crow))), (false, "")); a.act(Act::Hand(Do::Open(Some(crow)))); assert!(a.shelf.open && a.shelf.of == Some(crow));
}
#[test] fn a_story_is_written_some_way_from_the_shelf_a_post_has() {
    for (w, h, keys) in [(402.0, 874.0, 0.0), (402.0, 874.0, 336.0), (1440.0, 860.0, 0.0), (844.0, 390.0, 0.0), (320.0, 568.0, 0.0)] { for photo in [false, true] {
        let mut a = in_house(w, h); a.act(Act::NewStory); if photo { a.photos_coming(1); a.add_photo("my-1"); } write(&mut a, "story", "ไปทะเล"); a.keyboard(keys); rest(&mut a); let at = format!("{w}x{h}, {keys}, {photo}");
        press(&mut a, Act::Hand(Do::Open(None))); assert!(spot(&a, Act::Hand(Do::Look(None))).is_some(), "{at}: it comes"); for more in [false, true] { if more && h > 800.0 { press(&mut a, Act::Hand(Do::More)); assert!(spot(&a, Act::Hand(Do::Face(0))).is_some(), "{at}"); }
            // what one writes is still in sight, over it
            a.frame(); let f = a.field().expect("the field"); let top = a.hits.iter().filter(|h| h.act == Act::Pane(Pane::Hands(0))).map(|h| h.c[1] - h.half[1]).fold(f32::MAX, f32::min); assert!(f.y > 50.0 && f.y + 20.0 < top, "{at}: {} under {top}", f.y); }
        a.act(Act::Hand(Do::Look(None))); press(&mut a, Act::Hand(Do::Look(Some(0)))); a.frame(); assert_eq!(a.field().expect("the field").face, crate::words::typed_in("[font=drip]", "").face.expect("a face"), "{at}"); a.asks(); let up = uploads(&press(&mut a, Act::Publish)); let s = a.house.stories.last().expect("there").clone(); assert_eq!((s.text.as_str(), s.raw.as_str()), ("ไปทะเล", "[font=drip][color=#c8001e]ไปทะเล[/color][/font]"));
        a.answer(up[0].0, 200, r#"{"upload":{"id":"up-1"}}"#); assert_eq!(went(&mut a, "/api/stories")["overlay"]["layers"][0]["text"], s.raw); let back = a.tale_is(&json!({ "id": long(90), "kind": "image", "media": { "url": "/media/s.jpg", "width": 9, "height": 16 }, "overlay": { "layers": [{ "id": "words", "type": "text", "x": 0.5, "y": 0.5, "text": s.raw }] }, "createdAt": MS }), 1); assert_eq!((back.text, back.raw), (s.text, s.raw), "and so whoever sees it has it");
    } }
    // it did not get there: it is as it was, its way of writing too
    let mut a = in_house(402.0, 874.0); a.act(Act::NewStory); write(&mut a, "story", "ไปทะเล"); a.act(Act::Hand(Do::Open(None))); a.act(Act::Hand(Do::Look(Some(0)))); a.asks(); let up = uploads(&press(&mut a, Act::Publish)); a.answer(up[0].0, 400, "{}"); rest(&mut a); assert!(a.over.is_some(), "its window opens again"); assert_eq!((a.text("story").as_str(), a.hand(None)), ("ไปทะเล", "[font=drip][color=#c8001e]"));
}
#[test] fn what_moves_stops_where_it_stands() {
    let mut a = in_house(402.0, 874.0); a.stir(); let mut last = None; for _ in 0..(40 * 60) { a.tick(1.0 / 60.0); match a.beat() { Some(t) => last = Some(t), None => break } } let t = last.expect("it moved"); let turn = crate::words::ROUND; assert!((15.0..25.1).contains(&t) && turn - t % turn < 0.1, "{t}"); assert!(a.beat().is_none()); a.stir(); assert_eq!(a.beat(), Some(0.0), "a press, and it goes again from there");
}
#[test] fn whatever_it_is_written_in_can_be_read_in_the_field() {
    for dark in [false, true] { for (n, look) in crate::words::LOOKS.iter().enumerate() {
        let mut a = in_house(402.0, 874.0); a.manner("th", dark); let to = one(&a, &long(2)); a.act(Act::Open(to)); shell(&mut a); rest(&mut a); a.act(Act::Hand(Do::Open(Some(to)))); a.act(Act::Hand(Do::Look(Some(n)))); a.act(Act::Hand(Do::Open(Some(to)))); a.asks(); press(&mut a, Act::Type("talk")); a.typed("ไปไหนมา", false);
        let f = { a.frame(); a.field().expect("the field") }; let mut under = None; a.pen(|a, pen| { let to = a.chat.expect("open"); let (w, h) = (a.w, a.full); a.talk(pen, to, "talk", [0.0, 0.0, w, h]); let f = a.field.clone().expect("the field"); under = pen.lies([f.x + f.w * 0.8, f.y + f.h / 2.0]); }); let under = under.expect("something of one colour"); assert!(chats::contrast(f.ink, under) > 2.3, "{}: {:?} on {under:?}, {dark}", look.0, f.ink); assert!((12.0..20.0).contains(&f.size), "{}: {}", look.0, f.size);
    } }
}
