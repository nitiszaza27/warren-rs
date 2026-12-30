//! Fingers, and the window in words.
use super::*;
use super::super::caption::EACH;

fn hand() -> App { let mut a = phone(); a.fingers(true); rest(&mut a); a }
/// A finger that goes from here to there in so many sixtieths of a second, and lets go while it is still moving.
fn flick(a: &mut App, from: [f32; 2], to: [f32; 2], n: usize) { a.down(from[0], from[1]); for i in 1..=n { let f = i as f32 / n as f32; a.moved(from[0] + (to[0] - from[0]) * f, from[1] + (to[1] - from[1]) * f); a.tick(1.0 / 60.0); a.frame(); } }
fn rolled(a: &App, k: Pane) -> f32 { a.rolls.get(&k).map_or(0.0, |r| r[0]) }
fn talk_with(a: &mut App, id: &str) -> To { let to = one(a, id); press(a, Act::Tab(Place::Chats)); press(a, Act::Open(to)); to }

#[test] fn what_is_thrown_glides_on_and_what_is_held_still_does_not() {
    let mut a = hand(); flick(&mut a, [200.0, 600.0], [200.0, 420.0], 8); a.up(); let at = rolled(&a, Pane::Feed); assert!(at > 150.0); rest(&mut a); rest(&mut a); let far = rolled(&a, Pane::Feed); assert!(far > at + 300.0, "it was thrown: {at} {far}");
    for _ in 0..200 { a.tick(1.0 / 60.0); } let end = rolled(&a, Pane::Feed); rest(&mut a); assert_eq!(rolled(&a, Pane::Feed), end, "and comes to rest");
    let mut a = hand(); flick(&mut a, [200.0, 600.0], [200.0, 420.0], 8); for _ in 0..20 { a.tick(1.0 / 60.0); } a.up(); let at = rolled(&a, Pane::Feed); rest(&mut a); assert!((rolled(&a, Pane::Feed) - at).abs() < 2.0, "held still, it stays where it was put");
    // as fast on a screen that is drawn twice as often
    let speed = |hz: f32| { let mut a = hand(); a.down(200.0, 600.0); let n = (hz / 8.0) as usize; for i in 1..=n { a.moved(200.0, 600.0 - 200.0 * i as f32 / n as f32); a.tick(1.0 / hz); } a.up(); a.fling.map_or(0.0, |f| f.1) }; let (s, q) = (speed(60.0), speed(120.0)); assert!((s - q).abs() < s.abs() * 0.1 && s < -1000.0, "{s} {q}");
}
#[test] fn past_its_end_it_gives_a_little_and_comes_back() {
    let mut a = hand(); flick(&mut a, [200.0, 300.0], [200.0, 700.0], 20); let x = a.rolled(Pane::Feed); assert!(x < -60.0 && x > -400.0, "less than the finger went: {x}"); a.up(); for _ in 0..120 { a.tick(1.0 / 60.0); a.frame(); } assert_eq!(a.rolled(Pane::Feed), 0.0);
    // a conversation rests on its newest, and gives the other way
    let to = talk_with(&mut a, "kittie"); flick(&mut a, [200.0, 500.0], [200.0, 300.0], 12); assert!(a.rolled(Pane::Talk(to)) < -20.0); a.up(); rest(&mut a); rest(&mut a); assert_eq!(a.rolled(Pane::Talk(to)), 0.0);
    // a mouse pulls nothing past anything
    let mut a = phone(); flick(&mut a, [200.0, 300.0], [200.0, 700.0], 20); assert_eq!(a.rolled(Pane::Feed), 0.0);
}
#[test] fn a_finger_that_stops_what_glides_presses_nothing() {
    let mut a = hand(); flick(&mut a, [200.0, 600.0], [200.0, 300.0], 5); a.up(); a.tick(1.0 / 60.0); a.frame(); assert!(a.fling.is_some()); let was = (a.place, a.house.posts.iter().filter(|p| p.liked).count());
    for y in [300.0, 420.0, 540.0] { a.fling = Some((Pane::Feed, -900.0)); a.down(180.0, y); a.up(); a.frame(); assert!(a.over.is_none() && a.fling.is_none()); assert_eq!((a.place, a.house.posts.iter().filter(|p| p.liked).count()), was); }
}
#[test] fn beside_a_button_is_on_it_for_a_finger() {
    let mut a = hand(); press(&mut a, Act::Tab(Place::Chats)); let h = a.hits.iter().rev().find(|h| h.act == Act::Plus).expect("something new"); let (c, r) = (h.c, h.half); let p = [[-r[0] - 6.0, 0.0], [r[0] + 6.0, 0.0], [0.0, -r[1] - 6.0], [0.0, r[1] + 6.0]].map(|d| [c[0] + d[0], c[1] + d[1]]).into_iter().find(|p| matches!(a.hit(*p), Act::Nothing | Act::Panel | Act::Pane(_))).expect("room beside it"); assert_eq!(a.aim(p), Act::Plus); a.fingers(false); assert_ne!(a.aim(p), Act::Plus, "a mouse is exact");
}
#[test] fn swept_aside_a_conversation_leads_back_to_the_list() {
    let mut a = hand(); let to = talk_with(&mut a, "yuki"); let scenes = a.frame().len();
    flick(&mut a, [6.0, 400.0], [120.0, 404.0], 30); assert_eq!(a.chat, Some(to), "nothing has happened yet"); assert!(a.frame().len() > scenes, "the list shows beside it"); for _ in 0..20 { a.tick(1.0 / 60.0); } a.up(); rest(&mut a); assert_eq!(a.chat, Some(to), "not far enough"); assert_eq!(a.frame().len(), scenes);
    flick(&mut a, [6.0, 400.0], [300.0, 404.0], 20); a.up(); assert_eq!((a.place, a.chat), (Place::Chats, None)); rest(&mut a); assert_eq!(a.frame().len(), scenes);
    // a flick is enough, from anywhere that does not go sideways itself, and the way back is the same as the arrow's
    let k = who(&a, "kittie"); press(&mut a, Act::Tab(Place::People)); a.enter("kittie"); rest(&mut a); assert_eq!(a.place, Place::Page(k)); flick(&mut a, [150.0, 500.0], [260.0, 505.0], 5); a.up(); rest(&mut a); assert_eq!(a.place, Place::People);
    // the system took the finger away: it was not meant
    let to = talk_with(&mut a, "yuki"); flick(&mut a, [6.0, 400.0], [330.0, 404.0], 20); a.cancel(); rest(&mut a); assert_eq!(a.chat, Some(to));
    // nowhere to go back to
    let mut a = hand(); flick(&mut a, [6.0, 400.0], [300.0, 404.0], 10); a.up(); rest(&mut a); assert_eq!(a.place, Place::Feed);
}
#[test] fn a_sheet_is_pushed_away() {
    let mut a = hand(); a.act(Act::Door); rest(&mut a); assert!(a.over.is_some());
    flick(&mut a, [200.0, 200.0], [200.0, 260.0], 30); for _ in 0..20 { a.tick(1.0 / 60.0); } a.up(); rest(&mut a); assert!(a.over.is_some(), "a little is not enough"); flick(&mut a, [200.0, 200.0], [200.0, 480.0], 12); assert!(a.over.is_some()); a.up(); rest(&mut a); assert!(a.over.is_none()); assert_eq!(a.place, Place::Feed);
    let i = who(&a, "kittie"); press(&mut a, Act::Story(i)); flick(&mut a, [200.0, 300.0], [200.0, 620.0], 10); a.up(); rest(&mut a); assert!(a.over.is_none());
}
#[test] fn a_touch_the_system_takes_away_did_not_happen() {
    let mut a = hand(); let k = (0..40).find_map(|_| { let k = (0..a.house.posts.len()).find(|k| spot(&a, Act::Like(*k)).is_some()); if k.is_none() { a.wheel(200.0, 500.0, 0.0, -90.0, 0); a.frame(); } k }).expect("a heart"); rest(&mut a); let p = spot(&a, Act::Like(k)).expect("a heart"); let was = a.house.posts[k].liked; a.down(p[0], p[1]); a.cancel(); rest(&mut a); assert_eq!(a.house.posts[k].liked, was); a.up(); assert_eq!(a.house.posts[k].liked, was);
    tap(&mut a, p[0], p[1]); assert_eq!(a.house.posts[k].liked, !was); assert_eq!(a.mouse, [-1.0; 2], "and a finger that left points at nothing");
}
#[test] fn the_window_is_told_in_words() {
    for (wide, w, h) in [(false, 390.0, 844.0), (true, 1470.0, 849.0), (true, 834.0, 1210.0)] {
        let mut a = open(sample(), w, h); a.fingers(!wide); rest(&mut a); let find = |v: &[Said], w: &str| v.iter().position(|s| s.words.contains(w)); let v = a.spoken();
        assert!(v.iter().any(|s| s.kind == "tab" && s.words == "หน้าแรก" && s.on), "{v:#?}"); assert!(v.iter().any(|s| s.kind == "tab" && s.words.starts_with("แชท") && !s.on)); assert!(v.iter().all(|s| !s.words.is_empty() && s.at[2] > 0.0 && s.at[3] > 0.0)); assert!(find(&v, "สตอรี่ของ").is_some()); assert!(v.iter().all(|s| s.words != "ปุ่ม"), "{:#?}", v.iter().filter(|s| s.words == "ปุ่ม").collect::<Vec<_>>());
        let to = talk_with(&mut a, "kittie"); a.said("kittie", "ไปไหนมา".into(), None); rest(&mut a); let v = a.spoken(); let m = v.iter().find(|s| s.kind == "message" && s.words.contains("ไปไหนมา")).expect("the message"); assert!(m.words.starts_with(&a.name(who(&a, "kittie")))); assert_eq!(v.iter().filter(|s| s.words.contains("ไปไหนมา") && s.kind != "message").count(), usize::from(wide), "once, and in the list beside it"); assert!(v.iter().any(|s| s.kind == "field")); assert!(v.iter().any(|s| s.words == "แนบรูป"));
        // what is pressed by its place in the list is what is pressed with a finger
        let b = v.iter().find(|s| s.words == "ธีมแชท").expect("the looks"); tap(&mut a, b.at[0] + b.at[2] / 2.0, b.at[1] + b.at[3] / 2.0); assert!(a.dyeing); a.dyeing = false; let _ = to;
        // under a sheet there is nothing
        a.act(Act::Door); rest(&mut a); let v = a.spoken(); assert!(find(&v, "เข้าสู่ระบบ").is_some() && find(&v, "ไปไหนมา").is_none() && v.iter().all(|s| s.kind != "tab"), "{v:#?}"); a.act(Act::Shut);
    }
    // things that stand in a room are there to look at, not to press
    let mut house = sample(); house.rooms[1].era = None; let mut a = open(house, 1200.0, 800.0); a.show(Place::Page(1)); a.cover.set(0.0); rest(&mut a); let v = a.spoken(); assert!(v.iter().any(|s| s.words.starts_with("ตัวเลือกอื่น") && s.kind == "button")); assert!(v.iter().all(|s| s.words != "ปุ่ม" && (!s.id.starts_with("Thing") || s.kind == "words")), "{v:#?}");
    // a page of an older web is a picture, and is read out all the same; listening to it paints nothing
    let mut a = web(); go(&mut a, "kittie"); a.frame(); a.boards(); let v = a.spoken(); assert!(v.iter().filter(|s| s.kind == "words").count() > 12, "{v:#?}"); assert!(v.iter().any(|s| s.kind == "button" && s.words.contains("Raven")), "{v:#?}"); a.frame(); assert!(a.boards().is_empty()); assert!(a.kit().heard.is_none());
}
#[test] fn a_phone_is_named_to_the_server_once_somebody_is_signed_in() {
    let mut a = phone(); a.device("ab12"); assert!(calls(&a.asks()).is_empty()); a.move_in_as("00000000-0000-0000-0000-000000000001"); a.socket(true); a.asks(); a.heard(&json!({ "t": "READY", "d": { "me": { "id": "00000000-0000-0000-0000-000000000001", "username": "me" }, "ops": [] } }).to_string());
    let c: Vec<_> = calls(&a.asks()).into_iter().filter(|c| c.2 == "/api/push/devices").collect(); assert_eq!(c.len(), 1); assert_eq!((c[0].1.as_str(), &c[0].3), ("POST", &json!({ "token": "ab12", "platform": "ios", "lang": "th" }))); a.device("ab12"); assert!(calls(&a.asks()).is_empty(), "the same name twice is not news"); a.device("cd34"); assert_eq!(calls(&a.asks()).len(), 1);
    a.ended(); assert!(!a.net.on()); assert!(a.notice.is_some()); rest(&mut a); assert!(spot(&a, Act::SignIn).is_some(), "the way in is open");
}
#[test] fn an_answer_that_comes_too_late_is_nobodys() {
    let mut a = phone(); let me = "00000000-0000-0000-0000-000000000001"; a.move_in_as(me); a.socket(true); a.heard(&json!({ "t": "READY", "d": { "me": { "id": me, "username": "me" }, "ops": [] } }).to_string()); let old: Vec<u32> = calls(&a.asks()).iter().map(|c| c.0).collect(); assert!(!old.is_empty());
    a.ended(); a.move_in_as(me); a.socket(true); a.heard(&json!({ "t": "READY", "d": { "me": { "id": me, "username": "me" }, "ops": [] } }).to_string()); let new: Vec<u32> = calls(&a.asks()).iter().map(|c| c.0).collect(); assert!(new.iter().all(|n| !old.contains(n)), "{old:?} {new:?}");
    // not even one that says the login is over: that was the other login
    for n in old { a.answer(n, 401, r#"{"error":{"code":"unauthorized"}}"#); } assert!(a.net.on()); a.answer(new[0], 401, r#"{"error":{"code":"unauthorized"}}"#); assert!(!a.net.on());
}
#[test] fn what_is_not_looked_at_is_asked_for_again() {
    let mut a = mac(); let v: Vec<_> = a.wants().into_iter().filter(|w| w.1.starts_with("scene/")).collect(); assert!(v.len() < WORLDS.len() / 2, "only the worlds that are seen: {v:?}"); let before = v.len(); a.act(Act::NewStory); rest(&mut a); let v: Vec<_> = a.wants().into_iter().filter(|w| w.1.starts_with("scene/")).collect(); assert!(before + v.len() >= PLACES, "{before} {v:?}"); assert!(v.iter().all(|w| w.0 >= POSTER && w.0 < STAGE));
    a.frame(); assert!(a.wants().iter().all(|w| !w.1.starts_with("scene/")), "once"); a.lost(Pic::Poster(2)); a.frame(); assert_eq!(a.wants().iter().filter(|w| w.1.starts_with("scene/")).count(), 1);
    let mut house = sample(); house.rooms[1].era = None; let mut a = open(house, 1470.0, 849.0); a.wants(); a.show(Place::Page(1)); a.cover.set(0.0); a.frame(); let v: Vec<_> = a.wants().into_iter().filter(|w| w.0 >= STAGE).collect(); assert_eq!(v.len(), 1, "a page that is footage needs what is behind it");
}
#[test] fn every_field_can_be_heard_and_a_password_never_is() {
    use super::super::account::{Desk, Do}; for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] {
        let mut a = open(sample(), w, h); a.fingers(w < 700.0); a.act(Act::Desk(Do::Open(Desk::Up))); rest(&mut a); a.texts.insert("a-pass", "nobody hears".into()); a.texts.insert("a-mail", "x@example.com".into()); rest(&mut a); let v = a.spoken();
        let f: Vec<&Said> = v.iter().filter(|s| s.kind == "field").collect(); assert_eq!(f.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), ["field-a-name", "field-a-user", "field-a-born", "field-a-mail", "field-a-pass"], "in the order they stand"); assert!(f[3].words.ends_with("x@example.com") && f[3].words.starts_with("อีเมล")); assert!(f[4].words.contains("กรอกแล้ว"));
        assert!(!v.iter().any(|s| s.words.contains("nobody") || s.words.contains('•')), "{v:#?}"); assert!(!v.iter().any(|s| s.kind == "words" && s.words.starts_with("ตั้งรหัสผ่าน"))); a.act(Act::Shut);
        let to = talk_with(&mut a, "kittie"); a.said("kittie", "ไปไหนมา".into(), None); let _ = to; rest(&mut a); let v = a.spoken(); let last = v.iter().rposition(|s| s.kind == "message").expect("said"); let field = v.iter().position(|s| s.kind == "field" && s.at[1] > h / 2.0).expect("somewhere to write"); assert!(field > last, "what was said is read before the answer is written: {last} {field}");
    }
}
#[test] fn nothing_is_only_called_a_button() {
    for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] { let mut a = open(sample(), w, h); a.fingers(w < 700.0); rest(&mut a); let mut bad = vec![]; let n = a.house.rooms.len();
        for p in [Place::Feed, Place::Swipe, Place::Chats, Place::People].into_iter().chain((0..n).map(Place::Page)) { a.show(p); a.cover.set(if matches!(p, Place::Page(_)) { 0.0 } else { 1.0 }); rest(&mut a); a.boards(); for s in a.spoken() { if s.words == "ปุ่ม" { bad.push(format!("{p:?} {} {:?}", s.id, s.at)); } } }
        bad.sort(); bad.dedup(); assert!(bad.is_empty(), "{w}: {bad:#?}"); }
}
/// Where the app draws the window's own buttons, nothing else can be pressed there: whoever closes a story closes a story.
#[test] fn nothing_lies_under_the_buttons_of_the_window() {
    use super::super::{account::{About, Desk}, over::{Make, Over}, shelf::Shelf};
    for (w, h) in [(1430.0, 849.0), (1100.0, 560.0), (900.0, 600.0), (760.0, 1000.0), (560.0, 560.0), (400.0, 700.0), (380.0, 560.0)] {
        let mut a = open(sample(), w, h); a.caption(Default::default()); rest(&mut a); let (k, p) = (who(&a, "kittie"), a.house.posts[0].id.clone()); let ring = a.ring(); let to = one(&a, "yuki");
        let free = |a: &mut App, what: &str| { rest(a); let left = a.w - EACH * 3.0; for h in &a.hits { let (x, y, whole) = (h.c[0] + h.half[0], h.c[1] - h.half[1], h.half[0] * 2.0 >= a.w - 1.0); assert!(whole || matches!(h.act, Act::Nothing | Act::Panel) || x <= left + 0.5 || y >= bar::TOP - 2.0, "{what} at {w}: {:?} {:?} {:?}", h.act, h.c, h.half); } for i in 0..3 { let x = a.w - EACH * (i as f32 + 0.5); assert_eq!(a.hit([x, 20.0]), Act::Panel, "{what} at {w}x{h}: the window's own"); } };
        free(&mut a, "the feed"); a.act(Act::Story(ring[0])); assert!(matches!(a.over, Some(Over::Story(_)))); free(&mut a, "a story"); a.act(Act::Shut);
        for (what, o) in [("a post", Over::Post(p.clone())), ("a new story", Over::Make(Make { story: true, ..Make::default() })), ("a new post", Over::Make(Make::default())), ("something new", Over::New), ("a new chat", Over::NewChat(vec![])), ("a photo", Over::Peek(0)), ("their photos", Over::Shelf(k, Shelf::Pics)), ("their guestbook", Over::Shelf(k, Shelf::Book)), ("signing in", Over::Desk(Desk::In)), ("signing up", Over::Desk(Desk::Up)), ("settings", Over::Desk(Desk::Set(super::super::settings::Set::Seen))), ("a report", Over::Desk(Desk::Tell(About::Room(k)))), ("blocked ones", Over::Desk(Desk::Set(super::super::settings::Set::Blocked))), ("deleting it all", Over::Desk(Desk::Gone))] {
            a.lift_up(o); free(&mut a, what); a.act(Act::Shut); }
        for p in [Place::Chats, Place::People, Place::Page(k), Place::Page(0)] { a.act(Act::Tab(p)); free(&mut a, "a place"); } a.act(Act::Open(to)); free(&mut a, "a conversation"); a.act(Act::Tab(Place::Feed)); a.act(Act::Pop(to)); free(&mut a, "a small window");
    }
    // where the window has its own bar nothing moved
    let mut a = mac(); a.act(Act::Peek(0)); rest(&mut a); let y = a.hits.iter().rev().find(|h| h.act == Act::Shut).expect("a cross").c[1]; assert_eq!(y, 34.0);
}
/// In the smallest window there is, with the window's own buttons in the bar, in both languages: words end where their place does.
#[test] fn no_words_run_out_of_their_place() {
    for lang in ["th", "en"] { for w in [380.0, 400.0, 460.0, 560.0, 760.0] {
        let mut a = open(sample(), w, 700.0); a.manner(lang, true); a.caption(Default::default()); a.act(Act::Tab(Place::People)); rest(&mut a); let f = a.field().or_else(|| a.first.clone().map(|f| f.1)).expect("a field to look for people in"); assert_eq!(f.id, "find"); let plus = a.hits.iter().find(|h| h.act == Act::Plus).expect("something new"); assert!(f.x + f.w <= if w < 760.0 { w } else { plus.c[0] - plus.half[0] + 0.5 }, "{lang} {w}: {} {} {:?}", f.x, f.w, plus.c);
        let hint = a.hints["find"].0.clone(); let long = a.kit().ty.measure(&hint, None, Look { size: f.size, ..Look::default() }).0; assert!(long <= f.w, "{lang} {w}: {hint} is {long} wide, there is room for {}", f.w);
        a.move_in_as("0190a0a0-0000-7000-8000-000000000001"); a.settings_are(&json!({ "dmPrivacy": "friends", "discover": true })); for s in std::iter::once(super::super::settings::Set::List).chain(super::super::settings::Set::NAMES.map(|n| n.0)) { a.act(Act::Set(s)); rest(&mut a); let cut: Vec<String> = a.spoken().into_iter().map(|s| s.words).filter(|t| (t.ends_with('…') || t.ends_with("...")) && !t.starts_with("รอ") && !t.starts_with("One")).collect(); assert!(cut.is_empty(), "{s:?} {lang} {w}: {cut:?}"); }
    } }
}
#[test] fn a_conversation_opens_over_its_list() {
    let mut a = open(sample(), 402.0, 874.0); a.act(Act::Tab(Place::Chats)); a.frame(); let h = a.hits.iter().find(|h| matches!(h.act, Act::Open(_))).map(|h| h.c).unwrap(); a.down(h[0], h[1]); a.up(); for _ in 0..60 { a.tick(0.02); a.frame(); }
    assert!(a.chat.is_some(), "{:?} {:?}", a.place, a.trail); assert!(a.deep() && a.can_back()); a.act(Act::Back); assert!(a.chat.is_none() && !a.can_back() && a.place == Place::Chats);
}
#[test] fn a_bar_can_be_pressed_while_the_feed_still_glides() {
    let mut a = open(sample(), 390.0, 844.0); a.fingers(true); rest(&mut a); a.frame(); let p = spot(&a, Act::Tab(Place::Chats)).expect("the bar");
    a.fling = Some((Pane::Feed, 900.0)); a.down(p[0], p[1]); a.up(); rest(&mut a); assert_eq!(a.place, Place::Chats);
    a.act(Act::Tab(Place::Feed)); rest(&mut a); a.frame(); a.fling = Some((Pane::Feed, 900.0)); a.down(200.0, 500.0); a.up(); rest(&mut a); assert_eq!((a.place, a.over.is_none()), (Place::Feed, true), "on the feed itself it only stops it");
}
#[test] fn the_clock_can_be_read_on_whatever_lies_under_it() {
    let mut a = open(sample(), 390.0, 844.0); a.fingers(true); a.resize(390.0, 844.0, 3.0, [47.0, 34.0]); rest(&mut a); a.frame(); assert!(a.top_is_dark(), "the feed by night"); a.manner("th", false); rest(&mut a); a.frame(); assert!(!a.top_is_dark(), "and by day");
    let k = (0..a.house.posts.len()).find(|k| a.house.find(&a.house.posts[*k].by).is_some_and(|i| a.dressy(i).is_some_and(|s| s.year.id() == "2007"))).expect("one of 2007"); a.act(Act::Post(k)); rest(&mut a); a.frame(); assert!(a.top_is_dark(), "black under it"); a.act(Act::Back); rest(&mut a); a.frame(); assert!(!a.top_is_dark());
}
