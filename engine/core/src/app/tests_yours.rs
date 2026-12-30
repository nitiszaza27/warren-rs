//! Settings about whoever uses it: how it looks to them, what they are told of, where they are signed in (manner.rs, yours.rs).
use super::*;
use super::super::{account::{Desk, Do}, manner::Set as Eyes, settings::Set};
use crate::say::Lang;

fn set_at(a: &mut App, s: Set) { a.act(Act::Set(s)); shell(a); rest(a); }
/// Signed in at this size, and the server has said how things are set.
fn told(w: f32, h: f32, s: Value) -> App { let mut a = inside(); a.resize(w, h, 1.0, [0.0; 2]); a.settings_are(&s); a.asks(); rest(&mut a); a }
fn usual() -> Value { json!({ "status": "online", "hush": [], "dmPolicy": "friends", "friendRequests": "everyone" }) }
fn patch(a: &mut App) -> Value { calls(&a.asks()).into_iter().find(|c| c.1 == "PATCH" && c.2 == "/api/me/settings").expect("told to the server").3 }

#[test] fn the_language_is_the_machines_until_somebody_chooses() {
    let mut a = mac(); a.manner("th-TH", false); assert_eq!(a.lang, Lang::Thai); a.manner("ja", false); assert_eq!(a.lang, Lang::English); a.asks(); press(&mut a, Act::Tab(Place::Feed)); a.act(Act::Suit(Eyes::Lang(1))); assert_eq!(a.lang, Lang::Thai); assert!(a.asks().contains(&Ask::Lang { lang: "th".into() }), "the shell says a few words itself");
    a.manner("en", false); assert_eq!(a.lang, Lang::Thai, "whatever the machine says"); let b = App::new(serde_json::from_str(&a.saved()).expect("reads")); assert_eq!(b.house.manner.lang, 1, "and it is kept"); a.act(Act::Suit(Eyes::Lang(0))); assert_eq!(a.lang, Lang::English); assert!(a.asks().contains(&Ask::Lang { lang: String::new() }));
}
#[test] fn light_dark_and_what_moves() {
    let mut a = mac(); a.manner("th", true); assert!(a.dark); a.act(Act::Suit(Eyes::Dark(1))); assert!(!a.dark); a.manner("th", false); a.act(Act::Suit(Eyes::Dark(2))); assert!(a.dark); a.act(Act::Suit(Eyes::Dark(0))); assert!(!a.dark);
    a.still(false); a.act(Act::Suit(Eyes::Still(true))); assert!(a.still); a.still(false); assert!(a.still, "the machine does not undo what somebody chose"); a.act(Act::Suit(Eyes::Still(false))); a.still(true); assert!(a.still, "nor the other way round");
}
/// Everything is larger, nothing goes over the edge, and what is pressed is what is seen there.
#[test] fn larger_is_all_of_it_and_a_press_still_lands() { for (w, h) in [(1470.0, 849.0), (402.0, 874.0), (320.0, 568.0)] { for large in 0..3u8 {
    let mut a = told(w, h, usual()); a.act(Act::Suit(Eyes::Large(large))); rest(&mut a); let k = a.enlarged(); assert!(large == 0 && k == 1.0 || k > 1.0 || w < 330.0, "{w} {large}: {k}"); let (l, px) = a.laid_out([w, h], 2.0); assert!((l[0] * px - w * 2.0).abs() < 0.1 && (l[1] * px - h * 2.0).abs() < 0.1 && l[0] >= 315.0, "as many dots as there are"); assert!((a.w - l[0]).abs() < 0.1);
    set_at(&mut a, Set::Screen); let p = spot(&a, Act::Suit(Eyes::Dark(2))).unwrap_or_else(|| panic!("{w} {large}: dark can be pressed")); a.down(p[0] * k, p[1] * k); a.up(); rest(&mut a); assert!(a.dark, "{w} {large}");
    for x in a.spoken() { assert!(x.at[0] + x.at[2] <= w + 1.0, "{w} {large}: {} goes over the edge", x.words); }
} } }
#[test] fn it_is_about_the_eyes_and_not_about_the_account() { let mut a = told(1470.0, 849.0, usual()); a.act(Act::Suit(Eyes::Large(1))); a.act(Act::Suit(Eyes::Lang(2))); a.act(Act::SignOut); rest(&mut a); assert_eq!((a.house.manner.large, a.house.manner.lang), (1, 2)); }

#[test] fn how_one_stands_is_one_of_three_and_said_in_words() { for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] {
    let mut a = told(w, h, usual()); set_at(&mut a, Set::Seen); press(&mut a, Act::Desk(Do::Stand(1))); let mut a = { let mut b = a; b.act(Act::Desk(Do::Stand(1))); assert_eq!(patch(&mut b), json!({ "status": "dnd" })); b }; assert!(!a.disturbed()); a.act(Act::Desk(Do::Stand(2))); assert_eq!(patch(&mut a), json!({ "status": "invisible" })); a.act(Act::Desk(Do::Stand(0))); assert_eq!(patch(&mut a), json!({ "status": "online" }));
} }
/// Whoever is busy, or does not want to hear of it, gets the message and no sound.
#[test] fn what_one_does_not_want_to_hear_of_makes_no_sound() {
    let rings = |a: &mut App, n: u32| { a.asks(); say(a, "MESSAGE_CREATE", message(&format!("01b-{n}"), "01a-vex", "ตื่นยัง", MS + n as i64)); a.asks().iter().any(|x| matches!(x, Ask::Ring { .. })) }; let mut a = told(1470.0, 849.0, usual()); let to = one(&a, "01a-vex");
    assert!(rings(&mut a, 1)); set_at(&mut a, Set::Bell); press(&mut a, Act::Desk(Do::Told(0))); assert!(!a.hears_of(0)); assert!(!rings(&mut a, 2)); assert_eq!(a.house.unread(to), 2, "it is there all the same"); a.act(Act::Desk(Do::Told(0))); assert_eq!(patch(&mut a), json!({ "hush": [] })); assert!(rings(&mut a, 3)); a.act(Act::Desk(Do::Stand(1))); assert!(!rings(&mut a, 4));
    a.act(Act::Desk(Do::Told(3))); assert_eq!(patch(&mut a), json!({ "hush": ["hearts"] }));
}
#[test] fn a_server_that_does_not_know_it_is_not_asked() { let mut a = told(402.0, 874.0, json!({ "status": "online" })); a.act(Act::Set(Set::List)); rest(&mut a); assert!(!a.mine.yours.can_hush() && spot(&a, Act::Set(Set::Bell)).is_none()); }

#[test] fn where_one_is_signed_in_is_listed_and_ended() { for (w, h) in [(1470.0, 849.0), (320.0, 568.0)] {
    let mut a = told(w, h, usual()); a.act(Act::Set(Set::Logins)); let c = calls(&a.asks()); let q = c.iter().find(|c| c.2 == "/api/me/logins").expect("asked for"); a.answer(q.0, 200, &json!({ "logins": [{ "id": "aa", "via": "mac", "since": 1, "at": MS, "here": true }, { "id": "bb", "via": "ios", "since": 1, "at": MS, "here": false }, { "id": "cc", "via": "Safari, iPhone", "since": 1, "at": MS, "here": false }] }).to_string()); rest(&mut a);
    let words: String = a.spoken().iter().map(|s| s.words.clone()).collect::<Vec<_>>().join("|"); assert!(words.contains("Warren บน Mac") && words.contains("Safari, iPhone") && words.contains("เครื่องนี้"), "{words}"); assert!(spot(&a, Act::Desk(Do::There(Some(0)))).is_none(), "not the one in their hands"); a.asks();
    press(&mut a, Act::Desk(Do::There(Some(1)))); a.act(Act::Desk(Do::There(None))); let c: Vec<_> = calls(&a.asks()).into_iter().map(|c| (c.1, c.2)).collect(); assert!(c.contains(&("DELETE".into(), "/api/me/logins".into())), "{c:?}");
} }
#[test] fn everything_of_theirs_opens_where_a_file_can_be_kept() { let mut a = told(402.0, 874.0, usual()); set_at(&mut a, Set::Account); a.asks(); a.act(Act::Desk(Do::Carry)); let c = calls(&a.asks()); let q = c.iter().find(|c| c.2 == "/api/me/carry").expect("asked for"); assert_eq!(q.3, json!({ "lang": "th" })); a.answer(q.0, 200, &json!({ "url": "/api/carry/x", "until": MS }).to_string()); assert!(a.asks().iter().any(|x| matches!(x, Ask::Open { url } if url.ends_with("/api/carry/x")))); }

// ---- your face: which piece of a photo
/// Signed in, with your name and face open and a photo chosen, `have` times as wide as high.
fn choosing((w, h): (f32, f32), large: u8, have: f32) -> App {
    let mut a = inside(); a.resize(w, h, 2.0, [0.0; 2]); a.house.manner.large = large; a.resize(w, h, 2.0, [0.0; 2]); a.act(Act::Desk(Do::Open(Desk::Me))); rest(&mut a); a.asks(); a.photos_coming(1); a.add_photo("my-face"); let p = a.pic("my-face"); a.got(p, 1000.0 * have, 1000.0); rest(&mut a); a
}
fn sent(asks: &[Ask]) -> Vec<(String, String, Option<[f32; 4]>)> { asks.iter().filter_map(|x| if let Ask::Upload { kind, key, cut, .. } = x { Some((kind.clone(), key.clone(), *cut)) } else { None }).collect() }
#[test] fn the_piece_of_a_photo_that_is_ones_face_is_chosen_before_it_is_used() { for size in [(1470.0, 849.0), (402.0, 874.0), (320.0, 568.0)] { for large in [0, 2] {
    let mut a = choosing(size, large, 2.0); let why = format!("{size:?} {large}"); assert!(sent(&a.asks()).is_empty(), "{why}: nothing goes out before it is said"); let z = a.enlarged();
    // all of it is in the window, and what can be pressed is large enough
    for act in [Do::Lay, Do::Near, Do::Use, Do::Face] { let h = a.hits.iter().find(|h| h.act == Act::Desk(act)).unwrap_or_else(|| panic!("{why}: {act:?}")); for k in 0..2 { let end = [a.w, a.full][k]; assert!(h.c[k] - h.half[k] >= -0.5 && h.c[k] + h.half[k] <= end + 0.5, "{why}: {act:?} is at {:?} {:?} of {end}", h.c, h.half); } assert!(h.half[1] >= 19.9, "{why}: {act:?}"); }
    // a wide photo has its middle there; pulled to the right, what was further left comes, and it stops where the photo ends
    let p = spot(&a, Act::Desk(Do::Lay)).expect("the photo").map(|v| v * z); let pull = |a: &mut App, d: [f32; 2]| { a.down(p[0], p[1]); for n in 1..=8 { a.moved(p[0] + d[0] * n as f32 / 8.0, p[1] + d[1] * n as f32 / 8.0); } a.up(); rest(a); };
    pull(&mut a, [60.0, 0.0]); let of = |a: &App| -> [f32; 4] { a.mine.piece.as_ref().expect("still").cut(2.0) }; let one = of(&a); assert!(one[0] < 0.25 && one[0] > 0.0 && (one[2] - 0.5).abs() < 0.001 && one[3] == 1.0, "{why}: {one:?}"); pull(&mut a, [90000.0, 0.0]); assert_eq!(of(&a)[0], 0.0, "{why}");
    // nearer by the line, and by two fingers
    let l = spot(&a, Act::Desk(Do::Near)).expect("the line").map(|v| v * z); a.down(l[0], l[1]); a.up(); rest(&mut a); let near = of(&a); assert!(near[3] < 0.6 && near[3] > 0.2, "{why}: {near:?}"); a.down(p[0], p[1]); a.pinch([p[0] - 20.0, p[1]], [p[0] + 20.0, p[1]]); a.pinch([p[0] - 26.0, p[1]], [p[0] + 26.0, p[1]]); a.up(); rest(&mut a); let two = of(&a); assert!((near[3] / two[3] - 1.3).abs() < 0.02 || two[3] <= 0.2501, "{why}: {two:?}");
    // the sheet is still there, and only this piece goes out
    let u = spot(&a, Act::Desk(Do::Use)).expect("the button").map(|v| v * z); let asks = tap(&mut a, u[0], u[1]); let v = sent(&asks); assert_eq!(v.len(), 1, "{why}"); assert_eq!((v[0].0.as_str(), v[0].1.as_str()), ("avatar", "my-face")); assert_eq!(v[0].2, Some(two), "{why}"); assert!(!a.has_piece()); assert_eq!(a.text("a-name"), a.house.rooms[0].name, "{why}: what was written there stays");
} } }
#[test] fn a_square_photo_goes_as_it_is_and_one_that_is_left_is_not_used() {
    let mut a = choosing((402.0, 874.0), 0, 1.0); let v = sent(&press(&mut a, Act::Desk(Do::Use))); assert_eq!(v[0].2, None, "nothing is cut off, so nothing is drawn anew");
    let mut a = choosing((402.0, 874.0), 0, 0.6); a.act(Act::Shut); rest(&mut a); assert!(sent(&a.asks()).is_empty()); a.act(Act::Desk(Do::Open(Desk::Me))); rest(&mut a); assert!(!a.has_piece(), "it does not come back by itself");
}

#[test] fn of_a_gif_its_first_picture_is_cut_and_that_is_said() {
    // the way a Mac brings it, and the way a browser and Windows do
    for how in [0, 1] { let mut a = inside(); a.resize(402.0, 874.0, 2.0, [0.0; 2]); a.act(Act::Desk(Do::Open(Desk::Me))); rest(&mut a); a.photos_coming(1); if how == 0 { a.add_clip("my-gif", 1.0, 0.0, "my-gif", false); } else { a.photo_moves("my-gif"); a.add_photo("my-gif#1.0000"); } rest(&mut a); a.frame();
        assert!(a.has_piece()); assert!(a.spoken().iter().any(|s| s.words.contains("ภาพแรกของ GIF")), "{how}"); let v = sent(&press(&mut a, Act::Desk(Do::Use))); assert_eq!(v[0].2, Some([0.0, 0.0, 1.0, 1.0]), "{how}: also a square one, or all its pictures would go up"); }
}
#[test] fn a_wheel_and_two_fingers_on_a_trackpad_bring_it_closer() {
    let mut a = choosing((1470.0, 849.0), 0, 2.0); let p = spot(&a, Act::Desk(Do::Lay)).expect("the photo"); let of = |a: &App| -> f32 { a.mine.piece.as_ref().expect("still").cut(2.0)[3] }; assert_eq!(of(&a), 1.0);
    a.wheel(p[0], p[1], 0.0, 100.0, 0); let one = of(&a); assert!(one < 0.85 && one > 0.7, "a notch is a step, not all the way: {one}"); a.wheel(p[0], p[1], 0.0, 100.0, 3); assert_eq!(of(&a), one, "what glides on is nothing"); a.wheel(p[0], p[1], 0.0, -9000.0, 1); assert_eq!(of(&a), 1.0, "and never further than the photo goes");
    assert!(a.closer(1.5)); assert!((of(&a) - 1.0 / 1.5).abs() < 0.001); assert!(a.closer(f32::NAN)); a.wheel(20.0, 20.0, 0.0, 100.0, 0); assert!((of(&a) - 1.0 / 1.5).abs() < 0.001, "only over it"); a.act(Act::Shut); rest(&mut a); assert!(!a.closer(1.5), "there is nothing to bring closer");
}
#[test] fn a_crews_picture_is_cut_too_and_square() {
    let mut a = super::crews_by_hand::with(json!(["post", "dress"]), true); let c = 0; a.show(Place::Keep(c, crews::Part::Front)); rest(&mut a); a.asks(); a.photos_coming(1); a.add_photo("my-flag#0.5000"); rest(&mut a); assert!(sent(&a.asks()).is_empty()); assert!(a.has_piece());
    let v = sent(&press(&mut a, Act::Desk(Do::Use))); assert_eq!((v[0].0.as_str(), v[0].1.as_str()), ("icon", "my-flag")); let cut = v[0].2.expect("a piece"); assert!((cut[3] - 0.5).abs() < 0.001 && cut[2] == 1.0, "{cut:?}"); rest(&mut a); assert!(a.over.is_none(), "back on its page"); assert_eq!(a.place, Place::Keep(c, crews::Part::Front));
    a.photos_coming(1); a.add_photo("my-other#1.0000"); rest(&mut a); a.act(Act::Shut); rest(&mut a); assert!(sent(&a.asks()).is_empty(), "left is not used");
}

// ---- who is on your page now
fn visits(a: &mut App, id: &str, on: bool) { say(a, "PRESENCE_UPDATE", json!({ "userId": id, "status": "online" })); say(a, "VISIT", json!({ "userId": id, "on": on })); rest(a); }
#[test] fn a_friend_who_is_on_your_page_is_on_it() { for year in super::super::suit::Year::all().map(|y| y.id()) { for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] {
    let mut a = inside(); a.resize(w, h, 1.0, [0.0; 2]); a.house.rooms[0].era = Some(warren_page::Page { id: year.into(), ..Default::default() }); a.web.rev += 1; a.show(Place::Page(0)); rest(&mut a); let v = who(&a, "01a-vex"); let there = |a: &mut App| { a.frame(); a.hits.iter().any(|h| h.act == Act::Pop(To::One(v))) }; let why = format!("{year} at {w}");
    assert!(!there(&mut a), "{why}: nobody yet"); visits(&mut a, "01a-vex", true); assert!(there(&mut a), "{why}: Vex is there"); assert!(a.spoken().iter().any(|s| s.words.contains("Vex") && s.words.ends_with(", ทัก")), "{why}: and whoever listens hears it, and what a press does");
    // it is in none of what is kept, sent or shown to others
    assert!(a.my_own().things.is_empty(), "{why}"); a.act(Act::Dress); rest(&mut a); assert!(!there(&mut a), "{why}: not while it is dressed"); a.act(Act::Done); rest(&mut a);
    // who does not want to be seen, or is no friend, is not
    for (busy, here, bond) in [(true, true, Bond::Friend), (false, false, Bond::Friend), (false, true, Bond::None), (false, true, Bond::Blocked)] { let r = &mut a.house.rooms[v]; (r.busy, r.here, r.bond) = (busy, here, bond); a.web.rev += 1; rest(&mut a); assert!(a.at_mine().is_empty() && !there(&mut a), "{why}: {busy} {here} {bond:?}"); }
    let r = &mut a.house.rooms[v]; (r.busy, r.here, r.bond) = (false, true, Bond::Friend); a.web.rev += 1; rest(&mut a); assert_eq!(a.at_mine(), vec![v]); visits(&mut a, "01a-vex", false); assert!(!there(&mut a), "{why}: and gone");
} } }
#[test] fn who_was_there_before_you_came_is_known_and_a_stranger_is_never_said() {
    let mut a = inside(); let vex = who(&a, "01a-vex"); let ready = |v: Value| json!({ "me": person("01a-me", "Me"), "profile": {}, "ops": ["VISIT"], "relationships": [{ "type": "friend", "user": person("01a-vex", "Vex") }], "presences": [{ "userId": "01a-vex", "status": "online" }], "channels": [], "visitors": v });
    say(&mut a, "READY", ready(json!(["01a-vex", "01a-nobody"]))); rest(&mut a); assert_eq!(a.at_mine(), vec![vex]); say(&mut a, "READY", ready(json!([]))); rest(&mut a); assert!(a.at_mine().is_empty(), "a new line says it anew");
}
// ---- and that you are on somebody's
/// Where the server is told that you are, the last thing it was told.
fn stands(a: &mut App) -> Option<Value> { a.asks().iter().filter_map(|x| if let Ask::Tell { text } = x { serde_json::from_str::<Value>(text).ok().filter(|v| v["op"] == "VISIT") } else { None }).last().map(|v| v["d"]["u"].clone()) }
/// (the server answers all the while, or the line would be given up)
fn seconds(a: &mut App, n: u32) { for _ in 0..n { for _ in 0..20 { a.tick(0.05); } say(a, "PONG", json!({})); } a.frame(); }
fn on_the_line(a: &mut App, s: Value) { a.net.ops.push("VISIT".into()); a.front(true); a.settings_are(&s); }
#[test] fn before_a_friend_sees_you_on_their_page_you_are_told_and_can_say_no() { for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] {
    let start = |on: Value| { let mut a = inside(); a.resize(w, h, 1.0, [0.0; 2]); on_the_line(&mut a, on); let v = who(&a, "01a-vex"); a.asks(); a.show(Place::Page(v)); for _ in 0..6 { a.tick(0.1); } a.frame(); (a, v) }; let set = |on: bool| json!({ "status": "online", "seenVisiting": on });
    let (mut a, _) = start(set(true)); assert!(a.spoken().iter().any(|s| s.words.contains("เขาจะเห็นว่าคุณ")), "{w}: it is said"); assert!(stands(&mut a).is_none_or(|v| v.is_null()), "{w}: and nobody saw it yet"); seconds(&mut a, 9); assert_eq!(stands(&mut a), Some(json!("01a-vex")), "{w}: now they do");
    // once is enough
    a.show(Place::Feed); seconds(&mut a, 1); assert_eq!(stands(&mut a), Some(Value::Null)); let v = who(&a, "01a-vex"); a.show(Place::Page(v)); seconds(&mut a, 1); assert!(!a.spoken().iter().any(|s| s.words.contains("เขาจะเห็นว่าคุณ"))); assert_eq!(stands(&mut a), Some(json!("01a-vex")));
    // nobody touches it, or they went to something else: they are not there any more, and are again when they come back
    seconds(&mut a, 302); assert_eq!(stands(&mut a), Some(Value::Null), "{w}: left lying there"); a.points(9.0, 300.0); a.down(9.0, 300.0); a.up(); seconds(&mut a, 1); assert_eq!(stands(&mut a), Some(json!("01a-vex")));
    // no
    let (mut a, _) = start(set(true)); let asks = press(&mut a, Act::Desk(Do::Undo)); assert_eq!(calls(&asks).into_iter().find(|c| c.2 == "/api/me/settings").expect("told").3, json!({ "seenVisiting": false }));
    // whoever said no is not asked again, and neither is who is hidden: they are seen nowhere anyway
    for s in [set(false), json!({ "status": "invisible", "seenVisiting": true }), json!({ "status": "dnd", "seenVisiting": true })] { let (mut a, _) = start(s); seconds(&mut a, 1); assert!(!a.spoken().iter().any(|s| s.words.contains("เขาจะเห็นว่าคุณ"))); assert!(!a.house.roamed, "they are told when it becomes so"); }
} }
#[test] fn that_friends_see_you_there_is_a_switch() {
    let mut a = told(402.0, 874.0, json!({ "status": "online", "hush": [], "dmPrivacy": "friends", "seenVisiting": true })); set_at(&mut a, Set::Seen); press(&mut a, Act::Desk(Do::Roam(false))); a.act(Act::Desk(Do::Roam(false))); assert_eq!(patch(&mut a), json!({ "seenVisiting": false })); rest(&mut a); a.frame(); assert!(a.hits.iter().any(|h| h.act == Act::Desk(Do::Roam(true))));
    a.act(Act::Desk(Do::Stand(2))); rest(&mut a); a.frame(); assert!(!a.hits.iter().any(|h| matches!(h.act, Act::Desk(Do::Roam(_)))), "whoever is hidden is seen nowhere"); a.settings_are(&usual()); rest(&mut a); a.frame(); assert!(!a.hits.iter().any(|h| matches!(h.act, Act::Desk(Do::Roam(_)))), "a server from before has no such thing");
}
#[test] fn the_year_you_wear_is_in_sight_when_the_row_of_them_comes() { for year in ["1998", "2008", "2020"] { for w in [320.0, 390.0, 1470.0] {
    let mut a = inside(); a.resize(w, 844.0, 1.0, [0.0; 2]); a.house.rooms[0].era = Some(warren_page::Page { id: year.into(), ..Default::default() }); a.web.rev += 1; a.show(Place::Page(0)); rest(&mut a); a.act(Act::Dress); rest(&mut a); if a.web.dress.tray != super::super::dress::Tray::Years { a.act(Act::Dressing(super::super::dress::Do::Open(super::super::dress::Tray::Years))); rest(&mut a); } a.frame();
    let k = super::super::era::ERAS.iter().position(|e| e.0 == year).expect("a year"); let (x, half) = a.hits.iter().filter(|h| h.act == Act::Panel && h.half[0] < 90.0).map(|h| (h.c[0], h.half[0])).next().unwrap_or_else(|| panic!("{year} at {w}: number {k} is in sight")); assert!(x - half * 0.5 > 0.0 && x + half * 0.5 < w, "{year} at {w}: {x}");
} } }
#[test] fn every_year_says_it_in_words_of_its_own() { let mut v: Vec<&str> = super::super::suit::Year::all().map(|y| y.calls()).collect(); let n = v.len(); assert!(v.iter().all(|t| t.contains("{}") && *t != "{} is here")); v.sort(); v.dedup(); assert_eq!(v.len(), n); }
