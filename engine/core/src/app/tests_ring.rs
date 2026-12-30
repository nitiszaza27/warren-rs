//! A friend calls, or a group: with a pretend server, and a pretend page in place of the one that carries sound.
use super::*;
use super::super::{show, together::{Do, On}};

const BOTH: [(f32, f32); 2] = [(1470.0, 849.0), (402.0, 874.0)];
const CHAT: &str = "0190dddd-0000-7000-8000-000000000001";
const GANG: &str = "0190dddd-0000-7000-8000-000000000002";
/// Signed in, with Vex as a friend you have a chat with, and a group with Vex and Mai.
fn here((w, h): (f32, f32)) -> (App, To, To) {
    let mut a = inside(); a.resize(w, h, 2.0, if w < 760.0 { [62.0, 34.0] } else { [0.0; 2] }); a.clock(MS, TZ); a.carries(true); for (id, n) in [("01a-vex", "Vex"), ("01a-mai", "Mai")] { let i = a.meet(&person(id, n)); a.house.rooms[i].bond = Bond::Friend; } let vex = who(&a, "01a-vex"); a.house.rooms[vex].chat = Some(CHAT.into());
    say(&mut a, "CHANNEL_CREATE", json!({ "id": GANG, "type": "group_dm", "name": "us", "members": [person("01a-me", "Me"), person("01a-vex", "Vex"), person("01a-mai", "Mai")], "lastMessageId": null })); let g = a.where_is(GANG).expect("a group"); rest(&mut a); a.asks(); a.live(); (a, To::One(vex), g)
}
fn me(a: &App) -> String { a.house.rooms[0].id.clone() }
fn call(chat: &str, who: &[&str], rings: &[&str]) -> Value { json!({ "channelId": chat, "participants": who, "ringing": rings, "startedAt": MS, "media": who.iter().map(|w| json!({ "userId": w, "sessionId": "s", "tracks": [], "muted": false, "deafened": false, "video": false, "screen": false, "joinedAt": 1 })).collect::<Vec<_>>() }) }
fn rings(a: &mut App, chat: &str) { let i = me(a); let mut d = call(chat, &["01a-vex"], &[&i]); d["callerId"] = json!("01a-vex"); say(a, "CALL_RING", d); rest(a); }
fn words(a: &mut App) -> String { a.frame(); a.spoken().into_iter().map(|s| s.words).collect::<Vec<_>>().join(" | ") }
fn told(a: &mut App) -> Option<Value> { a.frame(); a.live().map(|l| serde_json::to_value(&l).expect("says it")) }
fn page(a: &mut App, v: Value) { a.live_said(&v.to_string()); rest(a); }

#[test] fn a_friend_calls_and_one_press_answers() {
    for size in BOTH {
        let (mut a, vex, _) = here(size); a.act(Act::Tab(Place::Feed)); rest(&mut a); let i = me(&a); let mut d = call(CHAT, &["01a-vex"], &[&i]); d["callerId"] = json!("01a-vex"); say(&mut a, "CALL_RING", d); assert!(a.asks().iter().any(|x| matches!(x, Ask::Ring { who, .. } if who == "Vex")), "{size:?}: whoever looks elsewhere is told"); rest(&mut a);
        let w = words(&mut a); assert!(w.contains("Vex") && w.contains("กำลังโทรหาคุณ"), "{size:?}: {w}"); assert!(a.together.page); assert_eq!(told(&mut a).expect("told")["ring"], "in", "it is heard");
        for act in [Act::Be(Do::In(vex)), Act::Be(Do::No)] { let h = a.hits.iter().find(|h| h.act == act).expect("there"); assert!(h.half[0] >= 22.0 && h.half[1] >= 22.0 && h.c[0] + h.half[0] <= a.w && h.c[1] - h.half[1] >= a.together.roof, "{size:?}: as large as a thumb, and in the window"); }
        press(&mut a, Act::Be(Do::In(vex))); let t = told(&mut a).expect("told"); assert_eq!((&t["ring"], &t["call"]["id"], &t["call"]["crew"]), (&json!(""), &json!(CHAT), &json!(false))); assert_eq!(a.chat.or(a.pop), Some(vex), "{size:?}: and their chat is open"); assert!(!words(&mut a).contains("กำลังโทรหาคุณ"));
        page(&mut a, json!({ "t": "state", "state": call(CHAT, &["01a-vex", &i], &[]) })); page(&mut a, json!({ "t": "call", "id": CHAT, "status": "on" })); page(&mut a, json!({ "t": "mine", "mic": "on", "cam": "off", "screen": "off" })); assert!(spot(&a, Act::Be(Do::Out)).is_some()); assert!(words(&mut a).contains("วางสาย"));
        say(&mut a, "CALL_END", json!({ "channelId": CHAT })); rest(&mut a); assert!(a.together.mine.is_none() && words(&mut a).contains("จบแล้ว"), "{size:?}: they hung up");
    }
}
/// The screen of a computer cannot be read as wide as an upright phone: on its side the phone shows nothing else.
#[test] fn a_screen_somebody_shows_fills_a_phone_on_its_side() {
    let (mut a, vex, _) = here(BOTH[1]); a.touch.on = true; let i = me(&a); let To::One(v) = vex else { panic!() }; a.act(Act::Open(vex)); rest(&mut a); press(&mut a, Act::Be(Do::In(vex))); page(&mut a, json!({ "t": "call", "id": CHAT, "status": "on" })); let mut d = call(CHAT, &[&i, "01a-vex"], &[]); d["media"][1]["screen"] = json!(true); page(&mut a, json!({ "t": "state", "state": d }));
    let at = |a: &App| a.together.panes.iter().find(|p| p.kind == "screen").map(|p| p.at); let side = |a: &mut App| { a.resize(750.0, 402.0, 3.0, [0.0, 21.0]); rest(a); a.frame(); }; let up = |a: &mut App| { a.resize(402.0, 874.0, 3.0, [62.0, 34.0]); rest(a); a.frame(); };
    side(&mut a); assert!(a.takes_all().is_none(), "nothing of it has come yet"); up(&mut a);
    page(&mut a, json!({ "t": "pics", "shapes": { "01a-vex:screen": 1.6 } })); a.frame(); let was = at(&a).expect("it is seen"); press(&mut a, Act::Be(Do::Big(v, true))); assert!(words(&mut a).contains("แนวนอน"), "a press says how it gets larger");
    side(&mut a); assert_eq!(a.takes_all(), Some(vex)); let q = at(&a).expect("it is seen"); assert!(q[2] * q[3] > was[2] * was[3] * 1.8 && (q[2] / q[3] - 1.6).abs() < 0.02 && q[0] >= 0.0 && q[0] + q[2] <= 750.0 && q[1] >= 0.0 && q[1] + q[3] <= 402.0, "{was:?} {q:?}"); assert_eq!(a.together.panes.len(), 1);
    let w = words(&mut a); assert!(w.contains("วางสาย") && w.contains("ปิดไมค์"), "{w}"); for h in a.hits.iter().filter(|h| matches!(h.act, Act::Be(_))) { assert!(h.c[1] - h.half[1] >= q[1] + q[3] - 1.0 && h.c[0] + h.half[0] <= 750.0, "{:?} is not under the picture", h.act); }
    up(&mut a); assert!(a.takes_all().is_none() && at(&a).is_some(), "and upright the talk is there again");
}
/// What scrolls under the tabs, or lies under whoever calls, is not part of their names for whoever listens.
#[test] fn what_lies_under_a_bar_is_not_read_out_with_it() {
    for clear in [false, true] { for (place, open) in [(Place::Feed, "กำลังโทรหาคุณ"), (Place::Chats, "กำลังโทรหาคุณ"), (Place::Crews, "กำลังโทรหาคุณ")] {
        let (mut a, _, _) = here(BOTH[1]); a.has_glass(clear); a.house.own.keys.glass = clear; a.house.own.member.on = clear; a.act(Act::Tab(place)); rest(&mut a); rings(&mut a, CHAT);
        let v = a.spoken(); let s = v.iter().find(|s| s.words.contains(open)).expect("called"); assert!(s.words.starts_with("Vex"), "{place:?}: {}", s.words);
        for down in 0..24 { a.wheel(200.0, 500.0, 0.0, -37.0, 0); a.frame(); let v = a.spoken(); for s in v.iter().filter(|s| s.kind == "tab" && s.at[1] > 760.0) { let mut w = s.words.split(", "); assert!(["หน้าแรก", "ปัดดู", "แก๊ง", "แชท", "เพื่อน"].contains(&w.next().expect("a name")), "{place:?} {down}: {}", s.words); assert!(w.all(|x| x.chars().all(|c| c.is_ascii_digit() || c == '+') || x == "มีคนรออยู่"), "{place:?} {down}: {}", s.words); } }
    } }
}
#[test] fn not_now_is_said_to_the_server_and_whoever_gives_up_is_gone() {
    for size in BOTH {
        let (mut a, vex, gang) = here(size); rings(&mut a, CHAT); a.asks(); let v = press(&mut a, Act::Be(Do::No)); let c = calls(&v); assert_eq!((c[0].1.as_str(), c[0].2.as_str()), ("POST", format!("/api/calls/{CHAT}/decline").as_str())); assert!(!words(&mut a).contains("กำลังโทรหาคุณ")); assert_eq!(told(&mut a).expect("told")["ring"], "");
        rings(&mut a, CHAT); say(&mut a, "CALL_END", json!({ "channelId": CHAT })); rest(&mut a); assert!(spot(&a, Act::Be(Do::No)).is_none(), "{size:?}: they gave up"); assert!(spot(&a, Act::Be(Do::In(vex))).is_none() || a.can_begin(vex));
        // answered on another machine of yours
        rings(&mut a, GANG); assert!(words(&mut a).contains("โทรเข้ากลุ่ม")); let i = me(&a); say(&mut a, "CALL_UPDATE", call(GANG, &["01a-vex", &i], &["01a-mai"])); rest(&mut a); assert!(spot(&a, Act::Be(Do::No)).is_none(), "{size:?}");
        // and nobody says anything any more
        say(&mut a, "CALL_END", json!({ "channelId": GANG })); rings(&mut a, GANG); for _ in 0..800 { a.tick(0.05); } a.frame(); assert!(spot(&a, Act::Be(Do::No)).is_none(), "{size:?}: it does not ring for ever"); let _ = gang;
    }
}
#[test] fn it_does_not_ring_for_whom_it_should_not() {
    let (mut a, vex, gang) = here(BOTH[1]); let To::One(i) = vex else { panic!() }; a.house.rooms[i].bond = Bond::Blocked; rings(&mut a, CHAT); assert!(spot(&a, Act::Be(Do::No)).is_none(), "whom one has blocked"); a.house.rooms[i].bond = Bond::Friend;
    let To::Many(g) = gang else { panic!() }; a.house.groups[g].far = true; rings(&mut a, GANG); assert!(spot(&a, Act::Be(Do::No)).is_none(), "a group that waits for a yes"); a.house.groups[g].far = false;
    a.carries(false); rings(&mut a, CHAT); assert!(spot(&a, Act::Be(Do::No)).is_none() && words(&mut a).contains("รับได้บนเว็บ"), "where nothing can be heard it says where"); a.carries(true);
    // the app is opened while it rings: what the server says of the calls there are is enough
    let me = me(&a); a.calls_are(&[call(CHAT, &["01a-vex"], &[&me])]); rest(&mut a); assert!(spot(&a, Act::Be(Do::In(vex))).is_some());
}
#[test] fn one_calls_from_the_head_of_a_chat() {
    for size in BOTH {
        let (mut a, vex, gang) = here(size); for to in [vex, gang] {
            a.act(Act::Open(to)); rest(&mut a); let id = a.chat_of(to).expect("known"); a.asks(); press(&mut a, Act::Be(Do::In(to))); let t = told(&mut a).expect("told"); assert_eq!((&t["call"]["id"], &t["call"]["crew"]), (&json!(id), &json!(false))); let i = me(&a); let all: Vec<&str> = if to == vex { vec!["01a-vex"] } else { vec!["01a-vex", "01a-mai"] };
            page(&mut a, json!({ "t": "state", "state": call(&id, &[&i], &all) })); page(&mut a, json!({ "t": "call", "id": id, "status": "on" })); page(&mut a, json!({ "t": "mine", "mic": "on", "cam": "off", "screen": "off" })); assert_eq!(told(&mut a).expect("told")["ring"], "out"); let w = words(&mut a); assert!(w.contains("กำลังเรียก") && w.contains("Vex"), "{size:?}: {w}"); assert_eq!(a.together.mine.as_ref().map(|m| m.on), Some(On::Here));
            // nobody picks up
            say(&mut a, "CALL_END", json!({ "channelId": id })); rest(&mut a); assert!(words(&mut a).contains("ไม่มีคนรับ"), "{size:?}"); press(&mut a, Act::Be(Do::Read)); assert!(a.can_begin(to));
        }
    }
}
#[test] fn a_screen_is_shown_and_what_one_hears_with_is_chosen() {
    for size in BOTH {
        let (mut a, vex, _) = here(size); a.act(Act::Open(vex)); rest(&mut a); page(&mut a, json!({ "t": "up", "screen": true })); press(&mut a, Act::Be(Do::In(vex))); let i = me(&a); page(&mut a, json!({ "t": "state", "state": call(CHAT, &[&i, "01a-vex"], &[]) })); page(&mut a, json!({ "t": "call", "id": CHAT, "status": "on" })); page(&mut a, json!({ "t": "mine", "mic": "on", "cam": "off", "screen": "off" })); a.live();
        press(&mut a, Act::Be(Do::Share)); assert_eq!(told(&mut a).expect("told")["call"]["screen"], true); page(&mut a, json!({ "t": "mine", "mic": "on", "cam": "off", "screen": "on" })); assert!(words(&mut a).contains("คุณแชร์หน้าจออยู่"), "{size:?}"); page(&mut a, json!({ "t": "mine", "mic": "on", "cam": "off", "screen": "off" })); assert_eq!(told(&mut a).expect("told")["call"]["screen"], false, "stopped by the system's own button");
        assert!(spot(&a, Act::Be(Do::Gear)).is_none(), "nothing to choose"); page(&mut a, json!({ "t": "gear", "mics": ["Built-in", "AirPods"], "outs": ["Speakers", "AirPods", "A display with a very long name that goes on and on"] })); press(&mut a, Act::Be(Do::Gear)); assert!(words(&mut a).contains("AirPods")); press(&mut a, Act::Be(Do::By(0, 1))); let t = told(&mut a).expect("told"); assert_eq!((&t["call"]["by"]["mic"], &t["call"]["by"]["out"]), (&json!("AirPods"), &json!("")), "{size:?}");
        for h in a.hits.iter().filter(|h| matches!(h.act, Act::Be(_))) { assert!(h.c[0] - h.half[0] >= 0.0 && h.c[0] + h.half[0] <= a.w + 0.5, "{size:?}: {:?} is in the window", h.act); }
    }
}
#[test] fn how_a_call_went_stands_in_the_chat() {
    let (mut a, vex, _) = here(BOTH[0]); a.act(Act::Open(vex)); let mut n = 0; for (by, end, t) in [("01a-vex", Value::Null, "Vex โทร"), ("01a-vex", json!({ "answered": true, "talked": 12 * 60_000, "joined": ["01a-me"], "declined": [], "why": "ended" }), "คุยกัน 12 นาที"), ("01a-vex", json!({ "answered": false, "talked": 0, "joined": [], "declined": [], "why": "no_answer" }), "Vex โทรมา คุณไม่ได้รับ")] {
        n += 1; say(&mut a, "MESSAGE_CREATE", json!({ "id": format!("0190bbbb-0000-7000-8000-{n:012}"), "channelId": CHAT, "authorId": by, "content": "", "embed": { "type": "call", "at": MS, "end": end }, "createdAt": MS + n })); rest(&mut a); let w = a.house.talk(vex).last().expect("said").text.clone(); assert!(w.contains(t), "{w}"); }
    say(&mut a, "MESSAGE_CREATE", json!({ "id": "0190bbbb-0000-7000-8000-000000000099", "channelId": CHAT, "authorId": "01a-vex", "content": "", "embed": { "type": "watch", "session": "w", "video": "x", "title": "Big Buck Bunny", "by": null }, "createdAt": MS + 9 })); assert_eq!(a.house.talk(vex).last().expect("said").text, "Vex ชวนดู Big Buck Bunny"); let _ = show::Kind::Watch;
}
#[test] fn when_one_of_two_hangs_up_it_is_over_for_both_and_a_group_talks_on() {
    for size in BOTH {
        let (mut a, vex, gang) = here(size); let i = me(&a); for to in [vex, gang] {
            let id = a.chat_of(to).expect("known"); a.act(Act::Open(to)); rest(&mut a); press(&mut a, Act::Be(Do::In(to))); page(&mut a, json!({ "t": "call", "id": id, "status": "on" })); page(&mut a, json!({ "t": "state", "state": call(&id, &[&i, "01a-vex"], &[]) }));
            // they loaded their page once more: gone for a moment, and back
            a.live_said(&json!({ "t": "state", "state": call(&id, &[&i], &[]) }).to_string()); for _ in 0..40 { a.tick(0.05); } assert_eq!(words(&mut a).contains("อีกคนวางสายแล้ว"), to == vex, "{size:?}"); a.live_said(&json!({ "t": "state", "state": call(&id, &[&i, "01a-vex"], &[]) }).to_string()); for _ in 0..100 { a.tick(0.05); } assert!(a.in_call(to));
            a.live_said(&json!({ "t": "state", "state": call(&id, &[&i], &[]) }).to_string()); for _ in 0..100 { a.tick(0.05); } assert_eq!(a.in_call(to), to == gang, "{size:?}"); a.be(Do::Out); rest(&mut a);
        }
    }
}
#[test] fn made_large_is_larger_and_your_own_face_alone_stays_small() {
    for size in BOTH {
        let (mut a, vex, _) = here(size); let i = me(&a); a.act(Act::Open(vex)); rest(&mut a); press(&mut a, Act::Be(Do::In(vex))); page(&mut a, json!({ "t": "call", "id": CHAT, "status": "on" })); let mut d = call(CHAT, &[&i, "01a-vex"], &[]); page(&mut a, json!({ "t": "state", "state": d.clone() })); press(&mut a, Act::Be(Do::Cam)); page(&mut a, json!({ "t": "mine", "mic": "on", "cam": "on", "screen": "off" })); a.frame();
        let wide = |a: &App, who: &str| a.together.panes.iter().find(|p| p.who == who).map_or(0.0, |p| p.at[2]); assert!(wide(&a, &i) > 60.0 && wide(&a, &i) < 230.0, "{size:?}: {}", wide(&a, &i));
        d["media"][1]["video"] = json!(true); page(&mut a, json!({ "t": "state", "state": d })); a.frame(); let was = wide(&a, "01a-vex"); let To::One(v) = vex else { panic!() }; press(&mut a, Act::Be(Do::Big(v, false))); rest(&mut a); a.frame(); assert!(wide(&a, "01a-vex") > was * 1.2, "{size:?}: {was} -> {}", wide(&a, "01a-vex")); assert!(wide(&a, &i) < wide(&a, "01a-vex") * 0.5);
    }
}
#[test] fn what_was_done_together_is_one_line_until_it_is_pressed() {
    let (mut a, vex, _) = here(BOTH[1]); a.act(Act::Open(vex)); let end = |t: i64| json!({ "answered": true, "talked": t * 60_000, "joined": ["01a-me"], "declined": [], "why": "ended" }); let say_call = |a: &mut App, n: i64, e: Value| say(a, "MESSAGE_CREATE", json!({ "id": format!("0190bbbb-0000-7000-8000-{n:012}"), "channelId": CHAT, "authorId": "01a-vex", "content": "", "embed": { "type": "call", "at": MS, "end": e }, "createdAt": MS + n * 1000 }));
    say_call(&mut a, 1, end(3)); rest(&mut a); assert!(!a.hits.iter().any(|h| matches!(h.act, Act::Be(Do::Each(..)))), "one is one line"); for (n, t) in [(2, 5), (3, 5), (4, 12)] { say_call(&mut a, n, end(t)); } rest(&mut a);
    let act = a.hits.iter().find_map(|h| matches!(h.act, Act::Be(Do::Each(..))).then_some(h.act)).expect("they can be opened"); let high = |a: &App| a.hits.iter().filter(|h| matches!(h.act, Act::Be(Do::Each(..)))).count(); assert_eq!(high(&a), 1); let Act::Be(Do::Each(to, k)) = act else { panic!() }; assert!(to == vex && a.house.talk(vex)[k].did == 1);
    assert_eq!(a.being(Do::Each(to, k)).as_deref(), Some("ดูทีละอย่าง")); press(&mut a, act); assert_eq!(a.being(Do::Each(to, k)).as_deref(), Some("ย่อเป็นบรรทัดเดียว")); press(&mut a, act); assert_eq!(a.being(Do::Each(to, k)).as_deref(), Some("ดูทีละอย่าง"));
    // whatever else was done goes into the same line; a call one missed stays by itself until something comes after it
    let did = |a: &mut App, n: i64, e: Value| say(a, "MESSAGE_CREATE", json!({ "id": format!("0190bbbb-0000-7000-8000-{n:012}"), "channelId": CHAT, "authorId": "01a-vex", "content": "", "embed": e, "createdAt": MS + n * 1000 }));
    did(&mut a, 10, json!({ "type": "watch", "src": "yt", "title": "a film" })); did(&mut a, 11, json!({ "type": "watch", "src": "ug", "title": "a song" })); did(&mut a, 12, json!({ "type": "portal" })); rest(&mut a); assert_eq!(high(&a), 1); assert!(words(&mut a).contains("โทร 4 ครั้ง, ดู 1 ครั้ง, ฟัง 1 ครั้ง, เปิดเว็บ 1 ครั้ง"), "{:?}", words(&mut a));
    let missed = json!({ "type": "call", "at": MS, "end": { "answered": false, "talked": 0, "joined": [], "declined": [], "why": "missed" } }); did(&mut a, 20, missed); rest(&mut a); assert!(words(&mut a).contains("คุณไม่ได้รับ") && words(&mut a).contains("โทร 4 ครั้ง")); did(&mut a, 21, json!({ "type": "portal" })); rest(&mut a); assert!(!words(&mut a).contains("คุณไม่ได้รับ") && words(&mut a).contains("โทร 5 ครั้ง"));
    // something was said between them: that is where a line ends
    say(&mut a, "MESSAGE_CREATE", json!({ "id": "0190bbbb-0000-7000-8000-000000000090", "channelId": CHAT, "authorId": "01a-vex", "content": "ถึงบ้านแล้ว", "createdAt": MS + 90_000 })); say_call(&mut a, 95, end(1)); rest(&mut a); assert_eq!(high(&a), 1);
}
#[test] fn what_an_older_warren_kept_is_asked_for_once_more() {
    let (a, vex, _) = here(BOTH[1]); let To::One(i) = vex else { panic!() }; let mut h = a.house.clone(); let id = |n: i64| format!("0190bbbb-0000-7000-8000-{n:012}"); let m = |id: String, state: State| Msg { id, state, when: MS, text: "x".into(), ..Msg::default() }; h.heard = 0; h.rooms[i].talk = vec![m(id(1), State::Said), m("m-1".into(), State::Said), m(id(2), State::Failed)];
    h.afresh(super::super::net::theirs); assert_eq!(h.rooms[i].talk.iter().map(|m| m.id.clone()).collect::<Vec<_>>(), ["m-1".to_string(), id(2)]); h.rooms[i].talk.push(m(id(3), State::Said)); h.afresh(super::super::net::theirs); assert_eq!(h.rooms[i].talk.len(), 3, "once");
}
#[test] fn a_screen_that_has_not_come_is_no_large_black_box() {
    for size in BOTH {
        let (mut a, vex, _) = here(size); let i = me(&a); a.act(Act::Open(vex)); rest(&mut a); press(&mut a, Act::Be(Do::In(vex))); page(&mut a, json!({ "t": "call", "id": CHAT, "status": "on" })); let mut d = call(CHAT, &[&i, "01a-vex"], &[]); d["media"][1]["screen"] = json!(true); page(&mut a, json!({ "t": "state", "state": d })); a.frame();
        let wide = |a: &App| a.together.panes.iter().find(|p| p.kind == "screen").map_or(0.0, |p| p.at[2]); let was = wide(&a); assert!(was > 60.0 && was <= 232.0, "{size:?}: {was}"); page(&mut a, json!({ "t": "pics", "shapes": { "01a-vex:screen": 1.6 } })); rest(&mut a); a.frame(); assert!(wide(&a) > was * 1.2, "{size:?}: {was} -> {}", wide(&a));
    }
}
#[test] fn who_it_would_be_with_never_lies_on_what_is_told_there() {
    for (w, h) in [(1470.0, 849.0), (1470.0, 560.0), (1470.0, 420.0), (402.0, 874.0), (402.0, 560.0), (402.0, 440.0), (402.0, 360.0)] { for days in [1, 3] { for group in [false, true] {
        let (mut a, one, g) = here((w, h)); let to = if group { g } else { one }; for i in 0..days { a.house.talk_mut(to).push(Msg { id: format!("n{i}"), note: true, did: 1, text: "Vex โทร".into(), when: MS - i64::from(days - i) * 86_400_000, ..Msg::default() }); } a.act(Act::Open(to)); rest(&mut a); a.frame();
        let all = a.spoken(); let told: Vec<_> = all.iter().filter(|s| s.words.contains("โทร") && s.kind == "words" || s.words.contains("เมื่อวาน")).collect(); assert!(!told.is_empty(), "{w}x{h}: what is told is there"); let hi = all.iter().find(|s| !s.id.starts_with("Open(") && (s.words.contains("ยังไม่เคยคุยกัน") || s.words.contains("รอข้อความ"))); if h > 840.0 { assert!(hi.is_some(), "{w}x{h} {group}: {:?}", all.iter().map(|s| (s.id.as_str(), s.words.as_str())).collect::<Vec<_>>()); }
        if let Some(hi) = hi { for t in told { assert!(hi.at[1] + hi.at[3] <= t.at[1] + 2.0 || t.at[1] + t.at[3] <= hi.at[1] + 2.0, "{w}x{h}, {days} days: {:?} lies on {:?}", hi, t); } }
    } } }
}
/// Round 53: whoever showed their screen saw nothing of it, and not who saw it.
#[test] fn whoever_shows_their_screen_sees_it_where_the_others_do_and_who_sees_it() {
    for size in BOTH {
        let (mut a, vex, _) = here(size); a.act(Act::Open(vex)); rest(&mut a); page(&mut a, json!({ "t": "up", "screen": true })); press(&mut a, Act::Be(Do::In(vex))); let i = me(&a); let is = |a: &mut App, on: bool, watches: Option<Value>| { let mut d = call(CHAT, &[&i, "01a-vex"], &[]); d["media"][0]["screen"] = json!(on); if let Some(w) = watches { d["media"][1]["watches"] = w; } page(a, json!({ "t": "state", "state": d })); }; is(&mut a, false, None); page(&mut a, json!({ "t": "call", "id": CHAT, "status": "on" })); let mine = |a: &mut App, screen: &str, shows: Value| page(a, json!({ "t": "mine", "mic": "on", "cam": "off", "screen": screen, "shows": shows })); mine(&mut a, "off", Value::Null); a.live();
        // the system asks which: that is said, and one may think better of it
        press(&mut a, Act::Be(Do::Share)); rest(&mut a); assert!(words(&mut a).contains("เลือกว่าจะให้คนอื่นเห็นอะไร"), "{size:?}"); let place = |a: &mut App| { a.frame(); a.together.panes.iter().find(|p| p.kind == "screen" && p.who == a.house.rooms[0].id).map(|p| p.at) }; let first = place(&mut a).expect("its place stands there from the press on"); assert!(first[2] > size.0 * 0.3, "{size:?}: {first:?}"); mine(&mut a, "asking", Value::Null); a.notice = None; mine(&mut a, "off", Value::Null); assert!(!a.sharing() && a.notice.is_none(), "{size:?}: whoever closed the question knows"); assert!(place(&mut a).is_none());
        // it is there: large, whole, named, and marked as yours
        press(&mut a, Act::Be(Do::Share)); mine(&mut a, "asking", json!({ "as": "window", "name": "ใบงาน", "still": false, "held": false })); assert!(!words(&mut a).contains(LIVE), "{size:?}: nothing comes yet"); assert!(words(&mut a).contains("กำลังส่งภาพไป") && place(&mut a) == Some(first), "{size:?}: and it does not jump when the picture comes"); page(&mut a, json!({ "t": "pics", "shapes": { format!("{i}:screen"): 1.6 } })); mine(&mut a, "on", json!({ "as": "window", "name": "ใบงาน", "still": false, "held": false })); is(&mut a, true, None); a.together.new = true; let t = told(&mut a).expect("told"); let p = t["panes"].as_array().expect("some").iter().find(|p| p["who"] == json!(i) && p["kind"] == "screen").cloned().expect("a place for your own screen"); assert!(p["whole"] == true && p["at"][2].as_f64().expect("wide") > (size.0 as f64 * 0.3), "{size:?}: {p}");
        let w = words(&mut a); assert!(w.contains(LIVE) && w.contains("คุณแชร์ “ใบงาน” อยู่") && w.contains("หน้าจอของ คุณ") && w.contains("คนในสายเห็นได้"), "{size:?}: {w}"); is(&mut a, true, Some(json!([]))); assert!(words(&mut a).contains("ตอนนี้ยังไม่มีใครเปิดดู")); is(&mut a, true, Some(json!([i.clone()]))); let w = words(&mut a); assert!(w.contains("Vex เห็นอยู่"), "{size:?}: {w}");
        // all of it: what stands here is a still, and says so; and what stands still for the others is said too
        mine(&mut a, "on", json!({ "as": "screen", "name": "", "still": true, "held": false })); let w = words(&mut a); assert!(w.contains("คุณแชร์ทั้งหน้าจออยู่") && w.contains("ภาพนิ่ง คนอื่นเห็นสด") && !w.contains(LIVE), "{size:?}: a still is not live: {w}"); mine(&mut a, "on", json!({ "as": "window", "name": "", "still": false, "held": true })); let w = words(&mut a); assert!(w.contains("คนอื่นเห็นภาพล่าสุด") && !w.contains(LIVE), "{size:?}: {w}");
        // something else instead: asked for once more, and the first goes on meanwhile
        a.live(); press(&mut a, Act::Be(Do::Swap)); let t = told(&mut a).expect("told"); assert_eq!((&t["call"]["screen"], &t["call"]["swap"]), (&json!(true), &json!(1)));
        // smaller, and large again
        press(&mut a, Act::Be(Do::Big(0, true))); let small = size.0 < 760.0; if !small { assert!(!a.is_big(0, true), "{size:?}"); press(&mut a, Act::Be(Do::Big(0, true))); assert!(a.is_big(0, true)); }
        // looking at something else: one still knows, and can stop
        a.act(Act::Tab(Place::Feed)); rest(&mut a); assert!(words(&mut a).contains("กำลังแชร์อยู่") && spot(&a, Act::Be(Do::Share)).is_some(), "{size:?}"); a.act(Act::Open(vex)); rest(&mut a);
        // the system's own button, or the window was closed
        a.notice = None; mine(&mut a, "off", Value::Null); assert!(!a.sharing() && a.notice.as_ref().is_some_and(|t| t.0 == "หยุดแชร์แล้ว"), "{size:?}"); is(&mut a, false, None); assert!(!words(&mut a).contains("คุณแชร์"));
        for h in a.hits.iter().filter(|h| matches!(h.act, Act::Be(_))) { assert!(h.c[0] - h.half[0] >= 0.0 && h.c[0] + h.half[0] <= a.w + 0.5, "{size:?}: {:?} is in the window", h.act); }
    }
}
/// How the small red word beside a screen is spoken.
const LIVE: &str = ", สด";
#[test] fn somebodys_screen_is_large_by_itself_and_a_second_one_waits_beside_it() {
    for size in BOTH {
        let (mut a, _, gang) = here(size); let i = me(&a); a.act(Act::Open(gang)); rest(&mut a); press(&mut a, Act::Be(Do::In(gang))); page(&mut a, json!({ "t": "call", "id": GANG, "status": "on" })); page(&mut a, json!({ "t": "mine", "mic": "on", "cam": "on", "screen": "off" })); let is = |a: &mut App, vex: bool, mai: bool, held: bool| { let mut d = call(GANG, &[&i, "01a-vex", "01a-mai"], &[]); for (k, on) in [(1, vex), (2, mai)] { d["media"][k]["screen"] = json!(on); d["media"][k]["video"] = json!(true); } d["media"][2]["held"] = json!(held); page(a, json!({ "t": "state", "state": d })); }; let (vex, mai) = (who(&a, "01a-vex"), who(&a, "01a-mai"));
        is(&mut a, false, false, false); assert!(!a.is_big(mai, true)); is(&mut a, false, true, false); assert!(!a.is_big(mai, true), "{size:?}: nothing of it is here yet"); page(&mut a, json!({ "t": "pics", "shapes": { "01a-vex:screen": 1.6, "01a-mai:screen": 1.6 } })); assert!(a.is_big(mai, true)); assert!(words(&mut a).contains("หน้าจอของ Mai, สด")); is(&mut a, true, true, true); assert!(a.is_big(mai, true) && words(&mut a).contains("หน้าจอของ Mai, หยุดนิ่งอยู่"), "{size:?}: a second one does not push it aside");
        press(&mut a, Act::Be(Do::Big(vex, true))); assert!(a.is_big(vex, true)); press(&mut a, Act::Be(Do::Big(vex, true))); assert!(!a.is_big(vex, true) && !a.is_big(mai, true), "{size:?}: put down is put down"); is(&mut a, true, true, false); assert!(!a.is_big(mai, true)); is(&mut a, false, false, false); is(&mut a, true, false, false); assert!(a.is_big(vex, true), "{size:?}: and another one later is large again");
    }
}
