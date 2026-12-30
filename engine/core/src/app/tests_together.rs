//! Talking out loud in a crew: with a pretend server, and a pretend page in place of the one that carries sound.
use super::*;
use super::crews_by_hand::with;
use super::super::{crews::Do as Crew, together::{Do, Mic, On}};

const TALK: &str = "0190cccc-0000-7000-8000-000000000001";
const HALL: &str = "0190cccc-0000-7000-8000-000000000002";
const BOTH: [(f32, f32); 2] = [(1470.0, 849.0), (402.0, 874.0)];
/// In a crew, in a window like this one, in an app that can carry sound.
fn here((w, h): (f32, f32)) -> (App, To) { let mut a = with(json!(["post"]), false); a.resize(w, h, 2.0, if w < 760.0 { [62.0, 34.0] } else { [0.0; 2] }); a.carries(true); a.together.page = true; a.live(); let to = a.where_is(TALK).expect("known"); rest(&mut a); a.asks(); (a, to) }
fn seen(a: &mut App, room: &str, who: &[(&str, &str)]) { let v: Vec<Value> = who.iter().map(|w| person(w.0, w.1)).collect(); say(a, "CREW_CALL", json!({ "crewId": "cr-1", "roomId": room, "call": if v.is_empty() { Value::Null } else { json!({ "n": v.len(), "since": MS - 12 * 60_000, "who": v }) } })); rest(a); }
/// The call itself, as whoever is in it hears of it. (`who`, muted, only listens)
fn state(who: &[(&str, bool, bool)]) -> Value { json!({ "channelId": TALK, "crewId": "cr-1", "startedAt": MS, "ringing": [], "participants": who.iter().map(|w| w.0).collect::<Vec<_>>(), "people": who.iter().map(|w| person(w.0, w.0.trim_start_matches("01a-"))).collect::<Vec<_>>(),
    "media": who.iter().map(|w| { let mut m = json!({ "userId": w.0, "sessionId": "s", "tracks": [], "muted": w.1, "deafened": false, "video": false, "screen": false, "joinedAt": 1 }); if w.2 { m["listens"] = json!(true); } m }).collect::<Vec<_>>() }) }
/// The way in where nobody talks yet is behind the sofa in the head; where somebody does, it stands beside them.
fn go_in(a: &mut App, to: To) -> Vec<Ask> { let sofa = Act::Show(super::super::show::Do::Sofa(to)); a.frame(); if spot(a, Act::Be(Do::In(to))).is_none() && spot(a, sofa).is_some() { press(a, sofa); rest(a); } press(a, Act::Be(Do::In(to))) }
fn sofa(a: &App, to: To) -> bool { spot(a, Act::Show(super::super::show::Do::Sofa(to))).is_some() }
fn page(a: &mut App, v: Value) { a.live_said(&v.to_string()); rest(a); }
fn told(a: &mut App) -> Option<Value> { a.live().map(|l| serde_json::to_value(&l).expect("says it")) }
fn words(a: &mut App) -> String { a.spoken().into_iter().map(|s| s.words).collect::<Vec<_>>().join(" | ") }
/// Come in, and the page has reached the others.
fn come(a: &mut App, to: To) { a.act(Act::Open(to)); rest(a); go_in(a, to); a.live(); let me = a.house.rooms[0].id.clone(); page(a, json!({ "t": "call", "id": TALK, "status": "joining" })); page(a, json!({ "t": "state", "state": state(&[("01a-vex", false, false), (&me, false, false)]) })); page(a, json!({ "t": "call", "id": TALK, "status": "on" })); page(a, json!({ "t": "mine", "mic": "on", "cam": "off" })); a.asks(); a.live(); }

#[test] fn the_first_one_comes_in_by_the_button_over_the_talk_and_the_page_is_told_once() {
    for size in BOTH {
        let (mut a, to) = here(size); a.act(Act::Open(to)); rest(&mut a); assert!(told(&mut a).is_none(), "nobody is in a call: nothing to say");
        go_in(&mut a, to); let t = told(&mut a).expect("told"); let me = a.house.rooms[0].id.clone(); assert_eq!((&t["call"]["id"], &t["call"]["turn"], &t["call"]["me"], &t["call"]["crew"], &t["call"]["mic"], &t["call"]["state"]), (&json!(TALK), &json!(1), &json!(me), &json!(true), &json!(true), &Value::Null)); assert!(told(&mut a).is_none(), "the same is not said twice"); rest(&mut a);
        assert!(words(&mut a).contains("กำลังเข้าไป"), "{size:?}: that it is on its way is said"); assert!(!sent_calls(&mut a), "what is about calls goes over the page and never from here");
        assert!(spot(&a, Act::Be(Do::In(to))).is_none() && spot(&a, Act::Be(Do::Out)).is_some() && spot(&a, Act::Be(Do::Mic)).is_some());
        page(&mut a, json!({ "t": "state", "state": state(&[(&me, false, false)]) })); page(&mut a, json!({ "t": "call", "id": TALK, "status": "on" })); page(&mut a, json!({ "t": "mine", "mic": "on", "cam": "off" })); assert_eq!(a.together.mine.as_ref().map(|m| (m.on, m.mic)), Some((On::Here, Mic::On))); assert!(words(&mut a).contains("ใครว่างก็เข้ามา"), "alone: that the crew sees it");
        press(&mut a, Act::Be(Do::Out)); assert_eq!(told(&mut a).expect("told")["call"], Value::Null); assert!(a.together.calls.is_empty() && { rest(&mut a); sofa(&a, to) }, "and one may come in again");
        a.act(Act::Be(Do::In(to))); assert_eq!(told(&mut a).expect("told")["call"]["turn"], 2, "it is another coming in");
    }
}
fn sent_calls(a: &mut App) -> bool { calls(&a.asks()).iter().any(|c| c.2.contains("/calls/")) }
#[test] fn whoever_is_talking_is_seen_from_every_place_of_the_crew() {
    for size in BOTH {
        let (mut a, to) = here(size); seen(&mut a, TALK, &[("01a-vex", "Vex"), ("01a-mai", "Mai")]); a.act(Act::Tab(Place::Crews)); rest(&mut a); let w = words(&mut a); assert!(w.contains("Vex กับ Mai คุยเสียงกันอยู่"), "{size:?}: among the crews: {w}"); assert!(a.crews_heard() < 3, "nobody is called by it");
        a.act(Act::Crew(Crew::To(0))); rest(&mut a); let w = words(&mut a); assert!(w.contains("Vex กับ Mai"), "{size:?}: on its front: {w}"); assert!(spot(&a, Act::Be(Do::In(to))).is_some());
        a.act(Act::Open(to)); rest(&mut a); let w = words(&mut a); assert!(w.contains("Vex กับ Mai") && w.contains("12 นาที"), "{size:?}: in the talk: {w}"); assert!(a.toast.is_none() && !a.asks().iter().any(|k| matches!(k, Ask::Ring { .. } | Ask::Tick)), "nothing rings, and no phone shakes");
        seen(&mut a, TALK, &[]); assert!(!words(&mut a).contains("Mai")); assert!(sofa(&a, to), "the way to begin is back");
        a.carries(false); a.frame(); assert!(!sofa(&a, to) && spot(&a, Act::Be(Do::In(to))).is_none(), "an app that cannot has no button");
        seen(&mut a, TALK, &[("01a-vex", "Vex")]); assert!(spot(&a, Act::Be(Do::In(to))).is_none() && words(&mut a).contains("Vex"));
    }
}
#[test] fn who_is_heard_who_is_not_and_the_microphone() {
    for size in BOTH {
        let (mut a, to) = here(size); come(&mut a, to); page(&mut a, json!({ "t": "loud", "who": ["01a-vex"] })); assert!(a.together_on(0.016), "it moves while somebody is heard"); page(&mut a, json!({ "t": "loud", "who": [] })); assert!(!a.together_on(0.016), "and then stands still");
        assert!(a.mic_on()); press(&mut a, Act::Be(Do::Mic)); assert_eq!(told(&mut a).expect("told")["call"]["mic"], false); assert!(!a.mic_on()); let said = a.spoken(); assert!(said.iter().any(|s| s.words.contains("เปิดไมค์") && !s.on), "{size:?}: its button says so");
        // that is how one comes into the next one, also after the app was closed
        press(&mut a, Act::Be(Do::Out)); let h: House = serde_json::from_str(&a.saved()).expect("reads"); assert!(h.account.expect("signed in").mum); a.act(Act::Be(Do::In(to))); assert_eq!(told(&mut a).expect("told")["call"]["mic"], false);
        page(&mut a, json!({ "t": "mine", "mic": "listen", "cam": "off" })); page(&mut a, json!({ "t": "call", "id": TALK, "status": "on" })); assert!(spot(&a, Act::Be(Do::Mic)).is_none(), "whoever only listens has no microphone"); assert!(words(&mut a).contains("ฟังได้อย่างเดียว"));
    }
}
#[test] fn why_nothing_is_heard_is_said_in_words() {
    for size in BOTH {
        let (mut a, to) = here(size); come(&mut a, to); page(&mut a, json!({ "t": "mine", "mic": "denied", "cam": "off" })); assert!(words(&mut a).contains("ใช้ไมค์")); assert!(press(&mut a, Act::Be(Do::Allow("mic"))).contains(&Ask::Allow { what: "mic" }), "to where it is changed"); page(&mut a, json!({ "t": "mine", "mic": "none", "cam": "off" })); assert!(words(&mut a).contains("ไม่มีไมค์"));
        page(&mut a, json!({ "t": "mine", "mic": "on", "cam": "off" })); page(&mut a, json!({ "t": "call", "id": TALK, "status": "again" })); assert!(words(&mut a).contains("สัญญาณหลุด"));
        for (why, t) in [("net", "ต่อเน็ตไม่ติด"), ("call_full", "เต็มแล้ว"), ("calls_resting", "ครบแล้ว"), ("replaced", "อีกเครื่อง"), ("something new", "ต่อเน็ตไม่ติด")] { a.act(Act::Be(Do::In(to))); a.live(); page(&mut a, json!({ "t": "call", "id": TALK, "status": "off", "why": why })); let w = words(&mut a); assert!(a.together.mine.is_none() && w.contains(t), "{size:?} {why}: {w}"); assert!(spot(&a, Act::Be(Do::In(to))).is_some(), "and one can try again"); }
        assert!(told(&mut a).is_some_and(|t| t["call"].is_null()), "the page is not left thinking otherwise"); press(&mut a, Act::Be(Do::Read)); assert!(!words(&mut a).contains("ต่อเน็ตไม่ติด"));
        // a word about a call that is not the one you are in changes nothing
        come(&mut a, to); page(&mut a, json!({ "t": "call", "id": HALL, "status": "off", "why": "net" })); assert!(a.together.mine.is_some());
    }
}
#[test] fn the_call_goes_along_wherever_you_look() {
    for size in BOTH {
        let (mut a, to) = here(size); come(&mut a, to); assert!(spot(&a, Act::Be(Do::There)).is_none(), "it is in front of you"); let roof = a.safe[0];
        for p in [Place::Feed, Place::Chats, Place::People, Place::Crews, Place::Page(1), Place::Settings(settings::Set::List)] { a.show(p); rest(&mut a); assert!(spot(&a, Act::Be(Do::There)).is_some() && spot(&a, Act::Be(Do::Out)).is_some() && spot(&a, Act::Be(Do::Mic)).is_some(), "{size:?} {p:?}"); if size.0 < 760.0 { assert!(a.safe[0] > roof, "{p:?}: it has room of its own and covers nothing"); } }
        a.resize(size.0, size.1 - 40.0, 2.0, if size.0 < 760.0 { [62.0, 34.0] } else { [0.0; 2] }); rest(&mut a); if size.0 < 760.0 { assert_eq!(a.safe[0], roof + a.strip_high()); }
        press(&mut a, Act::Be(Do::There)); rest(&mut a); assert_eq!((a.place, a.chat), (Place::Crew(0), Some(to))); assert_eq!(a.safe[0], roof, "and the room is given back"); a.show(Place::Feed); rest(&mut a); press(&mut a, Act::Be(Do::Out)); rest(&mut a); assert!(a.together.mine.is_none() && a.safe[0] == roof && spot(&a, Act::Be(Do::There)).is_none());
    }
}
#[test] fn a_call_ends_with_what_it_was_in() {
    let (mut a, to) = here(BOTH[1]); come(&mut a, to); say(&mut a, "CREW_GONE", json!({ "id": "cr-1" })); rest(&mut a); assert!(a.together.mine.is_none() && a.together.calls.is_empty()); assert!(told(&mut a).is_some_and(|t| t["call"].is_null()));
    let (mut a, to) = here(BOTH[1]); come(&mut a, to); say(&mut a, "CALL_END", json!({ "channelId": TALK })); rest(&mut a); assert!(a.together.mine.is_none() && words(&mut a).contains("จบแล้ว"));
    let (mut a, to) = here(BOTH[1]); come(&mut a, to); a.leave(); rest(&mut a); assert!(a.together.mine.is_none() && told(&mut a).is_some_and(|t| t["call"].is_null()), "whoever signs out is out of it");
    // the crew is told anew while one is in it: what the call itself said stays
    let (mut a, to) = here(BOTH[1]); come(&mut a, to); say(&mut a, "CREW", json!({ "crew": super::crews_by_hand::crew(json!(["post"]), false) })); rest(&mut a); assert_eq!(a.together.calls[TALK].n, 2); let _ = to;
}
#[test] fn the_one_you_blocked_is_not_shown_and_many_fit() {
    for size in BOTH {
        let (mut a, to) = here(size); seen(&mut a, TALK, &[("01a-vex", "Vex"), ("01a-mai", "Mai")]); let i = who(&a, "01a-vex"); a.house.rooms[i].bond = Bond::Blocked; a.act(Act::Open(to)); rest(&mut a); let w = words(&mut a); assert!(!w.contains("Vex") && w.contains("Mai"), "{w}");
        let (mut a, to) = here(size); come(&mut a, to); let ids: Vec<String> = (0..25).map(|n| format!("01b-{n:02}")).collect(); let all: Vec<(&str, bool, bool)> = ids.iter().map(|i| (i.as_str(), true, false)).collect(); say(&mut a, "CALL_UPDATE", state(&all)); rest(&mut a); assert_eq!(told(&mut a).expect("the page hears of everybody")["call"]["state"]["participants"].as_array().map(|p| p.len()), Some(25));
        for keys in [0.0, 336.0] { a.keyboard(keys); a.frame(); let [x, y, w, h] = a.hits.iter().find(|h| h.act == Act::Pane(Pane::Circle)).map(|h| [h.c[0] - h.half[0], h.c[1] - h.half[1], h.half[0] * 2.0, h.half[1] * 2.0]).expect("a row"); assert!(x >= 0.0 && y >= a.top && x + w <= a.w - if size.0 > 760.0 || keys > 0.0 { 90.0 } else { 0.0 } && h <= 104.0, "{size:?}: {:?}", [x, y, w, h]); }
    }
}

/// The same, and these have their camera on.
fn seen_too(who: &[(&str, bool, bool)], cams: &[&str]) -> Value { let mut s = state(who); for m in s["media"].as_array_mut().expect("media") { if cams.contains(&m["userId"].as_str().expect("who")) { m["video"] = json!(true); } } s }
fn panes(a: &mut App) -> Vec<Value> { a.frame(); told(a).map_or(vec![], |t| t["panes"].as_array().expect("a list").clone()) }
fn box_of(p: &Value) -> [f32; 4] { std::array::from_fn(|k| p["at"][k].as_f64().expect("a number") as f32) }
#[test] fn whoever_turns_the_camera_on_is_seen_in_their_own_frame_and_the_page_knows_where() {
    for size in BOTH {
        let (mut a, to) = here(size); come(&mut a, to); let me = a.house.rooms[0].id.clone(); assert!(panes(&mut a).is_empty(), "nobody shows anything: no place is kept for it"); a.act(Act::Be(Do::Mic)); told(&mut a);
        page(&mut a, json!({ "t": "state", "state": seen_too(&[("01a-vex", false, false), (&me, false, false)], &["01a-vex"]) })); page(&mut a, json!({ "t": "pics", "shapes": { "01a-vex:video": 0.75 } })); let p = panes(&mut a); assert_eq!(p.len(), 1, "{size:?}"); let b = box_of(&p[0]);
        assert_eq!((&p[0]["who"], &p[0]["kind"], &p[0]["whole"]), (&json!("01a-vex"), &json!("video"), &json!(false))); assert!((b[2] / b[3] - 0.75).abs() < 0.03, "{size:?}: as tall as it comes: {b:?}"); assert!(b[0] >= 0.0 && b[1] > a.safe[0] && b[0] + b[2] <= size.0 && b[3] > 100.0, "{size:?}: {b:?}"); assert!(told(&mut a).is_none(), "said once, not in every frame"); a.frame(); assert!(told(&mut a).is_none());
        // yours: off until you turn it on
        press(&mut a, Act::Be(Do::Cam)); let t = told(&mut a).expect("told"); assert_eq!(t["call"]["cam"], "front"); assert!(a.cam_on() && t["panes"].as_array().expect("a list").len() == 2, "{size:?}: your place is there before the picture is"); let p = panes(&mut a); assert!(p.is_empty(), "nothing new to say");
        page(&mut a, json!({ "t": "mine", "mic": "on", "cam": "on" })); press(&mut a, Act::Be(Do::Mic)); let two = panes(&mut a); let (b, c) = (box_of(&two[0]), box_of(&two[1])); assert!(b[0] + b[2] <= c[0] || b[1] + b[3] <= c[1], "{size:?}: one beside the other: {b:?} {c:?}");
        // one larger than the other, and not any more
        let vex = a.house.find("01a-vex").expect("known"); press(&mut a, Act::Be(Do::Big(vex, false))); let two = panes(&mut a); let of = |w: &str| two.iter().find(|p| p["who"] == w).map(box_of).expect("both are there"); assert!(of("01a-vex")[3] > of(&me)[3] * 1.5, "{size:?}: {two:?}"); press(&mut a, Act::Be(Do::Big(vex, false)));
        // they lie over everything, so they are gone while something else does
        a.menu = Some((to, String::new())); a.frame(); assert!(a.together.panes.is_empty(), "{size:?}: under a menu"); a.menu = None; a.frame(); assert_eq!(a.together.panes.len(), 2); a.act(Act::Tab(Place::Feed)); rest(&mut a); assert!(a.together.panes.is_empty(), "{size:?}: somewhere else"); assert!(spot(&a, Act::Be(Do::Cam)).is_some(), "{size:?}: but the camera can be turned off from there"); press(&mut a, Act::Be(Do::Cam)); assert_eq!(told(&mut a).expect("told")["call"]["cam"], ""); rest(&mut a); assert!(spot(&a, Act::Be(Do::Cam)).is_none());
        // it does not stay on for the next time
        a.act(Act::Be(Do::Cam)); a.act(Act::Be(Do::Out)); a.act(Act::Be(Do::In(to))); assert_eq!(told(&mut a).expect("told")["call"]["cam"], "");
    }
}
#[test] fn a_camera_that_may_not_or_is_not_there_is_said() {
    for size in BOTH {
        let (mut a, to) = here(size); come(&mut a, to); press(&mut a, Act::Be(Do::Cam)); page(&mut a, json!({ "t": "mine", "mic": "on", "cam": "denied" })); assert!(words(&mut a).contains("ใช้กล้อง")); assert!(panes(&mut a).is_empty() && !a.cam_on()); assert!(press(&mut a, Act::Be(Do::Allow("cam"))).contains(&Ask::Allow { what: "cam" }));
        press(&mut a, Act::Be(Do::Cam)); page(&mut a, json!({ "t": "mine", "mic": "on", "cam": "off" })); assert!(!words(&mut a).contains("ใช้กล้อง"), "read, and gone"); press(&mut a, Act::Be(Do::Cam)); assert_eq!(told(&mut a).expect("told")["call"]["cam"], "front", "{size:?}: and asked once more"); page(&mut a, json!({ "t": "mine", "mic": "on", "cam": "none" })); assert!(words(&mut a).contains("ไม่มีกล้อง"));
        page(&mut a, json!({ "t": "mine", "mic": "listen", "cam": "off" })); assert!(spot(&a, Act::Be(Do::Cam)).is_none(), "whoever only listens is not seen either");
    }
}
fn wait(a: &mut App, s: f32) { let mut t = 0.0; while t < s { a.tick(0.05); a.frame(); t += 0.05; } }
/// Making the page stops the window for a moment, and it is a while until it can do something: so it is made before anybody comes in, while nothing moves, and stays.
#[test] fn the_page_is_there_before_it_is_needed_and_never_made_in_the_middle_of_a_movement() {
    let page = |a: &mut App| a.together.page;
    for size in BOTH {
        let fresh = || { let (mut a, to) = here(size); a.together.page = false; a.together.still = a.time; told(&mut a); (a, to) };
        // once the app has come to rest, wherever one is
        let (mut a, to) = fresh(); a.act(Act::Tab(Place::Feed)); wait(&mut a, 2.0); assert!(!page(&mut a), "{size:?}: it has only just begun"); wait(&mut a, 6.0); assert!(page(&mut a)); let t = told(&mut a).expect("told"); assert_eq!((&t["page"], &t["call"]), (&json!(true), &Value::Null)); wait(&mut a, 90.0); assert!(page(&mut a) && told(&mut a).is_none(), "{size:?}: and stays");
        // the system wants its memory back: it goes, and comes again only where somebody needs it
        a.live_said(r#"{"t":"short"}"#); assert_eq!(told(&mut a).expect("told")["page"], false); wait(&mut a, 20.0); assert!(!page(&mut a)); seen(&mut a, TALK, &[("01a-vex", "Vex")]); a.act(Act::Open(to)); a.tick(0.016); a.frame(); assert!(!page(&mut a), "{size:?}: not while it comes in"); wait(&mut a, 2.0); assert!(page(&mut a));
        // in a call it stays whatever the system wants
        a.act(Act::Be(Do::In(to))); told(&mut a); a.live_said(r#"{"t":"short"}"#); assert!(page(&mut a) && told(&mut a).is_none());
        // pressed before it was ready, and the window moves: the call waits for that, and says so
        let (mut a, to) = fresh(); a.act(Act::Tab(Place::Feed)); a.act(Act::Be(Do::In(to))); a.frame(); let t = told(&mut a).expect("told"); assert_eq!((&t["page"], &t["call"]), (&json!(false), &Value::Null)); assert!(words(&mut a).contains("กำลังเข้าไป"), "{size:?}"); wait(&mut a, 2.0); let t = told(&mut a).expect("told"); assert_eq!((&t["page"], &t["call"]["id"]), (&json!(true), &json!(TALK)));
        let (mut a, _) = fresh(); a.carries(false); wait(&mut a, 30.0); assert!(!page(&mut a), "a shell without it is never asked");
    }
}
/// From pressing until one is heard there is always a line that says what it waits for.
#[test] fn it_is_never_silent_about_why_it_is_silent() {
    for size in BOTH {
        let (mut a, to) = here(size); seen(&mut a, TALK, &[("01a-vex", "Vex")]); a.act(Act::Tab(Place::Crews)); rest(&mut a); assert!(words(&mut a).contains("Vex รอคุยอยู่"), "{size:?}: one alone does not talk with anybody"); a.act(Act::Open(to)); rest(&mut a); go_in(&mut a, to); let me = a.house.rooms[0].id.clone(); assert!(words(&mut a).contains("กำลังเข้าไป"));
        page(&mut a, json!({ "t": "call", "id": TALK, "status": "joining" })); page(&mut a, json!({ "t": "state", "state": state(&[("01a-vex", false, false), (&me, false, false)]) })); assert!(words(&mut a).contains("กำลังเข้าไป"), "{size:?}: in the list, and not there yet");
        page(&mut a, json!({ "t": "call", "id": TALK, "status": "on" })); assert!(words(&mut a).contains("กำลังเปิดไมค์"), "{size:?}: they are heard, you are not"); page(&mut a, json!({ "t": "mine", "mic": "on", "cam": "off" })); let w = words(&mut a); assert!(!w.contains("กำลังเปิด") && !w.contains("กำลังเข้าไป"), "{size:?}: {w}");
        press(&mut a, Act::Be(Do::Mic)); page(&mut a, json!({ "t": "mine", "mic": "off", "cam": "off" })); assert!(!words(&mut a).contains("กำลังเปิด"), "off because you turned it off");
    }
}

#[test] fn hearing_nobody_is_for_as_long_as_one_wants_and_everybody_can_see_it() {
    for size in BOTH {
        let (mut a, to) = here(size); come(&mut a, to); let me = a.house.rooms[0].id.clone(); assert!(!words(&mut a).contains("เลยไม่ได้ยินใคร"));
        press(&mut a, Act::Be(Do::Deaf)); let t = told(&mut a).expect("the page is told"); assert_eq!((&t["call"]["deaf"], &t["call"]["mic"]), (&json!(true), &json!(true)), "{size:?}: they are heard no more, and one is heard as before"); rest(&mut a); let w = words(&mut a); assert!(w.contains("คุณปิดเสียงไว้ เลยไม่ได้ยินใคร") && w.contains("กลับมาฟัง"), "{size:?}: why it is quiet stands there in words: {w}");
        press(&mut a, Act::Be(Do::Deaf)); assert_eq!(told(&mut a).expect("told")["call"]["deaf"], json!(false)); rest(&mut a); assert!(!words(&mut a).contains("เลยไม่ได้ยินใคร"));
        // somebody else does not hear: known of them, and never taken for one's own
        let mut s = state(&[("01a-vex", false, false), (&me, false, false)]); s["media"][0]["deafened"] = json!(true); page(&mut a, json!({ "t": "state", "state": s })); assert!(a.together.calls.values().any(|c| c.how.get("01a-vex").is_some_and(|h| h.deaf)) && !a.deafened());
        // it ends with the call
        press(&mut a, Act::Be(Do::Deaf)); press(&mut a, Act::Be(Do::Out)); rest(&mut a); come(&mut a, to); assert!(!a.deafened(), "{size:?}: the next call is heard");
    }
}
#[test] fn a_microphone_is_tried_where_it_is_chosen() {
    let (mut a, to) = here(BOTH[0]); come(&mut a, to); page(&mut a, json!({ "t": "gear", "mics": ["MacBook Pro Microphone"], "outs": [] })); press(&mut a, Act::Be(Do::Gear)); rest(&mut a); assert!(words(&mut a).contains("ลองไมค์"), "with one microphone only as well: {}", words(&mut a)); told(&mut a);
    press(&mut a, Act::Be(Do::Try)); assert_eq!(told(&mut a).expect("the page is told")["call"]["tries"], json!(true)); rest(&mut a); assert!(words(&mut a).contains("พูดอะไรสักคำ"));
    for v in [0.02, 0.05, 0.04] { page(&mut a, json!({ "t": "hears", "v": v })); } assert!(words(&mut a).contains("พูดอะไรสักคำ"), "a quiet room is not a voice"); for v in [0.4, 0.7, 0.5] { page(&mut a, json!({ "t": "hears", "v": v })); } let w = words(&mut a); assert!(w.contains("ได้ยินแล้ว") && !w.contains("พูดอะไรสักคำ"), "{w}");
    // closed with the place where it stands, and with the call; what still comes from the page then is nothing
    press(&mut a, Act::Be(Do::Gear)); assert_eq!(told(&mut a).expect("told")["call"]["tries"], json!(false)); page(&mut a, json!({ "t": "hears", "v": 0.9 })); assert_eq!(a.together.hear, 0.0); press(&mut a, Act::Be(Do::Gear)); rest(&mut a); press(&mut a, Act::Be(Do::Try)); press(&mut a, Act::Be(Do::Out)); assert!(!a.together.tries);
}
/// A guitar is not noise: said to the page, for this call only.
#[test] fn whoever_plays_is_heard_as_it_sounds() {
    let (mut a, to) = here(BOTH[0]); come(&mut a, to); page(&mut a, json!({ "t": "gear", "mics": ["MacBook Pro Microphone"], "outs": [] })); press(&mut a, Act::Be(Do::Gear)); rest(&mut a); told(&mut a);
    press(&mut a, Act::Be(Do::Plays)); assert_eq!(told(&mut a).expect("told")["call"]["plays"], json!(true)); assert!(a.notice.as_ref().is_some_and(|n| n.0.contains("หูฟัง"))); a.frame(); assert!(a.spoken().into_iter().any(|s| s.words == "เล่นดนตรี" && s.on), "and whoever listens hears that it is on");
    press(&mut a, Act::Be(Do::Plays)); assert_eq!(told(&mut a).expect("told")["call"]["plays"], json!(false)); press(&mut a, Act::Be(Do::Plays)); press(&mut a, Act::Be(Do::Out)); rest(&mut a); come(&mut a, to); assert!(!a.together.plays, "the next call is a voice again");
}
