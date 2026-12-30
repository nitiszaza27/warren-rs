//! The words beside a key, for whoever is new: one at a time, when it is quiet, and never again when the thing was done.
use super::*;

const BOTH: [(f32, f32); 2] = [(1470.0, 849.0), (402.0, 874.0)];
/// Signed in for the first time, with nobody and nothing.
fn new((w, h): (f32, f32)) -> App {
    let mut a = inside(); a.advice = Default::default(); a.resize(w, h, 2.0, if w < 760.0 { [62.0, 34.0] } else { [0.0; 2] }); a.clock(MS, TZ); for r in a.house.rooms.iter_mut().skip(1) { r.bond = Bond::None; r.why = "x".into(); } a.house.passed.clear(); a.house.crews.clear(); for r in &mut a.house.rooms { r.talk.clear(); } a.house.rooms[0].era = Some(Wear::default()); a.house.own.hints.clear(); a.toast = None; a.act(Act::Tab(Place::Feed)); rest(&mut a); a.asks(); a.advice = Default::default(); a.hints_again(); a.notice = None; a
}
fn dressed(a: &mut App, on: bool) { a.house.rooms[0].era = Some(Wear { id: if on { "2007".into() } else { String::new() }, ..Wear::default() }); }
fn wait(a: &mut App, s: f32) { for _ in 0..(s * 30.0) as usize { a.tick(1.0 / 30.0); } a.frame(); }
fn heard(a: &mut App) -> String { a.frame(); a.spoken().into_iter().map(|s| s.words).collect::<Vec<_>>().join(" | ") }
const DRESS: &str = "แต่งห้องของคุณ เริ่มตรงนี้"; const LOOK: &str = "แวะดูห้องคนอื่น"; const FRIEND: &str = "ชวนเพื่อนมาดูห้องคุณ";
fn day(a: &mut App, n: i64) { a.clock(MS + n * 86_400_000, TZ); }

#[test] fn one_comes_when_it_is_quiet_and_goes_when_somebody_goes_on() {
    for size in BOTH {
        let mut a = new(size); assert!(!heard(&mut a).contains(DRESS), "{size:?}: not at once"); wait(&mut a, 4.0); let w = heard(&mut a); assert!(w.contains(DRESS) && !w.contains(LOOK) && !w.contains(FRIEND), "{size:?}: one, and only one: {w}");
        // everything else can be pressed as ever, and that is all it takes
        press(&mut a, Act::Tab(Place::Chats)); wait(&mut a, 1.0); assert!(!heard(&mut a).contains(DRESS)); wait(&mut a, 8.0); let w = heard(&mut a); assert!(![DRESS, LOOK, FRIEND].iter().any(|t| w.contains(t)), "{size:?}: nor is the next one there at once: {w}");
        wait(&mut a, 25.0); let w = heard(&mut a); assert!(!w.contains(DRESS) && w.contains(FRIEND), "{size:?}: what somebody went past today is not said twice today: {w}");
    }
}
#[test] fn it_is_a_way_to_do_it_and_then_it_is_gone_for_good() {
    for size in BOTH {
        let mut a = new(size); dressed(&mut a, true); wait(&mut a, 4.0); assert!(heard(&mut a).contains(LOOK), "{size:?}: what was done already is not spoken of");
        let k = a.spoken().into_iter().find(|s| s.words.contains(LOOK)).expect("its words"); tap(&mut a, k.at[0] + k.at[2] / 2.0, k.at[1] + k.at[3] / 2.0); assert_eq!(a.place, Place::Swipe, "{size:?}: the words are the key"); a.house.passed.insert("01a-x".into(), MS);
        for n in 0..6 { day(&mut a, n); a.act(Act::Tab(Place::Feed)); wait(&mut a, 30.0); assert!(!heard(&mut a).contains(LOOK), "{size:?}, day {n}"); }
    }
}
#[test] fn three_days_and_nobody_speaks_of_it_again() {
    let mut a = new(BOTH[1]); let mut seen = 0; for n in 0..12 { day(&mut a, n); a.act(Act::Tab(Place::Chats)); wait(&mut a, 0.5); a.act(Act::Tab(Place::Feed)); let mut there = false; for _ in 0..8 { a.net.ready = true; wait(&mut a, 15.0); there |= heard(&mut a).contains(DRESS); } seen += usize::from(there); } assert_eq!(seen, 3);
    // kept with everything else, and to be had again by whoever wants it
    let kept: House = serde_json::from_str(&serde_json::to_string(&a.house).expect("written")).expect("read"); assert_eq!(kept.own.hints.iter().find(|h| h.0 == "dress").map(|h| h.1), Some(3)); a.act(Act::HintsAgain); wait(&mut a, 10.0); assert!(heard(&mut a).contains(DRESS));
}
#[test] fn it_does_not_talk_over_anything() {
    let mut a = new(BOTH[1]); a.act(Act::Plus); wait(&mut a, 6.0); assert!(!heard(&mut a).contains(DRESS), "a sheet is open"); a.act(Act::Shut); wait(&mut a, 5.0); assert!(heard(&mut a).contains(DRESS)); a.act(Act::Plus); wait(&mut a, 1.0); assert!(!heard(&mut a).contains(DRESS));
    // the sample is there to look at, and whoever has all of it already hears nothing
    let mut a = mac(); wait(&mut a, 12.0); assert!(a.house.own.hints.is_empty()); let mut a = inside(); a.advice = Default::default(); a.clock(MS, TZ); a.toast = None; dressed(&mut a, true); a.house.passed.insert("01a-x".into(), MS); let v = who(&a, "01a-vex"); a.house.rooms[v].talk.push(Msg { me: true, text: "hi".into(), when: MS, ..Msg::default() }); a.act(Act::Tab(Place::Feed)); wait(&mut a, 40.0); assert!(a.house.own.hints.is_empty(), "{:?}", a.house.own.hints);
}
#[test] fn it_stays_inside_the_window_and_off_the_bar() {
    for (w, h) in [(1470.0, 849.0), (900.0, 640.0), (402.0, 874.0), (320.0, 568.0)] { let mut a = new((w, h)); for n in 0..3 { let dress = n > 0; dressed(&mut a, dress); if n > 1 { a.house.passed.insert("x".into(), MS); } a.house.own.hints.clear(); a.act(Act::HintsAgain); a.notice = None; wait(&mut a, 6.0); let t = [DRESS, LOOK, FRIEND][n]; let k = a.spoken().into_iter().find(|s| s.words.contains(t)).unwrap_or_else(|| panic!("{w}x{h}: {t}")); assert!(k.at[0] >= 4.0 && k.at[0] + k.at[2] <= w - 4.0 && k.at[1] >= 0.0 && k.at[1] + k.at[3] <= h, "{w}x{h}: {k:?}"); } }
}
#[test] fn nobody_is_sent_to_look_at_rooms_that_are_not_there() { let mut a = new(BOTH[1]); dressed(&mut a, true); for r in a.house.rooms.iter_mut().skip(1) { r.why.clear(); } wait(&mut a, 5.0); let w = heard(&mut a); assert!(!w.contains(LOOK) && w.contains(FRIEND), "{w} {:?} {:?}", a.advice, a.hint_next().map(|h| h.0)); }
#[test] fn whoever_has_never_been_here_is_not_asked_who_they_are() {
    let mut a = mac(); a.house.been = false; a.act(Act::Tab(Place::Feed)); rest(&mut a); assert!(heard(&mut a).contains("เริ่มเลย")); a.act(Act::Door); rest(&mut a); assert!(matches!(a.over, Some(super::super::over::Over::Desk(super::super::account::Desk::Try)))); let mut a = mac(); a.act(Act::Door); rest(&mut a); assert!(matches!(a.over, Some(super::super::over::Over::Desk(super::super::account::Desk::In)))); let mut a = inside(); a.house.been = false; a.leave(); assert!(a.house.been);
}
/// What the door says of how long a room without an email stays is what the server does.
#[test] fn the_days_a_room_waits_are_the_servers() { let l = std::fs::read_to_string("../../shared/limits.ts").expect("the limits"); let n = l.split("guestTtlDays: ").nth(1).and_then(|t| t.split(',').next()).expect("how long"); let mut a = mac(); a.house.been = false; a.act(Act::Door); rest(&mut a); assert!(heard(&mut a).contains(&format!("ไม่ได้เข้ามา {n} วัน"))); }
#[test] fn whoever_is_looked_for_by_name_can_say_what_theirs_is() {
    for s in BOTH { let mut a = new(s); a.house.rooms[0].handle = "nat_1".into(); for r in a.house.rooms.iter_mut().skip(1) { r.why.clear(); } a.act(Act::Tab(Place::People)); rest(&mut a); let w = heard(&mut a); assert!(w.contains("คัดลอกชื่อผู้ใช้"), "{s:?} {w}"); a.asks(); a.act(Act::Desk(account::Do::Handle)); assert!(a.asks().contains(&Ask::Copy { text: "@nat_1".into() })); }
}
/// Whoever has nobody here yet does not stand in four empty places: where one can walk in and talk is shown there, and once they are in one, that one.
#[test] fn whoever_has_nobody_here_is_shown_where_somebody_is() {
    let door = |id: &str, name: &str, join: &str, here: u32| { let mut c = super::crews_by_hand::crew(json!([]), false); c["id"] = json!(id); c["name"] = json!(name); c["handle"] = json!(id); c["me"] = Value::Null; c["join"] = json!(join); c["here"] = json!(here); c["listed"] = json!(true); c };
    for size in BOTH {
        let mut a = new(size); dressed(&mut a, true); for r in a.house.rooms.iter_mut().skip(1) { r.why.clear(); } a.den.known = true; a.den.found = None; a.den.greeted = false; a.asks(); a.act(Act::Tab(Place::Chats)); a.chat = None; wait(&mut a, 0.2); let c = calls(&a.asks()); let q = c.iter().find(|c| c.2.starts_with("/api/crews/find")).unwrap_or_else(|| panic!("{size:?}: {c:?}")); a.answer(q.0, 200, &json!({ "crews": [door("cr-7", "ขอเข้าก่อน", "ask", 9), door("cr-8", "ไม่มีใครอยู่", "open", 0), door("cr-9", "ยังไม่นอน", "open", 3)] }).to_string());
        for p in [Place::Feed, Place::People, Place::Chats, Place::Swipe] { a.act(Act::Tab(p)); a.chat = None; rest(&mut a); let mut w = heard(&mut a); for _ in 0..8 { a.slide(if p == Place::Feed { Pane::Feed } else { Pane::People }, [0.0, -80.0]); w += &heard(&mut a); } assert!(w.contains("ยังไม่นอน") && w.contains("เข้าไปคุยได้เลย"), "{size:?} {p:?}: {w}"); assert!(!w.contains("ขอเข้าก่อน"), "{size:?} {p:?}: only where nobody has to be asked"); }
        a.act(Act::Tab(Place::Feed)); wait(&mut a, 0.2); assert!(!calls(&a.asks()).iter().any(|c| c.2.starts_with("/api/crews/find")), "asked for once");
        // in one of them: that one, and no other
        let k = a.house.crews.iter().position(|c| c.id == "cr-9").expect("it"); a.house.crews[k].me = Some(Default::default()); a.act(Act::Tab(Place::Chats)); a.chat = None; rest(&mut a); let w = heard(&mut a); assert!(w.contains("แก๊งของคุณ") && !w.contains("เข้าไปคุยได้เลย"), "{size:?}: {w}");
        // and with a friend the places are theirs
        a.house.rooms[1].bond = Bond::Friend; assert!(a.open_doors(2).0.is_empty());
    }
}
#[test] fn to_say_something_asks_nobody_to_be_a_friend_and_takes_nothing_back() {
    use super::super::play::Deed; for (bond, says) in [(Bond::Asked, "ส่งคำขอไปแล้ว"), (Bond::None, "เป็นเพื่อนกันก่อน")] { let mut a = new(BOTH[1]); let i = 1; a.house.rooms[i].era = Some(Wear { id: "2011".into(), ..Wear::default() }); a.house.rooms[i].bond = bond; a.show(Place::Page(i)); rest(&mut a); a.asks(); a.act(Act::Do(Deed::Talk)); assert_eq!(a.house.rooms[i].bond, bond); assert!(a.notice.as_ref().is_some_and(|n| n.0.contains(says)), "{:?}", a.notice); assert!(!calls(&a.asks()).iter().any(|c| c.2.contains("relationships"))); }
}
/// Said to be moving, a window is painted 60 times a second in a browser and 120 on a phone: the first screen was for ever, because the page on it is alive.
#[test] fn nobody_does_anything_and_no_place_is_in_a_hurry() {
    for size in BOTH { for place in [Place::Feed, Place::Chats, Place::Page(0), Place::Page(2), Place::Crews] { for hints in [true, false] {
        let mut a = inside(); a.resize(size.0, size.1, 2.0, if size.0 < 760.0 { [62.0, 34.0] } else { [0.0; 2] }); a.clock(MS, TZ); if hints { a.house.own.hints.clear(); a.advice = Default::default(); a.hints_again(); } a.notice = None; a.toast = None; a.act(Act::Tab(place));
        // (long enough for one of the words beside a key to come and to go)
        for _ in 0..25 * 30 { a.tick(1.0 / 30.0); a.frame(); } let mut on = 0; for _ in 0..15 * 30 { on += u32::from(a.tick(1.0 / 30.0)); a.frame(); }
        assert!(on < 15, "{size:?} {place:?}, hints {hints}: {on} of 450");
    } } }
}
/// Somebody dressed their page while one was talking to somebody else: until that page was looked at, the window was never at rest again.
#[test] fn a_page_that_changes_where_nobody_looks_keeps_no_window_awake() {
    for size in BOTH {
        let mut a = inside(); a.resize(size.0, size.1, 2.0, if size.0 < 760.0 { [62.0, 34.0] } else { [0.0; 2] }); a.clock(MS, TZ); a.toast = None; a.act(Act::Open(To::One(1))); let shown = |a: &mut App, s: f32| for _ in 0..(s * 30.0) as usize { a.tick(1.0 / 30.0); a.frame(); }; shown(&mut a, 40.0);
        let was = a.house.rooms[2].era.clone().unwrap_or_default(); a.softly(2, was); assert!(a.tick(1.0 / 30.0), "{size:?}: it is on its way"); a.frame(); shown(&mut a, 1.0); assert!(!a.tick(1.0 / 30.0), "{size:?}: and there, seen or not");
    }
}
