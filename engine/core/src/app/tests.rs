//! Uses the app the way a hand would: touches in, what changed out. No graphics card needed. What is to be pressed is looked
//! up by what it does, so moving a button breaks nothing here, and a button that cannot be reached breaks everything.
#[path = "tests_play.rs"] mod play_tests; #[path = "tests_lamp.rs"] mod lamp_tests; #[path = "tests_worn.rs"] mod worn;
use super::*;
use crate::{board::{self, Board}, text::only_emoji};
use serde_json::{Value, json};

const MS: i64 = 1_798_000_000_000; const TZ: i32 = 420;
const SMALL: [&str; 7] = ["inter-400", "inter-700", "thai-400", "thai-700", "arimo-400", "sarabun", "greatvibes"];
fn sample() -> House { serde_json::from_str(include_str!("../../../house.json")).expect("the sample house reads") }
fn open(mut house: House, w: f32, h: f32) -> App { /* (somebody was here before: tests_hint.rs has whoever was not) */ house.been = true;
    let mut a = App::new(house); a.around_in = true; for f in SMALL { a.kit().ty.add(f, std::fs::read(format!("../fonts/{f}.ttf")).expect("fonts/get.sh has run")); }
    a.manner("th", true); a.resize(w, h, 1.0, [0.0; 2]); a.clock(MS, TZ); rest(&mut a); a
}
fn mac() -> App { open(sample(), 1470.0, 849.0) }
fn phone() -> App { open(sample(), 390.0, 844.0) }
fn rest(a: &mut App) { for _ in 0..90 { a.tick(1.0 / 60.0); } a.frame(); }
/// The real shell: a field that is asked to focus says it is being typed in, one that loses it says so too.
fn shell(a: &mut App) -> Vec<Ask> { let asks = a.asks(); for x in &asks { match x { Ask::Focus => a.is_typing(true), Ask::Blur => a.is_typing(false), _ => {} } } a.tick(0.01); a.frame(); a.asks.extend(asks.iter().filter(|x| matches!(x, Ask::Call { path, .. } if path.starts_with("/api/me/page") || path.starts_with("/api/me/sides"))).cloned()); asks } // (what was asked about your page waits for whoever plays the server)
fn tap(a: &mut App, x: f32, y: f32) -> Vec<Ask> { a.down(x, y); a.up(); a.frame(); let asks = shell(a); rest(a); asks }
fn drag(a: &mut App, from: [f32; 2], to: [f32; 2]) { a.down(from[0], from[1]); for i in 1..=20 { let f = i as f32 / 20.0; a.moved(from[0] + (to[0] - from[0]) * f, from[1] + (to[1] - from[1]) * f); a.tick(1.0 / 60.0); } a.up(); rest(a); }
/// Where something can be pressed: a point on it, in the window, that nothing else covers.
fn spot(a: &App, act: Act) -> Option<[f32; 2]> {
    let (w, h) = (a.w, a.top + a.h + a.foot);
    a.hits.iter().rev().filter(|k| k.act == act).find_map(|k| [[0.0, 0.0], [-0.7, 0.0], [0.7, 0.0], [0.0, -0.7], [0.0, 0.7]].into_iter().map(|d| [k.c[0] + d[0] * k.half[0], k.c[1] + d[1] * k.half[1]]).find(|p| p[0] > 0.0 && p[1] > 0.0 && p[0] < w && p[1] < h && a.hit(*p) == act))
}
/// Presses what does this, scrolling down to it first when it is further along, as anybody would. (What a talk could wear lies in a row: that goes sideways)
fn press(a: &mut App, act: Act) -> Vec<Ask> { a.frame(); for n in 0..60 { if spot(a, act).is_some() { break; } let row = a.hits.iter().rev().find(|k| matches!(act, Act::Dye(..)) && k.act == Act::Pane(Pane::Dyes) || matches!(act, Act::Era(_)) && k.act == Act::Pane(Pane::Kit(0))).map(|k| k.c); /* (it opens at the one that is worn: what comes before that lies the other way) */ if let Some([x, y]) = row { a.wheel(x, y, if n < 34 { -90.0 } else { 120.0 }, 0.0, 0); } else { /* (a list at the side is narrow, and a sheet lies in the middle) */ a.wheel(a.w * [0.3, 0.1, 0.5][n % 3], a.top + a.h * 0.6, 0.0, -90.0, 0); } a.frame(); } let p = spot(a, act).unwrap_or_else(|| panic!("nothing to press for {act:?} at {:?}", a.place)); tap(a, p[0], p[1]) }
fn who(a: &App, id: &str) -> usize { a.house.find(id).unwrap_or_else(|| panic!("no {id}")) }
fn one(a: &App, id: &str) -> To { To::One(who(a, id)) }
fn go(a: &mut App, id: &str) { a.enter(id); shell(a); rest(a); a.boards(); }

// ---- the places
#[test] fn the_app_opens_on_the_feed_and_every_place_is_one_press_away() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0), (760.0, 640.0), (320.0, 568.0), (2560.0, 1400.0)] {
        let mut a = open(sample(), w, h); assert_eq!(a.place, Place::Feed); assert!(a.films().is_empty() && a.boards().is_empty(), "no page is painted under it");
        for to in [Place::Swipe, Place::Crews, Place::Chats, Place::People, Place::Feed] { press(&mut a, Act::Tab(to)); assert_eq!(a.place, to, "{w}x{h}"); for t in ways::ROOTS { assert!(spot(&a, Act::Tab(t)).is_some(), "{t:?} from {to:?} at {w}x{h}"); } }
    }
}
#[test] fn back_goes_where_you_came_from() {
    let mut a = mac(); assert!(spot(&a, Act::Back).is_none(), "there is nothing behind the first place"); let k = who(&a, "kittie");
    press(&mut a, Act::Tab(Place::People)); assert!(spot(&a, Act::Back).is_none(), "nor behind any of the five"); press(&mut a, Act::Card(k)); assert_eq!(a.place, Place::Page(k)); press(&mut a, Act::Back); assert_eq!(a.place, Place::People); assert!(spot(&a, Act::Back).is_none());
    // from one page to the next and to a conversation, and each once on the way back
    let mut a = phone(); let (y, m) = (who(&a, "yuki"), who(&a, "max")); press(&mut a, Act::Tab(Place::People)); a.act(Act::Card(k)); rest(&mut a); a.act(Act::Card(y)); rest(&mut a); a.act(Act::Open(To::One(y))); rest(&mut a); assert_eq!(a.trail.len(), 3);
    // the page they came from is gone back to, not put on top again
    a.act(Act::Card(y)); rest(&mut a); assert_eq!((a.place, a.trail.len()), (Place::Page(y), 2)); a.act(Act::Open(To::One(y))); a.act(Act::Open(To::One(m))); rest(&mut a); assert_eq!(a.trail.len(), 3, "from one conversation to the other there is one list behind both");
    for to in [Place::Page(y), Place::Page(k), Place::People] { press(&mut a, Act::Back); assert_eq!(a.place, to); } assert!(spot(&a, Act::Back).is_none()); assert!(a.trail.is_empty());
    // choosing one of the five starts there anew, and pressing the one you are in comes back to it
    a.act(Act::Card(k)); rest(&mut a); a.act(Act::Tab(Place::Chats)); rest(&mut a); assert!(!a.can_back()); a.act(Act::Open(To::One(m))); a.act(Act::Card(m)); a.act(Act::Tab(Place::Chats)); assert_eq!((a.place, a.chat, a.can_back()), (Place::Chats, None, false));
}
#[test] fn every_place_draws_in_every_window() {
    for (w, h) in [(200.0, 200.0), (320.0, 568.0), (390.0, 844.0), (759.0, 700.0), (760.0, 640.0), (1024.0, 768.0), (1200.0, 760.0), (2560.0, 1300.0)] {
        let mut a = open(sample(), w, h);
        for k in ["1", "2", "down", "3", "4", "find", "escape", "new", "escape", "back"] { a.key(k); shell(&mut a); rest(&mut a); assert!(!a.frame().is_empty(), "{w}x{h}"); assert!(w < 320.0 || a.field().is_none_or(|f| f.x >= -1.0 && f.w > 8.0 && f.x + f.w <= a.w + 1.0), "{w}x{h} {k} {:?}", a.field()); }
        for act in [Act::Plus, Act::Door, Act::NewStory, Act::NewPost, Act::NewChat, Act::Post(0), Act::Story(1)] { a.act(act); shell(&mut a); rest(&mut a); a.act(Act::Shut); rest(&mut a); }
        for i in 0..a.house.rooms.len().min(6) { a.show(Place::Page(i)); rest(&mut a); a.frame(); }
    }
}

// ---- talking
#[test] fn chats_are_a_place_of_their_own() {
    let mut a = mac(); press(&mut a, Act::Tab(Place::Chats)); assert!(a.chat.is_some(), "a wide window shows the latest one beside the list"); assert_eq!(a.field().map(|f| f.id), Some("talk".into()));
    let to = one(&a, "earn"); press(&mut a, Act::Open(to)); assert_eq!(a.chat, Some(to)); let n = a.house.talk(to).len();
    a.typed("สวัสดี", false); assert_eq!(a.house.talk(to).len(), n); a.typed("สวัสดี", true); a.frame(); assert_eq!(a.field().map(|f| f.text), Some(String::new())); a.typed("   ", true);
    let t = a.house.talk(to); assert_eq!(t.len(), n + 1, "sent once, and nothing is not sent"); assert!(t[n].me && t[n].text == "สวัสดี" && t[n].when >= MS); assert_eq!(a.talks()[0], to, "whoever was talked with last comes first"); assert_eq!(a.place, Place::Chats);
}
#[test] fn on_a_phone_a_chat_opens_over_the_list_and_back_leaves_it() {
    let mut a = phone(); press(&mut a, Act::Tab(Place::Chats)); assert!(a.chat.is_none() && a.field().is_none()); let to = one(&a, "yuki");
    press(&mut a, Act::Open(to)); assert_eq!(a.chat, Some(to)); assert_eq!(a.house.unread(to), 0); assert!(a.field().is_some()); a.keyboard(336.0); rest(&mut a); let f = a.field().expect("field"); assert!(f.y + f.h <= 844.0 - 336.0, "above the keyboard {f:?}"); a.keyboard(0.0);
    press(&mut a, Act::Back); assert_eq!((a.place, a.chat), (Place::Chats, None));
}
#[test] fn from_anywhere_one_press_opens_a_small_window_to_talk_in() {
    let mut a = mac(); press(&mut a, Act::Tab(Place::People)); let to = one(&a, "kittie"); press(&mut a, Act::Pop(to)); assert_eq!((a.pop, a.place), (Some(to), Place::People), "you stay where you were");
    assert_eq!(a.field().map(|f| f.id), Some("pop".into())); let n = a.house.talk(to).len(); a.typed("อยู่มั้ย", true); assert_eq!(a.house.talk(to).len(), n + 1);
    press(&mut a, Act::Tab(Place::Feed)); assert_eq!(a.pop, Some(to), "it comes along"); press(&mut a, Act::PopShut); rest(&mut a); assert!(spot(&a, Act::PopShut).is_none());
    let mut a = phone(); press(&mut a, Act::Tab(Place::People)); press(&mut a, Act::Pop(to)); assert_eq!((a.place, a.chat, a.pop), (Place::Chats, Some(to), None), "a phone has no room for a window in a window");
}
#[test] fn words_that_arrive_are_counted_shown_and_read() {
    let mut a = mac(); let to = one(&a, "raven"); a.asks(); a.said("raven", "มาเร็ว".into(), None); assert_eq!(a.house.unread(to), 1); rest(&mut a); assert!(a.toast.is_some());
    press(&mut a, Act::Tab(Place::Chats)); let asks = press(&mut a, Act::Open(to)); assert_eq!(a.house.unread(to), 0); assert!(!asks.iter().chain(&a.asks()).any(|x| matches!(x, Ask::Badge { .. })), "nobody wrote to you: these are the sample's");
    a.said("raven", "อีกอัน".into(), None); assert_eq!(a.house.unread(to), 0, "it is being looked at"); a.front(false); a.asks(); a.said("raven", "ไปไหน".into(), None); rest(&mut a); assert_eq!(a.house.unread(to), 1); assert!(a.asks().iter().any(|x| matches!(x, Ask::Ring { text, .. } if text == "ไปไหน")), "and not while the window is behind others"); a.front(true); rest(&mut a); assert_eq!(a.house.unread(to), 0);
}
#[test] fn somebodys_words_lie_over_two_screens_once_and_do_not_slide_with_either() {
    let mut a = phone(); a.fingers(true); a.still(false); a.act(Act::Tab(Place::People)); rest(&mut a); a.said("raven", "มาเร็ว".into(), None); for _ in 0..30 { a.tick(1.0 / 60.0); }
    let cards = |v: &[Scene]| -> Vec<[f32; 2]> { v.iter().flat_map(|s| s.items.iter().filter(|i| i.quad.a[0] == 11.0 && i.quad.b[..2] == [174.0, 31.0]).map(|i| [s.at[0] + i.quad.a[1], s.at[1] + i.quad.a[2]])).collect() };
    let was = cards(&a.frame()); assert!(!was.is_empty(), "it is there"); let i = a.house.rooms.iter().position(|r| r.id.contains("luna")).unwrap_or(1);
    a.step_into(Act::Card(i)); for _ in 0..4 { a.tick(1.0 / 60.0); } let v = a.frame(); assert!(a.slides().is_some(), "one screen slides over the other"); assert_eq!(cards(&v), was, "one card, where it was");
}
#[test] fn a_message_is_answered_marked_and_taken_back() {
    let mut a = mac(); let to = one(&a, "kittie"); press(&mut a, Act::Tab(Place::Chats)); press(&mut a, Act::Open(to)); a.said("kittie", "ไปมั้ย".into(), None); rest(&mut a); let k = a.house.talk(to).len() - 1;
    let r = a.rows.iter().find(|r| r.0 == to && r.1 == k).expect("it is on the window").2; a.points(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0); rest(&mut a); press(&mut a, Act::Reply(to, k)); assert!(a.re.contains_key(&to)); a.typed("ไป!!", true); let m = a.house.talk(to).last().cloned().expect("said"); assert_eq!(m.re.map(|q| q.text), Some("ไปมั้ย".into())); assert!(!a.re.contains_key(&to), "one answer");
    a.act(Act::React(to, k, 0)); assert_eq!(a.house.talk(to)[k].marks.iter().map(|m| (m.n, m.me)).collect::<Vec<_>>(), [(1, true)]); a.act(Act::React(to, k, 0)); assert!(a.house.talk(to)[k].marks.is_empty(), "twice is taking it back");
    // taken back: asked first, and it is the one that was meant, whoever came or went meanwhile
    let mine = a.house.talk(to)[k + 1].id.clone(); let gone = Act::Desk(account::Do::Open(account::Desk::Sure(account::Last::Delete(account::About::Said(to, k + 1))))); a.act(Act::Menu(to, k + 1)); rest(&mut a); press(&mut a, gone); rest(&mut a); assert_eq!(a.house.talk(to).len(), k + 2, "it is asked first"); a.key("escape"); rest(&mut a); assert_eq!(a.house.talk(to).len(), k + 2, "and may be left");
    a.act(gone); rest(&mut a); a.act(Act::Unsay(to, k)); press(&mut a, Act::Desk(account::Do::Send)); assert!(a.house.talk(to).iter().all(|m| m.id != mine)); assert_eq!(a.house.talk(to).len(), k);
}
#[test] fn a_new_chat_is_with_one_or_with_many() {
    let mut a = mac(); a.key("new"); shell(&mut a); rest(&mut a); let (k, r) = (who(&a, "kittie"), who(&a, "raven")); press(&mut a, Act::Choose(k)); press(&mut a, Act::Start); assert_eq!((a.place, a.chat), (Place::Chats, Some(To::One(k))));
    let n = a.house.groups.len(); a.key("new"); shell(&mut a); rest(&mut a); press(&mut a, Act::Choose(k)); press(&mut a, Act::Choose(r)); press(&mut a, Act::Start); assert_eq!(a.house.groups.len(), n + 1); assert_eq!(a.chat, Some(To::Many(n))); a.typed("ตั้งกลุ่มแล้ว", true); assert_eq!(a.house.groups[n].talk.len(), 1);
}
#[test] fn a_link_somebody_sent_opens() { let mut a = mac(); let to = one(&a, "max"); a.said("max", "ดูนี่ https://example.com/a?b=1, แล้วบอก".into(), None); press(&mut a, Act::Tab(Place::Chats)); press(&mut a, Act::Open(to)); let k = a.house.talk(to).len() - 1; let asks = press(&mut a, Act::Link(to, k)); assert!(asks.contains(&Ask::Open { url: "https://example.com/a?b=1".into() }), "{asks:?}"); }
#[test] fn a_long_talk_scrolls_and_saying_something_goes_back_to_the_newest() {
    let mut a = mac(); let to = one(&a, "earn"); for i in 0..80 { a.said("earn", format!("line {i}"), None); } press(&mut a, Act::Tab(Place::Chats)); press(&mut a, Act::Open(to)); let first = |a: &App| a.rows.iter().filter(|r| r.0 == to).map(|r| r.1).min().unwrap_or(0); let was = first(&a);
    let r = a.rows.iter().find(|r| r.0 == to).expect("a row").2; for _ in 0..200 { a.wheel(r[0] + 5.0, 400.0, 0.0, 300.0, 0); a.frame(); } assert!(first(&a) <= 1 && was > 20); a.typed("กลับมาล่างสุด", true); rest(&mut a); assert!(first(&a) > 20);
}

// ---- what a conversation wears (suit.rs)
fn talking(id: &str) -> (App, To) { let mut a = mac(); let to = one(&a, id); press(&mut a, Act::Tab(Place::Chats)); press(&mut a, Act::Open(to)); (a, to) }
fn dyed(a: &App, to: To) -> Vec<String> { a.house.talk(to).iter().filter(|m| m.note && m.text.starts_with("คุณเปลี่ยนธีมแชทเป็น")).map(|m| m.text.clone()).collect() }
#[test] fn a_conversation_is_given_another_look_and_says_so_once() {
    let (mut a, to) = talking("kittie"); let order = a.talks(); assert!(a.talk_suit(to).is_some(), "it wears their page before anything is chosen"); press(&mut a, Act::Looks); assert!(a.dyeing);
    assert!(press(&mut a, Act::Dye(to, look("2009"))).contains(&Ask::Save)); assert_eq!(a.house.rooms[who(&a, "kittie")].look, "2009"); assert_eq!(dyed(&a, to), ["คุณเปลี่ยนธีมแชทเป็น 2009 gyaru"]); assert!(a.dyeing && a.typing, "the next one can be tried, and words go on being typed");
    press(&mut a, Act::Dye(to, look("2014"))); press(&mut a, Act::Dye(to, look("2014"))); assert_eq!(dyed(&a, to), ["คุณเปลี่ยนธีมแชทเป็น 2014 grunge"], "trying several is one change"); assert_eq!(a.talks(), order, "nothing was said");
    a.typed("สวยมั้ย", true); rest(&mut a); assert!(!a.dyeing, "and talking goes on"); press(&mut a, Act::Looks); press(&mut a, Act::Dye(to, look("plain"))); assert_eq!(dyed(&a, to).len(), 2); assert!(a.talk_suit(to).is_none());
    a.key("escape"); rest(&mut a); assert!(!a.dyeing); assert_eq!(a.place, Place::Chats, "escape closes only that"); press(&mut a, Act::Looks); let other = one(&a, "earn"); press(&mut a, Act::Open(other)); assert!(!a.dyeing); assert!(dyed(&a, other).is_empty());
}
#[test] fn a_look_is_chosen_in_a_group_in_the_small_window_and_on_a_phone() {
    let mut a = mac(); press(&mut a, Act::Tab(Place::Chats)); let g = To::Many(0); press(&mut a, Act::Open(g)); assert!(a.talk_suit(g).is_none(), "a group has no page of its own"); press(&mut a, Act::Looks); assert!(spot(&a, Act::Dye(g, 0)).is_none(), "plain is there once"); press(&mut a, Act::Dye(g, look("2007"))); assert_eq!(a.house.groups[0].look, "2007"); assert!(a.talk_suit(g).is_some());
    let mut a = mac(); press(&mut a, Act::Tab(Place::People)); let to = one(&a, "kittie"); press(&mut a, Act::Pop(to)); press(&mut a, Act::Looks); press(&mut a, Act::Dye(to, 1)); assert_eq!(a.house.rooms[who(&a, "kittie")].look, "@me"); press(&mut a, Act::PopShut); assert!(!a.dyeing);
    let mut a = phone(); press(&mut a, Act::Tab(Place::Chats)); press(&mut a, Act::Open(to)); press(&mut a, Act::Looks); let r = a.hits.iter().rev().find(|h| h.act == Act::Pane(Pane::Dyes)).expect("the looks").c; drag(&mut a, [r[0] + 100.0, r[1]], [r[0] - 170.0, r[1]]); drag(&mut a, [r[0] + 100.0, r[1]], [r[0] - 170.0, r[1]]); drag(&mut a, [r[0] + 100.0, r[1]], [r[0] - 170.0, r[1]]); press(&mut a, Act::Dye(to, look("plain"))); assert_eq!(a.house.rooms[who(&a, "kittie")].look, "plain"); press(&mut a, Act::Back); assert!(!a.dyeing);
}
#[test] fn in_every_look_a_message_is_as_high_as_it_was_measured() {
    let (mut a, to) = talking("kittie"); let long = "พิมพ์ยาวๆ ให้ตัดบรรทัด and then some more of it キティ ".repeat(4); let when = a.now();
    let said = [Msg { text: long.clone(), ..Msg::default() }, Msg { photo: Some("era/bffs.jpg".into()), ..Msg::default() }, Msg { photo: Some("era/parfait.jpg".into()), text: "ร้านนี้".into(), me: true, ..Msg::default() }, Msg { text: "😭😭".into(), ..Msg::default() }, Msg { text: "ok".into(), card: Some(Card { kind: "story".into(), photo: Some("era/t_closet.jpg".into()), ..Card::default() }), me: true, ..Msg::default() }, Msg { text: "ดูนี่".into(), card: Some(Card { kind: "post".into(), text: "ไม่มีรูป".into(), ..Card::default() }), ..Msg::default() }, Msg { text: long, re: Some(Quote { id: "x".into(), who: "kittie".into(), text: "ไปมั้ย".into(), gone: false }), marks: vec![Mark { e: "🔥".into(), n: 2, me: true }], me: true, state: State::Failed, ..Msg::default() }];
    let from = a.house.talk(to).len(); for _ in 0..4 { for (n, m) in said.iter().enumerate() { a.house.talk_mut(to).push(Msg { id: format!("t{n}"), when, ..m.clone() }); } }
    for look in suit::LOOKS.iter().copied() {
        let i = who(&a, "kittie"); a.house.rooms[i].look = look.into(); let s = a.talk_suit(to);
        a.pen(|a, pen| for small in [false, true] { for k in from..from + said.len() {
            let m = a.house.talk(to)[k].clone(); let (rh, b) = a.within(s.as_ref(), |a| a.row(pen, to, s.as_ref(), k, [100.0, if small { 316.0 } else { 700.0 }], 2000.0, small)); let b = b.expect("it can be seen"); let under = if m.marks.is_empty() { 0.0 } else { 21.0 } + if m.state == State::Failed { 20.0 } else { 0.0 };
            assert!((b[1] + b[3] + under - 2000.0).abs() < 1.1, "{look:?} {k}: ends at {} of 2000", b[1] + b[3] + under); assert!(b[1] >= 2000.0 - rh - 0.6 && b[0] >= 99.0, "{look:?} {k}");
            let far = std::mem::replace(&mut pen.clip, [0.0, 0.0, 1.0, 1.0]); assert_eq!(a.within(s.as_ref(), |a| a.row(pen, to, s.as_ref(), k, [100.0, if small { 316.0 } else { 700.0 }], 2000.0, small)).0, rh, "{look:?} {k}: out of sight it is as high"); pen.clip = far;
        } });
        // scrolled to its beginning, the first thing said lies under the header, and the end stays where it was found
        a.rolls.remove(&Pane::Talk(to)); a.frame(); for _ in 0..60 { a.wheel(700.0, 400.0, 0.0, 400.0, 0); a.frame(); } let end = a.rolls[&Pane::Talk(to)]; assert_eq!(end[0], end[1], "{look:?}"); let top = a.rows.iter().filter(|r| r.0 == to).map(|r| r.2[1]).fold(f32::MAX, f32::min); assert!((top - (a.top + 58.0 + 14.0)).abs() < 1.0, "{look:?}: {top}");
        for _ in 0..3 { a.wheel(700.0, 400.0, 0.0, -30.0, 0); a.frame(); assert!((a.rolls[&Pane::Talk(to)][1] - end[1]).abs() < 0.01, "{look:?}"); }
    }
}
#[test] fn whoever_wants_none_of_it_gets_the_plain_chat() {
    let worn = |a: &mut App| a.frame().iter().flat_map(|s| &s.items).filter(|i| i.quad.a[0] == 12.0 || i.quad.a[0] == 18.0).count(); let (mut a, to) = talking("kittie"); assert!(worn(&mut a) > 0); a.house.quiet = 2; rest(&mut a);
    assert!(a.talk_suit(to).is_none()); assert_eq!(worn(&mut a), 0, "no banner, no wall"); assert!(spot(&a, Act::Looks).is_none(), "and nothing to choose"); let n = a.house.talk(to).len(); a.typed("ยังคุยได้", true); assert_eq!(a.house.talk(to).len(), n + 1);
}

// ---- the feed, stories, people
#[test] fn a_post_is_liked_opened_and_answered() {
    let mut a = mac(); let k = a.house.posts.iter().position(|p| p.by == "kittie").expect("the first post"); let (n, was) = (a.house.posts[k].likes, a.house.posts[k].liked); press(&mut a, Act::Like(k)); assert_eq!(a.house.posts[k].liked, !was); assert_ne!(a.house.posts[k].likes, n);
    press(&mut a, Act::Post(k)); assert!(a.over.is_some()); let said = a.house.posts[k].notes.len(); press(&mut a, Act::Type("note")); a.typed("สวยมาก", true); assert_eq!(a.house.posts[k].notes.len(), said + 1); press(&mut a, Act::Shut); assert!(a.over.is_none());
}
#[test] fn stories_go_by_themselves_and_an_answer_lands_in_the_chat() {
    let mut a = mac(); let k = who(&a, "kittie"); let to = To::One(k); press(&mut a, Act::Story(k)); assert!(a.stories_of(k).iter().any(|s| a.house.stories[*s].seen)); let n = a.house.talk(to).len(); press(&mut a, Act::Quick(0)); assert_eq!(a.house.talk(to).len(), n + 1); assert!(a.house.talk(to)[n].card.as_ref().is_some_and(|c| c.kind == "story"), "with the story it is about");
    for _ in 0..60 * 200 { a.tick(1.0 / 60.0); if a.over.is_none() { break; } if a.time as u32 % 7 == 0 { a.frame(); } } assert!(a.over.is_none(), "after the last one it is over"); assert_eq!(a.place, Place::Feed);
}
#[test] fn a_story_and_a_post_are_made() {
    // (signed in: without an account it asks to join first, see tests_made.rs)
    let mut a = first_screen::in_line(); let me = a.house.rooms[0].id.clone(); a.act(Act::Tab(Place::Feed)); rest(&mut a); press(&mut a, Act::NewStory); let n = a.house.stories.len(); a.typed("คืนนี้ว่าง", false); press(&mut a, Act::Publish); assert_eq!(a.house.stories.len(), n + 1); assert!(!a.stories_of(0).is_empty()); assert!(a.over.is_none());
    let n = a.house.posts.len(); a.add_photo("my-1"); rest(&mut a); a.add_photo("my-2"); rest(&mut a); a.typed("สองรูป", false); press(&mut a, Act::Publish); assert_eq!(a.house.posts.len(), n + 1); let p = a.house.posts.iter().max_by_key(|p| p.when).expect("a post"); assert_eq!((p.by.as_str(), p.photos.len(), p.text.as_str()), (me.as_str(), 2, "สองรูป"));
}
#[test] fn swiping_goes_through_people_and_strangers_are_among_them() {
    let mut a = mac(); press(&mut a, Act::Tab(Place::Swipe)); let first = a.cur(); assert!(first != 0); assert!(a.deck.iter().any(|i| a.house.rooms[*i].bond == Bond::None)); let c = [500.0, 420.0];
    a.key("down"); rest(&mut a); let second = a.cur(); assert_ne!(first, second); a.key("up"); rest(&mut a); assert_eq!(a.cur(), first); press(&mut a, Act::Turn(1)); assert_eq!(a.cur(), second);
    for _ in 0..4 { a.wheel(c[0], c[1], 0.0, -60.0, 0); a.tick(1.0 / 60.0); } a.wheel(c[0], c[1], 0.0, 0.0, 2); rest(&mut a); assert_eq!(a.deck.iter().position(|i| *i == a.cur()), Some(2), "one flick, one person");
    let mut a = phone(); press(&mut a, Act::Tab(Place::Swipe)); let first = a.cur(); drag(&mut a, [200.0, 600.0], [200.0, 300.0]); assert_ne!(a.cur(), first); drag(&mut a, [200.0, 500.0], [200.0, 512.0]); drag(&mut a, [200.0, 300.0], [200.0, 640.0]); assert_eq!(a.cur(), first);
}
#[test] fn strangers_become_friends_step_by_step() {
    let mut a = mac(); let (b, t) = (who(&a, "bam"), who(&a, "tong")); press(&mut a, Act::Tab(Place::People)); assert!(!a.talks().contains(&To::One(b))); press(&mut a, Act::Add(b)); assert_eq!(a.house.rooms[b].bond, Bond::Asked); press(&mut a, Act::Refuse(b)); assert_eq!(a.house.rooms[b].bond, Bond::None);
    press(&mut a, Act::Accept(t)); assert_eq!(a.house.rooms[t].bond, Bond::Friend); press(&mut a, Act::Tab(Place::People)); a.typed("", false); assert!(a.found().contains(&t));
}
#[test] fn somebody_is_found_by_their_name() {
    let mut a = mac(); a.key("find"); shell(&mut a); rest(&mut a); assert_eq!((a.place, a.field().map(|f| f.id)), (Place::People, Some("find".into()))); a.typed("LUNA", false); rest(&mut a); let l = who(&a, "luna"); assert_eq!(a.found(), [l]); a.typed("LUNA", true); shell(&mut a); rest(&mut a); assert_eq!(a.place, Place::Page(l));
    a.key("find"); shell(&mut a); a.typed("ไม่มีคนนี้", false); rest(&mut a); assert!(a.found().is_empty()); press(&mut a, Act::Clear); assert_eq!(a.field().map(|f| f.text), Some(String::new()));
}

// ---- somebody's style, away from their page
fn plated(a: &mut App, i: usize) -> usize { a.pen(|a, pen| if let Some(s) = a.dressy(i) { a.weave(pen, &s, [20.0, 80.0, 306.0, 60.0], [20.0, 80.0, 306.0, 60.0], 1.0, 0.0) }).len() }
#[test] fn how_much_of_other_peoples_style_you_see_is_yours_to_say() {
    let mut a = mac(); let k = who(&a, "kittie"); assert!(plated(&mut a, k) > 0); press(&mut a, Act::Card(0)); press(&mut a, Act::Set(super::settings::Set::List)); press(&mut a, Act::Set(super::settings::Set::Style)); let asks = press(&mut a, Act::Quiet(1)); assert!(asks.contains(&Ask::Save) && a.place == Place::Settings(super::settings::Set::Style), "and it stays, to try the next"); assert_eq!(a.house.quiet, 1); assert!(plated(&mut a, k) > 0);
    press(&mut a, Act::Quiet(2)); assert_eq!(plated(&mut a, k), 0, "none is none"); let kept: House = serde_json::from_str(&serde_json::to_string(&a.house).expect("written")).expect("read"); let mut a = open(kept, 1470.0, 849.0); assert_eq!(a.house.quiet, 2); assert_eq!(plated(&mut a, k), 0); a.act(Act::Quiet(0)); assert!(plated(&mut a, k) > 0);
}
#[test] fn every_place_draws_with_less_style_and_with_none() {
    for quiet in 0..3 { for (w, h) in [(1470.0, 849.0), (390.0, 844.0), (200.0, 200.0)] {
        let mut house = sample(); house.quiet = quiet; house.rooms[1].era = None; let mut a = open(house, w, h); for k in ["1", "2", "down", "3", "4"] { a.key(k); shell(&mut a); a.said("kittie", "ฝนตก".into(), None); rest(&mut a); assert!(!a.frame().is_empty(), "{quiet} {w}x{h}"); }
        for act in [Act::Plus, Act::Post(0), Act::Story(1)] { a.act(act); shell(&mut a); rest(&mut a); a.act(Act::Shut); rest(&mut a); }
        if w > 1000.0 { let (b, t) = (who(&a, "bam"), who(&a, "tong")); press(&mut a, Act::Tab(Place::People)); press(&mut a, Act::Accept(t)); press(&mut a, Act::Add(b)); assert_eq!((a.house.rooms[t].bond, a.house.rooms[b].bond), (Bond::Friend, Bond::Asked)); }
    } }
}
#[test] fn those_who_liked_a_photo_stand_beside_its_heart_and_lead_to_their_cards() {
    let mut a = mac(); let k = (0..a.house.posts.len()).find(|k| a.house.posts[*k].hearts.len() > 2).expect("a photo somebody liked"); let i = who(&a, &a.house.posts[k].hearts[0].clone()); a.act(Act::Post(k)); shell(&mut a); rest(&mut a); let like = spot(&a, Act::Like(k)).expect("a heart"); let r = a.hits.iter().rev().find(|h| h.act == Act::Who(i) && (h.c[1] - like[1]).abs() < 12.0).expect("their face beside it").c; assert!(r[0] > like[0]); tap(&mut a, r[0], r[1]); assert_eq!(a.near.who, Some(i)); assert!(a.over.is_some(), "the post stays open under it"); let p = spot(&a, Act::Card(i)).expect("and on to their page"); tap(&mut a, p[0], p[1]); assert_eq!(a.place, Place::Page(i));
}
#[test] fn somebody_without_a_year_brings_a_still_and_no_film_has_to_run() {
    let mut house = sample(); house.rooms[1].era = None; let mut a = open(house, 1470.0, 849.0); let to = To::One(1);
    for act in [Act::Tab(Place::Feed), Act::Tab(Place::People), Act::Tab(Place::Chats), Act::Open(to), Act::Post(0), Act::Shut, Act::Story(1), Act::Shut] { a.act(act); shell(&mut a); a.said("kittie", "ฝนตก".into(), None); rest(&mut a); assert!(a.films().is_empty(), "{act:?}"); assert!(a.frame().iter().all(|s| crate::pen::stands(s.film)), "{act:?}"); }
    let s = a.suit(1); assert_eq!(s.year, suit::Year::FILM); let r = [100.0, 100.0, 700.0, 300.0];
    let items = a.pen(|a, pen| { a.ground(pen, &s, r); a.trim(pen, &s, r); a.mount(pen, &s, r, [58.0, 16.0, 16.0], 1.0); a.tag(pen, &s, "หมวย x", "1 นาที", r); a.piece(pen, 1, r, "หมวย x", true, |_, _, _, _| {}); a.wall(pen, &s, r); a.panel(pen, &s, r); a.frame_of(pen, &s, r); a.lettered(pen, &s, "kittie", [100.0, 100.0, 300.0], 27.0); a.bubble(pen, &s, r, true, true, true); a.head_of(pen, &s, r); a.foot_of(pen, &s, r, r); a.stamp(pen, &s, [300.0, 200.0], 40.0, 0.1); a.worn_face(pen, 1, [20.0, 20.0], 40.0, None); });
    assert!(items.iter().any(|i| matches!(i.pic, Pic::Poster(_)))); assert!(items.iter().all(|i| i.quad.a[0] == 3.0 || i.quad.a[0] > 10.0), "nothing that looks through to what is behind it, or shines");
}

// ---- pages of an older web. The window is as large as the pages were drawn and the bar over them
fn web() -> App { open(sample(), 1440.0, 900.0 + bar::TOP) }
/// Every year there is and whom it was made with, the oldest first: a new one is in all of these tests by being in `YEARS` (suit/year.rs).
fn eras() -> Vec<(&'static str, &'static str)> { super::suit::Year::all().map(|y| (y.least().id, y.first())).filter(|e| !e.1.is_empty()).collect() }
/// The looks somebody new begins with, and the two on trial: they bring little of their own, and are nobody's in the sample house.
const LEAST: [&str; 5] = ["1994", "2018", "2022", "2023", "2024"];
fn era(y: &str) -> (&'static str, &'static str) { eras().into_iter().find(|e| e.0 == y).expect("a year") }
/// Which number a year has where one is chosen for a page (`Act::Era`, `Act::Year`), and what a conversation can wear (`Act::Dye`).
fn nth(y: &str) -> usize { era::ERAS.iter().position(|e| e.0 == y).expect("a year") }
fn look(l: &str) -> usize { super::suit::LOOKS.iter().position(|x| *x == l).expect("a look") }
fn page(y: &str) -> &'static Board { board::of(y).expect("an era") }
fn seen(r: [f32; 4]) -> [f32; 2] { [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0 + bar::TOP] }
fn link(y: &str, go: &str) -> [f32; 2] { seen(page(y).hits.iter().find(|h| h.go.as_deref() == Some(go) || h.act.as_deref() == Some(go)).unwrap_or_else(|| panic!("{y} has no {go}")).at) }
fn word(y: &str, id: &str) -> [f32; 2] { seen(page(y).words.iter().find(|w| w.id == id).expect("words").at) }
fn click(a: &mut App, p: [f32; 2]) -> Vec<Ask> { tap(a, p[0], p[1]) }

#[test] fn every_era_reads() { assert_eq!(board::all().len(), super::suit::Year::all().count()); for (y, b) in board::all() { assert!(b.chat.is_some() && b.field.is_some() && !b.draw.is_empty(), "{y}"); } }
#[test] fn links_lead_to_people() {
    for (y, home, go_to, to) in [("1998", "raven", "kittie", "kittie"), ("1998", "raven", "you", "me"), ("2001", "luna", "yuki", "yuki"), ("2007", "kittie", "raven", "raven"), ("2007", "kittie", "max", "max"), ("2007", "kittie", "you", "me"), ("2009", "yuki", "earn", "earn"), ("2014", "earn", "luna", "luna")] {
        let mut a = web(); go(&mut a, home); let p = link(y, go_to); assert!(a.points(p[0], p[1]), "{y} {go_to}"); click(&mut a, p); assert_eq!(a.place, Place::Page(who(&a, to)), "{y} {go_to}");
    }
}
#[test] fn talking_works_in_the_window_every_era_had() {
    for (y, id) in eras() {
        let mut a = web(); go(&mut a, id); let to = one(&a, id); let n = a.house.talk(to).len(); let want = page(y).field.as_ref().expect("field"); assert!(click(&mut a, seen(want.at)).contains(&Ask::Focus), "{y}");
        let f = a.field().expect("somewhere to type"); assert_eq!((f.id.as_str(), f.x.round(), f.y.round(), f.face.as_str()), ("talk", want.at[0].round(), (want.at[1] + bar::TOP).round(), want.f.as_str()), "{y}");
        a.typed("มาแล้ว 555", false); a.frame(); a.boards(); assert!(click(&mut a, link(y, "send")).contains(&Ask::Save), "{y}"); let m = a.house.talk(to).last().cloned().expect("said"); assert!(m.me && m.text == "มาแล้ว 555", "{y}"); assert_eq!(a.house.talk(to).len(), n + 1); click(&mut a, link(y, "send")); assert_eq!(a.house.talk(to).len(), n + 1, "{y}: nothing is not sent");
        press(&mut a, Act::Tab(Place::Chats)); press(&mut a, Act::Open(to)); assert!(a.rows.iter().any(|r| r.0 == to && r.1 == n), "{y}: it is the same conversation");
    }
}
#[test] fn a_page_is_painted_only_when_it_changes() {
    let mut a = web(); let mut second = |id: &str| { go(&mut a, id); let mut v = vec![]; for _ in 0..60 { a.tick(1.0 / 60.0); a.frame(); v.extend(a.boards().into_iter().map(|b| b.0 as usize)); } v };
    assert!(second("luna").is_empty()); let b = second("raven"); assert!(!b.is_empty() && b.len() <= 21, "{b:?}");
    let mut a = web(); go(&mut a, "luna"); a.frame(); assert!(a.boards().is_empty(), "the same moment twice"); a.said("luna", "hello?".into(), None); a.frame(); assert_eq!(a.boards().len(), 1);
}
#[test] fn a_nudge_is_felt_once_and_leaves_a_line() {
    for (y, id) in [("2007", "kittie"), ("2009", "yuki")] { let mut a = web(); go(&mut a, id); let to = one(&a, id); let n = a.house.talk(to).len(); let p = link(y, "nudge"); for _ in 0..2 { a.down(p[0], p[1]); a.up(); } assert!(a.asks().contains(&Ask::Tick)); let t = a.house.talk(to); assert_eq!(t.len(), n + 1); assert!(t[n].note); }
}
#[test] fn windows_can_be_dragged_but_not_lost() {
    let mut a = web(); go(&mut a, "raven"); click(&mut a, seen(page("1998").field.as_ref().expect("field").at)); let bar = link("1998", "grab"); let f = a.field().expect("field"); drag(&mut a, bar, [bar[0] - 200.0, bar[1] + 90.0]); let g = a.field().expect("field"); assert_eq!((g.x - f.x, g.y - f.y), (-200.0, 90.0));
    drag(&mut a, [bar[0] - 200.0, bar[1] + 90.0], [-3000.0, -3000.0]); let g = a.field().expect("field"); let c = page("1998").groups[0].at; assert_eq!((g.x - f.x, g.y - f.y), (-c[0], -c[1]));
}
#[test] fn a_page_scrolls_to_its_end_and_no_further() {
    let mut a = open(sample(), 1300.0, 820.0 + bar::TOP); let k = who(&a, "kittie"); a.house.rooms[k].albums.clear(); /* (they stand under it: tests_kept.rs) */ go(&mut a, "kittie"); let (r, p) = (Act::Visit(who(&a, "raven")), link("2007", "raven")); assert_eq!(a.hit(p), r); for _ in 0..40 { a.wheel(600.0, 500.0, 0.0, -300.0, 0); } rest(&mut a); let end = page("2007").h - 820.0; // (nothing of the app's lies on it)
    assert_eq!(a.hit([p[0], p[1] - end]), r); for _ in 0..40 { a.wheel(600.0, 500.0, 0.0, 300.0, 0); } rest(&mut a); assert_eq!(a.hit(p), r);
}
#[test] fn wearing_somebodys_page_keeps_your_words() {
    let mut a = web(); a.house.rooms[0].era.as_mut().expect("era").words.insert("title".into(), "my own title".into()); go(&mut a, "raven"); assert!(click(&mut a, link("1998", "wear")).contains(&Ask::Save)); let e = a.house.rooms[0].era.clone().expect("era"); assert_eq!((e.id.as_str(), e.words.get("title").map(String::as_str)), ("1998", Some("my own title")));
    assert_eq!(a.place, Place::Page(0)); assert!(a.field().is_none(), "nobody to talk to at home");
}
#[test] fn words_and_photos_on_your_page_are_changed_where_they_stand() {
    let mut a = web(); press(&mut a, Act::Card(0)); press(&mut a, Act::Dress); shell(&mut a); rest(&mut a); assert_eq!(a.place, Place::Page(0)); assert!(!click(&mut a, word("2007", "title")).contains(&Ask::Focus), "first it is in your hand"); assert!(a.picked().is_some_and(|p| p.id == "headline")); assert!(click(&mut a, word("2007", "title")).contains(&Ask::Focus), "then it is written anew"); assert_eq!(a.field().map(|f| f.id), Some("word".into())); a.typed("บ้านฉัน", true); shell(&mut a); rest(&mut a); let e = |a: &App| a.house.rooms[0].era.clone().expect("era"); assert_eq!(e(&a).words["title"], "บ้านฉัน"); assert!(a.field().is_none(), "Return is done");
    let big = page("2007").draw.iter().find_map(|d| match (&d.what, d.at) { (board::What::Art { id: Some(i), .. }, Some(at)) if i == "big" => Some([at[0] + at[2] * 0.7, at[1] + at[3] * 0.3 + bar::TOP]), _ => None }).expect("a big photo"); click(&mut a, big); assert!(click(&mut a, big).contains(&Ask::Pick { most: 1, from: "any", files: false })); a.add_photo("my-1"); a.key("escape"); rest(&mut a); assert_eq!(e(&a).photos["big"], "my-1");
    a.add_photo("my-2"); let e = e(&a); assert_eq!((e.things.len(), e.things[0].photo.as_str()), (1, "my-2"), "one that was asked for nowhere stands on the page by itself"); assert_eq!(e.photos["me"], "era/t_sky.jpg");
}
#[test] fn a_photo_where_somebody_stood_hangs_as_a_print() {
    for (year, _) in eras() { for b in [board::of(year).unwrap(), board::small(year).unwrap()] { for d in &b.draw { let (board::What::Art { id: Some(_), under, .. }, Some(slot)) = (&d.what, d.at) else { continue }; for ratio in [0.5, 0.75, 1.0, 1.7] {
        let r = b.hung(d, under, ratio); if under.is_empty() { assert_eq!(r, slot, "a frame stays a frame"); continue; } let shape = r[2] / r[3]; assert!((shape - ratio.clamp(0.75, 1.25)).abs() < 0.02, "{year}: {shape} for {ratio}");
        assert!(r[0] >= slot[0] + 9.0 && r[1] >= slot[1] + 9.0 && r[0] + r[2] <= slot[0] + slot[2] - 9.0 && r[1] + r[3] <= slot[1] + slot[3] - 9.0, "{year}: room for the paper");
        for o in &b.draw { if let (board::What::Tile { a, .. }, Some(l)) = (&o.what, o.at) && b.art[*a].0.starts_with("lace") && l[1] > slot[1] { assert!(r[1] + r[3] + 10.0 <= l[1].max(slot[1] + slot[3]) && (l[1] > slot[1] + slot[3] || r[1] + r[3] + 9.0 <= l[1]), "{year}: its foot is not in the lace"); } }
    } } } }
}
#[test] fn your_room_from_before_the_eras_still_opens_and_a_year_can_be_picked() {
    let old: House = serde_json::from_str(include_str!("../../tests/glass.json")).expect("reads"); let things = old.rooms[0].page.things.len(); let mut a = open(old, 1280.0, 844.0); a.act(Act::Dress); shell(&mut a); rest(&mut a); assert!(a.worn(0).is_none()); press(&mut a, Act::Era(0)); assert_eq!(a.house.rooms[0].era.as_ref().map(|e| e.id.as_str()), Some("1998")); assert_eq!(a.house.rooms[0].page.things.len(), things, "and nothing of the old one is lost");
}
#[test] fn new_neighbours_move_in_and_your_room_stays_yours() {
    let mut old = sample(); old.edition = 1; old.rooms[0].era.as_mut().expect("era").words.insert("title".into(), "kept".into()); old.rooms.truncate(3); let new = old.renew(sample()); assert_eq!(new.rooms.len(), sample().rooms.len()); assert_eq!(new.rooms[0].era.as_ref().map(|e| e.words["title"].as_str()), Some("kept"));
    let mut same = sample(); same.rooms[1].talk.clear(); assert!(same.renew(sample()).rooms[1].talk.is_empty(), "the same edition changes nothing");
}

// ---- the server
fn message(id: &str, by: &str, text: &str, when: i64) -> Value { json!({ "id": id, "channelId": "c-vex", "authorId": by, "content": text, "createdAt": when, "attachments": [], "reactions": [], "replyTo": null, "embed": null }) }
fn person(id: &str, name: &str) -> Value { json!({ "id": id, "username": name.to_lowercase(), "displayName": name, "avatarUrl": null }) }
/// What was asked of the server, and its number.
fn calls(asks: &[Ask]) -> Vec<(u32, String, String, Value)> { asks.iter().filter_map(|a| if let Ask::Call { id, method, path, body } = a { Some((*id, method.clone(), path.clone(), body.as_deref().and_then(|b| serde_json::from_str(b).ok()).unwrap_or(Value::Null))) } else { None }).collect() }
fn say(a: &mut App, t: &str, d: Value) { a.heard(&json!({ "t": t, "d": d }).to_string()); }
/// The page as it went to the server, whole; the server took it.
fn sent_whole(a: &mut App) -> Value {
    let mut put = None; for n in 0..5 { if n == 2 { a.page_answer(keep::Sent::Read, 200, &json!({ "page": null, "rev": 0, "undo": 0 })); } // (the test before had thrown the question away)
        for c in calls(&a.asks()) { match (c.1.as_str(), c.2.as_str()) { ("GET", "/api/me/page") => a.answer(c.0, 200, r#"{"page":null,"rev":0,"undo":0}"#), ("POST", "/api/me/page/edit") => { let p = a.house.rooms[0].era.clone(); a.answer(c.0, 200, &json!({ "page": p, "rev": 1, "undo": 1 }).to_string()); } ("PUT", "/api/me/page") => put = Some(c), _ => {} } } if put.is_some() { break; } rest(a); }
    let c = put.expect("the page was sent"); a.answer(c.0, 200, &json!({ "page": c.3["page"], "rev": 1, "undo": 0, "wrong": [] }).to_string()); c.3["page"].clone() }
fn inside() -> App {
    let mut a = mac(); a.advice = super::hint::Hints::silent(); a.act(Act::Door); shell(&mut a); rest(&mut a); assert_eq!(a.field().map(|f| (f.id, f.secret)), Some(("login".into(), false))); a.typed("me", true); shell(&mut a); rest(&mut a); assert_eq!(a.field().map(|f| (f.id, f.secret)), Some(("pass".into(), true))); a.asks(); a.typed("not a real one", true);
    let c = calls(&a.asks()); assert_eq!((c[0].1.as_str(), c[0].2.as_str()), ("POST", "/api/auth/login")); a.answer(c[0].0, 200, &json!({ "me": person("01a-me", "Me") }).to_string()); assert!(a.net.on()); assert!(a.texts.get("pass").is_none(), "a password is not kept"); let asks = a.asks(); assert!(asks.contains(&Ask::Socket { on: true })); a.socket(true); // a server from before the first screen came in one piece
    let h = calls(&asks).into_iter().find(|c| c.2 == "/api/home").expect("the first screen"); a.answer(h.0, 404, "{}");
    say(&mut a, "READY", json!({ "me": person("01a-me", "Me"), "profile": {}, "ops": ["ACK", "TYPING"], "relationships": [{ "type": "friend", "user": person("01a-vex", "Vex") }, { "type": "pending_in", "user": person("01a-mai", "Mai") }], "presences": [{ "userId": "01a-vex", "status": "online" }], "channels": [{ "id": "c-vex", "type": "dm", "members": [person("01a-me", "Me"), person("01a-vex", "Vex")], "lastMessageId": null, "lastReadMessageId": null }] })); rest(&mut a); a
}
#[test] fn signing_in_brings_your_own_people_and_signing_out_the_old_house() {
    let mut a = inside(); assert_eq!(a.house.rooms.len(), 3); let v = who(&a, "01a-vex"); assert!(a.house.rooms[v].here && a.house.rooms[v].bond == Bond::Friend); assert!(a.house.find("kittie").is_none(), "nobody invented among them"); assert!(calls(&a.asks()).iter().any(|c| c.2.starts_with("/api/feed")));
    let kept: House = serde_json::from_str(&a.saved()).expect("reads"); assert!(kept.account.is_some() && kept.find("kittie").is_some()); assert!(!a.saved().contains("not a real one")); let b = App::new(kept); assert!(b.net.on() && b.house.find("01a-vex").is_some(), "still signed in after closing");
    a.act(Act::SignOut); rest(&mut a); assert!(!a.net.on() && a.house.find("kittie").is_some() && a.house.account.is_none());
}
#[test] fn a_wrong_password_says_so_and_keeps_nothing() { let mut a = mac(); a.act(Act::Door); shell(&mut a); a.texts.insert("login", "me".into()); a.texts.insert("pass", "wrong".into()); a.act(Act::SignIn); let c = calls(&a.asks()); a.answer(c[0].0, 401, "{}"); rest(&mut a); assert!(!a.net.on() && a.net.wrong().is_some() && a.texts.get("pass").is_none()); }
#[test] fn what_is_said_arrives_in_order_and_once() {
    let mut a = inside(); let to = one(&a, "01a-vex"); press(&mut a, Act::Tab(Place::Chats)); press(&mut a, Act::Open(to)); for c in calls(&a.asks()) { if c.2.contains("/messages?") { a.answer(c.0, 200, r#"{"messages":[]}"#); } } a.asks();
    a.typed("หนึ่ง", true); a.typed("สอง", true); let c: Vec<_> = calls(&a.asks()).into_iter().filter(|c| c.1 == "POST" && c.2.ends_with("/messages")).collect(); assert_eq!(c.len(), 1, "the second waits for the first"); assert_eq!(c[0].3["content"], "หนึ่ง"); let nonce = c[0].3["nonce"].clone();
    let mut m = message("01b-1", "01a-me", "หนึ่ง", MS); m["nonce"] = nonce; say(&mut a, "MESSAGE_CREATE", m.clone()); a.answer(c[0].0, 200, &json!({ "message": m }).to_string()); assert_eq!(a.house.talk(to).iter().filter(|m| m.text == "หนึ่ง").count(), 1, "told twice, shown once");
    let c: Vec<_> = calls(&a.asks()).into_iter().filter(|c| c.1 == "POST" && c.2.ends_with("/messages")).collect(); assert_eq!(c[0].3["content"], "สอง"); a.answer(c[0].0, 0, ""); assert!(a.house.talk(to).iter().any(|m| m.text == "สอง" && m.state == State::Failed)); rest(&mut a);
    let k = a.house.talk(to).iter().position(|m| m.text == "สอง").expect("still there"); a.asks(); a.act(Act::Again(to, k)); assert!(calls(&a.asks()).iter().any(|c| c.3["content"] == "สอง"), "and it can be sent again");
}
#[test] fn what_others_do_is_seen_as_it_happens() {
    let mut a = inside(); let to = one(&a, "01a-vex"); a.asks(); say(&mut a, "TYPING_START", json!({ "channelId": "c-vex", "userId": "01a-vex" })); assert!(a.writing.contains_key(&to)); say(&mut a, "MESSAGE_CREATE", message("01b-2", "01a-vex", "ตื่นยัง", MS)); assert_eq!(a.house.unread(to), 1); assert!(a.toast.is_some());
    say(&mut a, "REACTION_ADD", json!({ "channelId": "c-vex", "messageId": "01b-2", "emoji": "🔥", "userId": "01a-vex" })); assert_eq!(a.house.talk(to)[0].marks[0].n, 1); press(&mut a, Act::Tab(Place::Chats)); press(&mut a, Act::Open(to)); assert_eq!(a.house.unread(to), 0);
    say(&mut a, "MESSAGE_DELETE", json!({ "channelId": "c-vex", "id": "01b-2" })); assert!(matches!(a.house.talk(to), [m] if m.state == State::Gone && m.text.is_empty()), "only that it was there"); let m = who(&a, "01a-mai"); a.asks(); a.act(Act::Accept(m)); let c = calls(&a.asks()); a.answer(c[0].0, 500, ""); assert_eq!(a.house.rooms[m].bond, Bond::Asks, "what did not work is put back"); assert!(a.notice.is_some());
}
#[test] fn a_lost_line_is_opened_again_and_a_lost_session_says_so() {
    let mut a = inside(); a.asks(); a.socket(false); for _ in 0..60 * 5 { a.tick(1.0 / 60.0); } a.frame(); assert!(a.asks().iter().any(|x| matches!(x, Ask::Socket { on: true }) || matches!(x, Ask::Call { .. })), "it tries again by itself"); a.socket(true); a.act(Act::Tab(Place::People)); a.net_fresh(); let c = calls(&a.asks()); a.answer(c[0].0, 401, "{}"); assert!(!a.net.on() && a.notice.is_some());
}
#[test] fn on_a_real_persons_page_only_real_people_stand() {
    for (y, _) in eras() {
        let mut a = inside(); let v = who(&a, "01a-vex"); a.house.rooms[v].era = Some(Wear { id: y.into(), ..Wear::default() }); a.house.rooms[v].top = vec!["01a-mai".into()]; go(&mut a, "01a-vex"); a.wants(); a.web.rev += 1; a.frame();
        for go_to in ["kittie", "raven", "luna", "yuki", "earn", "max", "mew", "dylan"] { for h in page(y).hits.iter().filter(|h| h.go.as_deref() == Some(go_to)) { if let Act::Visit(i) = a.hit(seen(h.at)) { assert!(i < a.house.rooms.len(), "{y}"); } } }
        let used = a.photos.clone(); let b = page(y); let c = a.cast(v, b).expect("a cast"); assert!(!b.draw.iter().enumerate().any(|(n, d)| c.hide.contains(&n) && d.g > 0 && !matches!(d.what, board::What::Word { .. } | board::What::Art { .. })), "{y}: the windows are whole"); for (n, d) in b.draw.iter().enumerate() { if let board::What::Art { a: k, id, .. } = &d.what && id.as_deref() == Some("me") { assert!(c.hide.contains(&n) || c.pic.contains_key(&n), "{y}: {} is not them ({used:?})", b.art[*k].0); } }
        for (n, d) in b.draw.iter().enumerate() { if let board::What::Word { t, id: None, .. } = &d.what && ["xX kittie Xx", "~raven~", "YuKiZaa*", "mAx_attack", "Nong_Bow", "!SCREAMO MEW!", "dyl@n", "moo_dum"].contains(&t.as_str()) { assert!(c.hide.contains(&n) || c.say.contains_key(&n), "{y}: {t} is still there"); } }
    }
}

// ---- how a conversation is dressed, who liked what, and whose layout it is
/// A name as long as the server's own.
fn long(n: u32) -> String { format!("01b10000-0000-7000-8000-{n:012}") }
/// Chooses a look, and notes it down the way the app does. What was asked of the server.
fn dye(a: &mut App, to: To, look: &str) -> Vec<(u32, String, String, Value)> {
    let k = suit::LOOKS.iter().position(|l| *l == look).expect("a look"); a.act(Act::Dye(to, k)); let id = a.name_it(); let when = a.now(); a.house.talk_mut(to).push(Msg { id, when, me: true, note: true, text: "คุณเปลี่ยนธีม".into(), ..Msg::default() }); calls(&a.asks())
}
/// The line the server writes when somebody changed a look.
fn redyed(n: u32, by: &str, preset: Value) -> Value { let mut m = message(&long(n), by, "", MS + n as i64); m["embed"] = json!({ "type": "look_change", "preset": preset }); if preset.is_null() { m["embed"]["off"] = json!(true); } m }
fn vex(preset: Value) -> Value { json!({ "id": "c-vex", "type": "dm", "members": [person("01a-me", "Me"), person("01a-vex", "Vex")], "lastMessageId": null, "lastReadMessageId": null, "theme": if preset.is_null() { Value::Null } else { json!({ "v": 1, "preset": preset }) } }) }
fn notes(a: &App, to: To) -> Vec<&str> { a.house.talk(to).iter().filter(|m| m.note).map(|m| m.text.as_str()).collect() }

#[test] fn a_chosen_look_is_sent_and_said_once() {
    let mut a = inside(); let to = one(&a, "01a-vex"); a.house.rooms[0].era = Some(Wear { id: "2007".into(), ..Wear::default() }); a.asks(); let c = dye(&mut a, to, "2009"); assert_eq!(c.len(), 1); assert_eq!((c[0].1.as_str(), c[0].2.as_str(), &c[0].3["theme"]["preset"]), ("PUT", "/api/channels/c-vex/theme", &json!("era-2009")));
    say(&mut a, "MESSAGE_CREATE", redyed(1, "01a-me", json!("era-2009"))); assert_eq!(notes(&a, to), ["คุณ เปลี่ยนธีมแชทเป็น 2009 gyaru"]); assert_eq!(a.house.talk(to)[0].id, long(1), "the server's line is the one that stays");
    // what is chosen before the answer waits for it, and only the last of it goes
    assert!(dye(&mut a, to, "1998").is_empty() && dye(&mut a, to, "@me").is_empty()); say(&mut a, "CHANNEL_UPDATE", vex(json!("era-2009"))); assert_eq!(a.house.rooms[who(&a, "01a-vex")].look, "@me", "what the server says is older than what you chose");
    a.answer(c[0].0, 200, "{}"); let c = calls(&a.asks()); assert_eq!(c.len(), 1); let t = &c[0].3["theme"]; assert_eq!((&t["preset"], &t["palette"]["bg"]), (&json!("01ame"), &json!("#000000")), "your page, and it is 2007 there"); say(&mut a, "MESSAGE_CREATE", redyed(2, "01a-me", json!("01ame"))); assert_eq!(notes(&a, to), ["คุณ เปลี่ยนธีมแชทเป็น 2009 gyaru", "คุณ เปลี่ยนธีมแชทเป็น แบบห้องของคุณ"]);
    a.answer(c[0].0, 200, "{}"); assert!(calls(&a.asks()).is_empty()); assert!(dye(&mut a, to, "@me").is_empty(), "it has that one already"); let c = dye(&mut a, to, ""); assert_eq!(c[0].3, json!({ "theme": null }));
    let mut a = mac(); let to = one(&a, "kittie"); assert!(dye(&mut a, to, "2014").is_empty() && a.house.rooms[1].look == "2014", "signed out it stays here");
}
#[test] fn a_look_the_server_refuses_is_taken_off_again() {
    let mut a = inside(); let to = one(&a, "01a-vex"); let v = who(&a, "01a-vex"); say(&mut a, "CHANNEL_UPDATE", vex(json!("era-2014"))); a.asks(); let c = dye(&mut a, to, "plain"); assert_eq!(c[0].3["theme"]["preset"], "era-plain"); a.answer(c[0].0, 403, "{}"); assert_eq!(a.house.rooms[v].look, "2014"); assert!(notes(&a, to).is_empty() && a.notice.is_some());
    // somebody you never wrote with: the conversation is made first
    let to = one(&a, "01a-mai"); let c = dye(&mut a, to, "2001"); assert_eq!((c.len(), c[0].2.as_str()), (1, "/api/channels/dm")); a.answer(c[0].0, 200, r#"{"channel":{"id":"c-mai"}}"#); let c = calls(&a.asks()); assert_eq!((c[0].2.as_str(), &c[0].3["theme"]["preset"]), ("/api/channels/c-mai/theme", &json!("era-2001")));
}
#[test] fn a_look_somebody_else_chose_is_worn_here_too() {
    let mut a = inside(); let to = one(&a, "01a-vex"); let v = who(&a, "01a-vex"); assert_eq!(a.house.rooms[v].look, "");
    for (preset, look) in [(json!("era-2014"), "2014"), (json!("01ame"), "@me"), (json!("era-plain"), "plain"), (json!("01avex"), ""), (json!("era-film"), "film"), (json!("blue-bubble"), ""), (json!("era-1850"), ""), (Value::Null, "")] { say(&mut a, "CHANNEL_UPDATE", vex(preset.clone())); assert_eq!(a.house.rooms[v].look, look, "{preset}"); }
    for (n, (preset, text)) in [(json!("era-2009"), "Vex เปลี่ยนธีมแชทเป็น 2009 gyaru"), (json!("01avex"), "Vex เปลี่ยนธีมแชทเป็น แบบห้องของตัวเอง"), (json!("01ame"), "Vex เปลี่ยนธีมแชทเป็น แบบห้องของคุณ"), (json!("blue-bubble"), "Vex เปลี่ยนหน้าตาแชทบนเว็บ"), (Value::Null, "Vex เอาธีมแชทออก")].into_iter().enumerate() { say(&mut a, "MESSAGE_CREATE", redyed(n as u32, "01a-vex", preset)); assert_eq!(notes(&a, to).last(), Some(&text)); } assert_eq!(a.house.unread(to), 0);
    say(&mut a, "CHANNEL_CREATE", json!({ "id": "c-all", "type": "group", "name": "เรา", "members": [person("01a-me", "Me"), person("01a-vex", "Vex"), person("01a-mai", "Mai")], "lastMessageId": null, "lastReadMessageId": null, "theme": { "preset": "01avex" } })); assert_eq!(a.house.groups[0].look, "@01a-vex"); assert_eq!(a.talk_suit(To::Many(0)).map(|s| s.who), Some(v));
}
#[test] fn a_look_goes_to_the_website_in_the_colours_of_the_page_it_is() {
    let mut a = inside(); let v = who(&a, "01a-vex"); a.asks(); let sent = |a: &mut App, look: &str| { a.house.rooms[v].look = look.into(); a.net_look(To::One(v)); let c = calls(&a.asks()); a.answer(c[0].0, 200, "{}"); c[0].3["theme"].clone() }; let css = |t: &Value| t.as_str().is_some_and(|c| c.len() == 7 && c.starts_with('#'));
    for y in eras().into_iter().map(|e| e.0).chain(["plain", "film"]) { let t = sent(&mut a, y); assert_eq!(t["preset"], format!("era-{y}")); assert!(t["palette"].as_object().is_some_and(|p| p.len() == 7 && p.values().all(css)), "{y}"); }
    let film = sent(&mut a, "@01a-vex"); assert_eq!((&film["preset"], film["wallpaper"]["video"].as_str().is_some_and(|v| v.starts_with("/kit/scenes/"))), (&json!("01avex"), true), "a page of no year is its footage"); let plain = sent(&mut a, "2009");
    a.house.rooms[v].era = Some(Wear { id: "2009".into(), hue: 2.0, ..Wear::default() }); let turned = sent(&mut a, "@01a-vex"); assert_ne!(turned["palette"]["head"], plain["palette"]["head"]); assert!(turned["wallpaper"]["image"].is_null() && plain["wallpaper"]["image"].is_string()); assert!(sent(&mut a, "@nobody").is_null() && sent(&mut a, "").is_null());
}
#[test] fn who_liked_a_post_is_known_and_a_refused_like_comes_back() {
    let mut a = inside(); let post = |likers: Value, liked: bool| { let mut p = json!({ "id": long(7), "author": person("01a-vex", "Vex"), "caption": "", "media": [], "likeCount": 3, "likedByMe": liked, "commentCount": 0, "createdAt": MS }); if !likers.is_null() { p["likers"] = likers; } p };
    let feed = |a: &mut App, p: Value| { let mut c = calls(&a.asks()); if !c.iter().any(|c| c.2 == "/api/feed") { a.net_fresh(); c = calls(&a.asks()); } let id = c.iter().find(|c| c.2 == "/api/feed").expect("a feed").0; a.answer(id, 200, &json!({ "posts": [p] }).to_string()); }; feed(&mut a, post(json!([person("01a-mai", "Mai"), person("01a-vex", "Vex")]), false)); let at = |a: &App| { let p = a.house.posts.iter().find(|p| p.id == long(7)).expect("a post"); (p.hearts.clone(), p.likes, p.liked) }; let k = a.house.posts.iter().position(|p| p.id == long(7)).expect("a post"); assert_eq!(at(&a).0, ["01a-mai", "01a-vex"]); a.asks();
    a.act(Act::Like(k)); assert_eq!(at(&a), (vec!["01a-me".into(), "01a-mai".into(), "01a-vex".into()], 4, true)); let c = calls(&a.asks()); assert_eq!((c[0].1.as_str(), c[0].2.ends_with("/like")), ("PUT", true)); a.answer(c[0].0, 429, "{}"); assert_eq!(at(&a), (vec!["01a-mai".into(), "01a-vex".into()], 3, false)); assert!(a.notice.is_some());
    a.act(Act::Like(k)); let c = calls(&a.asks()); a.answer(c[0].0, 200, r#"{"likeCount":4}"#); a.act(Act::Like(k)); assert_eq!(at(&a).0.len(), 2); let c = calls(&a.asks()); assert_eq!(c[0].1, "DELETE"); a.answer(c[0].0, 0, ""); assert_eq!(at(&a), (vec!["01a-me".into(), "01a-mai".into(), "01a-vex".into()], 4, true), "and so does a like that could not be taken back");
    feed(&mut a, post(Value::Null, true)); assert_eq!(at(&a).0, ["01a-me"], "a server that does not say who: only you are known"); feed(&mut a, post(Value::Null, false)); assert!(at(&a).0.is_empty());
    let mut a = mac(); let k = a.house.posts.iter().position(|p| !p.liked).expect("a post"); a.act(Act::Like(k)); assert_eq!(a.house.posts[k].hearts.first(), Some(&a.house.rooms[0].id), "in the sample house too");
}
#[test] fn a_borrowed_layout_says_whose_it_is() {
    let mut a = inside(); a.asks(); let nok = person(&long(3), "Nok"); say(&mut a, "RELATIONSHIP_ADD", json!({ "type": "friend", "user": nok })); let v = who(&a, &long(3)); let id = calls(&a.asks()).iter().find(|c| c.2.contains("by-ids")).expect("their page").0;
    a.answer(id, 200, &json!({ "profiles": [{ "user": nok, "profile": { "theme": { "era": { "id": "1998", "words": {}, "photos": {}, "hue": 0, "from": "nina" } } } }] }).to_string()); assert_eq!(a.house.rooms[v].era.as_ref().map(|e| e.from.as_str()), Some("nina")); a.act(Act::Wear(v)); assert_eq!(a.house.rooms[0].era.as_ref().map(|e| e.from.as_str()), Some("nok")); a.act(Act::Done); a.asks(); a.net_dressed(); assert_eq!(sent_whole(&mut a)["from"], "nok");
    a.act(Act::Dress); a.act(Act::Era(0)); assert_eq!(a.house.rooms[0].era.as_ref().map(|e| e.from.as_str()), Some("nok"), "the same one again"); a.act(Act::Era(nth("2014"))); assert_eq!(a.house.rooms[0].era.as_ref().map(|e| e.from.as_str()), Some("")); a.act(Act::Done); a.asks(); a.net_dressed(); assert!(sent_whole(&mut a).get("from").is_none(), "one you picked yourself is yours");
}

// ---- words
#[test] fn any_language_can_be_written() {
    let mut a = mac(); let ty = &mut a.kit().ty; for t in ["สวัสดี ฮือออ", "你好吗 谢谢", "繁體中文", "안녕하세요", "こんにちは 漢字", "Привет", "Γειά σου", "Tiếng Việt", "مرحبا كيف الحال", "שלום", "नमस्ते", "বাংলা", "தமிழ்", "ລາວ", "ខ្មែរ", "မြန်မာ", "ქართული", "Հայերեն", "አማርኛ", "⛧ ☥ ✧ ♡ ★ ꒰ ꒱ ᐢ ⸝ 𓆩 ⋆ ᯓ", "꒰ᐢ⸝⸝⸝ᐢ꒱ 𓆩♡𓆪", "꧁༺ luna ༻꧂ ಥ_ಥ"] { assert_eq!(ty.missing(t), 0, "{t}"); }
}
#[test] fn an_emoji_is_one_picture_and_a_heart_is_a_letter() {
    assert_eq!(only_emoji("😭😭"), Some(2)); assert_eq!(only_emoji("555 😭"), None); let mut a = mac(); press(&mut a, Act::Tab(Place::Chats)); let to = one(&a, "raven"); press(&mut a, Act::Open(to)); a.wants(); a.said("raven", "😶‍🌫️🫠 👩🏽‍🚀 🇹🇭 5️⃣ ♥ ☆ ok".into(), None); rest(&mut a); let w: Vec<String> = a.wants().into_iter().map(|w| w.1).filter(|w| w.starts_with("emoji:")).collect(); for e in ["😶‍🌫️", "🫠", "👩🏽‍🚀", "🇹🇭", "5️⃣"] { assert_eq!(w.iter().filter(|x| **x == format!("emoji:{e}")).count(), 1, "{e} {w:?}"); } assert!(!w.iter().any(|x| x.contains('♥') || x.contains('☆')));
}
#[test] fn everything_the_app_says_can_be_said_in_english() {
    let thai = |t: &str| t.chars().any(|c| ('\u{e01}'..='\u{e5b}').contains(&c));
    for (f, s) in [("app", include_str!("../app.rs")), ("era", include_str!("era.rs")), ("bar", include_str!("bar.rs")), ("chats", include_str!("chats.rs")), ("hands", include_str!("hands.rs")), ("clip", include_str!("clip.rs")), ("ways of writing", include_str!("../../../draw/src/words.rs")), ("feed", include_str!("feed.rs")), ("people", include_str!("people.rs")), ("swipe", include_str!("swipe.rs")), ("over", include_str!("over.rs")), ("stories", include_str!("tale.rs")), ("made", include_str!("made.rs")), ("net", include_str!("net.rs")), ("room", include_str!("room.rs")), ("play", include_str!("play.rs")), ("shelf", include_str!("shelf.rs")), ("dress", include_str!("dress.rs")), ("stuck", include_str!("stuck.rs")), ("rooms with a number", include_str!("number.rs")), ("keep", include_str!("keep.rs")), ("spoken", include_str!("spoken.rs")), ("account", include_str!("account.rs")), ("page", include_str!("../../../draw/src/page.rs")), ("first", include_str!("first.rs")), ("card", include_str!("card.rs")), ("spoken", include_str!("spoken.rs")), ("account", include_str!("account.rs")), ("desk", include_str!("desk.rs")), ("crews", include_str!("crews.rs")), ("notes", include_str!("notes.rs")), ("settings", include_str!("settings.rs")), ("crewnet", include_str!("crewnet.rs")), ("far", include_str!("far.rs"))] {
        for l in s.split("#[cfg(test)]").next().unwrap_or("").lines().map(|l| l.split("//").next().unwrap_or("")) { for t in l.split('"').skip(1).step_by(2).filter(|t| thai(t) && !t.contains('♡') && *t != "นาทีแล้ว" /* what stands on a board, not what the app says */) { let e = crate::say::Lang::English.say(Box::leak(t.to_string().into_boxed_str())); assert!(!thai(e), "{f}: {t}"); } }
    }
}
#[test] fn a_letter_the_app_cannot_write_is_drawn_by_the_browser() {
    let mut a = mac(); a.kit().ty.known = Some((' '..='\u{17f}').chain('\u{e00}'..='\u{e7f}').collect()); a.kit().clear(); a.wants(); a.said("raven", "ゆき ไปไหน 진짜 مرحبا".into(), None); press(&mut a, Act::Tab(Place::Chats)); let to = one(&a, "raven"); press(&mut a, Act::Open(to)); let w: Vec<String> = a.wants().into_iter().map(|w| w.1).collect();
    for e in ["ゆ", "き", "진", "짜"] { assert_eq!(w.iter().filter(|x| **x == format!("emoji:={e}")).count(), 1, "{e} {w:?}"); } assert!(!w.iter().any(|x| x.contains('ไ') || x.contains('م')), "Thai is ours, and Arabic letters join"); assert_eq!(only_emoji("ゆき"), None);
}
#[test] fn a_line_that_is_too_long_keeps_as_much_as_fits() {
    let mut a = mac(); let l = Look { size: 13.0, max: 160.0, ..Look::default() }; let ty = &mut a.kit().ty; assert_eq!(ty.cut("สั้นๆ", None, l, 1), None);
    for t in ["http://localhost:5170/u/luna/p/01a1ee8d-d939-77d6", "!SCREAMO MEW!: ยายบอกว่าว่างๆ มากินข้าว", "luna2k, pale static, ゆき และอีกหลายคนมาก", "😭😭😭😭😭😭😭😭😭😭😭😭😭😭"] { let c = ty.cut(t, None, l, 1).expect(t); let w = ty.measure(&c, None, Look { max: f32::INFINITY, ..l }).0; assert!(c.ends_with("...") && w <= 161.0 && w > 130.0, "{c} {w}"); }
}
#[test] fn the_same_thing_done_again_is_said_once() {
    let mut a = mac(); let to = one(&a, "earn"); for i in 0..3 { a.house.talk_mut(to).push(Msg { id: format!("n{i}"), note: true, text: "earn โทร".into(), when: MS, ..Msg::default() }); } press(&mut a, Act::Tab(Place::Chats)); let all = |a: &App| a.rolls[&Pane::Talk(to)][1]; press(&mut a, Act::Open(to)); let was = all(&a); a.house.talk_mut(to).push(Msg { id: "n9".into(), note: true, text: "earn โทร".into(), when: MS, ..Msg::default() }); rest(&mut a); assert_eq!(all(&a), was);
}
#[test] fn a_feed_with_little_in_it_leads_to_other_pages() {
    let a = inside(); assert!(a.feed_has_more()); assert!(spot(&a, Act::Tab(Place::Swipe)).is_some()); let mut a = mac(); assert!(!a.feed_has_more()); press(&mut a, Act::Tab(Place::Feed));
}
#[test] fn a_page_nobody_opened_yet_asks_for_its_pictures() {
    for (y, id) in eras() { let mut a = web(); a.wanted.clear(); a.asked.clear(); a.enter(id); rest(&mut a); let w: Vec<String> = a.wants().into_iter().map(|w| w.1).collect(); let b = page(y); for d in &b.draw { if let board::What::Art { a: k, id: None, .. } = &d.what && !b.art[*k].0.starts_with('@') && d.at.is_some_and(|r| r[1] < 600.0 && r[1] > 0.0) { assert!(w.contains(&format!("era/{}", b.art[*k].0)), "{y}: {}", b.art[*k].0); } } }
}
#[test] fn choosing_an_era_shows_your_own_page_in_each() {
    let mut a = inside(); a.act(Act::Dress); shell(&mut a); rest(&mut a); press(&mut a, Act::Era(nth("2007"))); assert_eq!(a.says_now("title"), "xX Me Xx", "yours from the start"); assert!(!a.says_now("about").contains("kittie")); let mut seen = HashSet::new(); for _ in 0..60 { a.tick(1.0 / 60.0); a.frame(); for (i, s) in a.stills(|_| true) { assert!(!s.items.is_empty()); seen.insert(i as usize); } }
    assert_eq!(seen.iter().filter(|i| **i >= era::TRIED).count(), super::suit::Year::all().count() - 1, "{seen:?}"); assert_eq!(a.house.rooms[0].era.as_ref().map(|e| e.id.as_str()), Some("2007")); press(&mut a, Act::Era(nth("2014"))); assert_eq!(a.house.rooms[0].era.as_ref().map(|e| e.id.as_str()), Some("2014")); a.act(Act::Done); a.asks(); a.net_dressed(); let sent = sent_whole(&mut a); assert_eq!(sent["id"], "2014"); assert!(sent["photos"].get("me").is_none()); assert!(sent["words"].as_object().is_none_or(|w| w.is_empty()), "nobody's words from the sample house: {sent}");
}
#[test] fn a_server_that_has_no_feed_yet_is_asked_person_by_person() {
    let mut a = inside(); let c = calls(&a.asks()); let f = c.iter().find(|c| c.2.starts_with("/api/feed")).map(|c| c.0); let id = f.unwrap_or_else(|| { a.net_fresh(); calls(&a.asks()).iter().find(|c| c.2.starts_with("/api/feed")).expect("a feed").0 }); a.answer(id, 404, "{}"); let c = calls(&a.asks()); assert!(c.iter().any(|c| c.2.contains("vex") && c.2.contains("posts")), "{c:?}");
}
// ---- everybody's style, wherever they are
fn drawn(a: &mut App) -> Vec<String> { let v = a.frame(); v.iter().filter(|s| crate::pen::stands(s.film)).flat_map(|s| &s.items).filter_map(|i| if let Pic::Photo(n) = i.pic { a.photos.get(n as usize).cloned() } else { None }).collect() }
#[test] fn the_feed_tells_one_person_at_a_time() {
    let a = mac(); let v = a.feed_stops(); let k = a.house.find("kittie").expect("kittie"); assert_eq!(v[0].0, k); assert!(v[0].1 == 1 && v[0].2, "her photo and her new page, minutes apart, are one thing");
    let y = a.house.find("yuki").expect("yuki"); assert_eq!(v.iter().filter(|s| s.0 == y).map(|s| s.1).sum::<usize>(), a.house.posts.iter().filter(|p| p.by == "yuki").count(), "what has words stands alone, and nothing is left out"); assert!(v.windows(2).all(|w| w[0].3 >= w[1].3), "the newest first");
}
#[test] fn a_like_is_your_own_face_beside_the_heart() {
    let mut a = mac(); a.frame(); a.slide(Pane::Feed, [0.0, -320.0]); a.frame(); let k = a.house.posts.iter().position(|p| p.by == "kittie").expect("a post"); if a.house.posts[k].liked { a.act(Act::Like(k)); } let mine = a.house.rooms[0].face.clone(); let n = |a: &mut App| drawn(a).iter().filter(|p| **p == mine).count();
    let before = n(&mut a); a.act(Act::Like(k)); a.tick(0.05); assert_eq!(n(&mut a), before + 1); for _ in 0..60 { a.tick(0.02); } assert_eq!(n(&mut a), before + 1); a.act(Act::Like(k)); assert_eq!(n(&mut a), before);
}
#[test] fn whoever_wants_it_plain_gets_it_plain() {
    let mut a = mac(); a.frame(); assert!(drawn(&mut a).iter().any(|p| p == "era/zebra2.png")); a.act(Act::Quiet(2)); assert!(!drawn(&mut a).iter().any(|p| p == "era/zebra2.png"));
}
#[test] fn next_to_a_chat_is_what_they_posted_lately() {
    let mut a = mac(); let y = who(&a, "yuki"); let k = (0..a.house.posts.len()).filter(|k| a.house.posts[*k].by == "yuki" && a.house.posts[*k].crew.is_empty() && !a.house.posts[*k].photos.is_empty()).max_by_key(|k| a.house.posts[*k].when).expect("she posts"); a.act(Act::Open(To::One(y))); rest(&mut a); let p = spot(&a, Act::Post(k)).expect("the newest one is there"); assert!(p[0] > a.w - 312.0); tap(&mut a, p[0], p[1]); assert!(a.over.is_some());
}
#[test] fn what_you_see_of_yourself_is_what_others_see() {
    // nobody touched the page everybody starts with: signed in, you have your own from the website, as others do
    let mut a = inside(); assert!(a.worn(0).is_none()); assert!(!calls(&a.asks()).iter().any(|c| c.1 == "PATCH")); a.act(Act::SignOut); rest(&mut a); assert!(a.house.rooms[0].era.as_ref().is_some_and(|e| e.starter), "the guest's is where it was");
    // dressed before signing in: it comes along, and up
    a.act(Act::Era(nth("2014"))); a.act(Act::Done); a.asks(); a.move_in_as("01a-me"); assert_eq!(a.house.rooms[0].era.as_ref().map(|e| e.id.as_str()), Some("2014")); a.asks(); a.heard_profile(json!({})); assert_eq!(sent_whole(&mut a)["id"], "2014"); a.heard_profile(json!({})); assert!(!calls(&a.asks()).iter().any(|c| c.2 == "/api/me/page" && c.1 != "GET"), "once");
}

#[path = "tests_account.rs"] mod account_sheets;
#[path = "tests_yours.rs"] mod yours_by_hand;
#[path = "tests_crews.rs"] mod crews_by_hand;
#[path = "tests_before.rs"] mod before_there_is_one;
#[path = "tests_tale.rs"] mod tales_by_hand;
#[path = "tests_lay.rs"] mod laid_on_a_story;
#[path = "tests_kept.rs"] mod stories_that_stay;
#[path = "tests_talks.rs"] mod talks_by_hand;
#[path = "tests_together.rs"] mod being_together;
#[path = "tests_ring.rs"] mod it_rings;
#[path = "tests_show.rs"] mod watching_together;
#[path = "tests_browse.rs"] mod on_the_web_together;
#[path = "tests_alone.rs"] mod what_is_there;
#[path = "tests_hands.rs"] mod ways_of_writing;
#[path = "tests_clip.rs"] mod what_moves;
#[path = "tests_vex.rs"] mod with_somebody;
#[path = "tests_pick.rs"] mod all_the_emoji;
#[path = "tests_quoted.rs"] mod from_an_answer;
#[path = "tests_recall.rs"] mod by_its_words;
#[path = "tests_listed.rs"] mod out_of_the_list;
#[path = "tests_sought.rs"] mod by_typing;
#[path = "tests_nudge.rs"] mod it_shakes;
#[path = "tests_number.rs"] mod by_a_number;
#[path = "tests_faces.rs"] mod faces_without_a_photo;
#[path = "tests_papers.rs"] mod clips_and_files;
#[path = "tests_mine.rs"] mod more_in_a_talk;
#[path = "tests_looks.rs"] mod looked_for;
#[path = "tests_feed.rs"] mod feed_and_cards;
#[path = "tests_under.rs"] mod said_under;
#[path = "tests_hang.rs"] mod hanging;
#[path = "tests_rest.rs"] mod resting; #[path = "tests_early.rs"] mod early_tests;
#[path = "tests_stand.rs"] mod standing_in_lists;
#[path = "tests_made.rs"] mod made_things;
#[path = "tests_write.rs"] mod writing_a_post;
#[path = "tests_touch.rs"] mod fingers;
#[path = "tests_home.rs"] mod first_screen;
#[path = "tests_dress.rs"] mod dressing;
#[path = "tests_quick.rs"] mod quick_start;
#[path = "tests_sides.rs"] mod moods;
#[path = "tests_clear.rs"] mod nothing_covered;
#[path = "tests_notes.rs"] mod what_happened;
#[path = "tests_year.rs"] mod a_year_that_brings_little;
#[path = "tests_gone.rs"] mod what_is_gone;
#[path = "tests_hint.rs"] mod a_word_beside_a_key;
#[path = "tests_keys.rs"] mod keys_of_ones_own;
#[path = "tests_away.rs"] mod put_away;
