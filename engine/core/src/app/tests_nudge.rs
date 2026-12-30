//! Nudges: where they are, that the chat shakes, and how often.
use super::*;
use super::with_somebody::{BOTH, with_vex};
use super::super::account::{About, Desk, Do as Deed};

const NUDGE: &str = "/api/channels/c-vex/nudge";
fn sent(v: &[Ask]) -> Vec<u32> { calls(v).into_iter().filter(|c| c.1 == "POST" && c.2 == NUDGE).map(|c| c.0).collect() }
fn moves(a: &App, to: To) -> bool { a.shakes() && (0..12).any(|_| a.shaking(to) != [0.0; 2]) }
fn lines(a: &App, to: To) -> Vec<String> { a.house.talk(to).iter().filter(|m| m.note).map(|m| m.text.clone()).collect() }
fn theirs(id: &str, by: &str, when: i64) -> Value { let mut m = message(id, by, "", when); m["embed"] = json!({ "type": "nudge" }); m }
fn now(a: &App) -> i64 { a.now() }
fn soon(a: &mut App) { for _ in 0..4 { a.tick(1.0 / 60.0); } a.frame(); }

#[test] fn it_is_in_the_dots_and_on_the_card_of_whoever_one_writes_with() {
    for size in BOTH {
        let (mut a, to) = with_vex(size); let To::One(i) = to else { panic!() }; a.act(Act::Desk(Deed::Open(Desk::More(About::Room(i))))); rest(&mut a); let v = press(&mut a, Act::Desk(Deed::Nudge(to))); assert_eq!(sent(&v).len(), 1, "{size:?}"); assert!(a.over.is_none()); assert_eq!(lines(&a, to), ["คุณสะกิดเขา"]); a.answer(sent(&v)[0], 200, r#"{"ok":true,"cooldownMs":10000}"#);
        // the server's own line is the same one
        let t = now(&a); say(&mut a, "MESSAGE_CREATE", theirs("0190aaaa-0000-7000-8000-000000000010", "01a-me", t)); assert_eq!(lines(&a, to), ["คุณสะกิดเขา"]); assert!(a.house.talk(to).last().unwrap().id.starts_with("0190aaaa"));
        // and their face, pressed in the talk
        for _ in 0..11 { rest(&mut a); } a.act(Act::Who(i)); rest(&mut a); let v = press(&mut a, Act::Desk(Deed::Nudge(to))); assert_eq!(sent(&v).len(), 1, "{size:?}: on their card"); assert!(a.near.who.is_none());
    }
}
#[test] fn the_chat_shakes_and_not_again_before_ten_seconds() {
    for size in BOTH {
        let (mut a, to) = with_vex(size); a.act(Act::Desk(Deed::Nudge(to))); assert_eq!(sent(&a.asks()).len(), 1); soon(&mut a); assert!(moves(&a, to), "{size:?}"); rest(&mut a); assert!(!a.shakes() && a.shaking(to) == [0.0; 2], "once");
        a.act(Act::Desk(Deed::Nudge(to))); assert!(sent(&a.asks()).is_empty()); assert!(a.notice.as_ref().is_some_and(|n| n.0.starts_with("เพิ่งสะกิดไป อีก ")), "{:?}", a.notice); assert_eq!(lines(&a, to).len(), 1); for _ in 0..8 { rest(&mut a); } a.act(Act::Desk(Deed::Nudge(to))); let q = sent(&a.asks()); assert_eq!(q.len(), 1);
        // the server knows better: another machine of yours was first
        a.answer(q[0], 429, r#"{"error":{"code":"nudge_cooldown","message":"x"}}"#); assert_eq!(lines(&a, to).len(), 1, "{size:?}: nobody was nudged, and no line says so"); assert_eq!(a.notice.as_ref().map(|n| n.0.as_str()), Some("เพิ่งสะกิดไป รอแป๊บนึง"));
    }
}
#[test] fn theirs_shakes_what_is_open_and_is_told_of_when_it_is_not() {
    for size in BOTH {
        let (mut a, to) = with_vex(size); let t = now(&a); say(&mut a, "MESSAGE_CREATE", theirs("0190aaaa-0000-7000-8000-000000000011", "01a-vex", t)); soon(&mut a); assert!(moves(&a, to), "{size:?}"); assert_eq!(lines(&a, to), ["Vex สะกิดคุณ"]); rest(&mut a);
        // an old one, that comes when the line is back, shakes nothing
        let t = now(&a) - 60_000; say(&mut a, "MESSAGE_CREATE", theirs("0190aaaa-0000-7000-8000-000000000012", "01a-vex", t)); assert!(!a.shakes());
        a.act(Act::Tab(Place::Feed)); rest(&mut a); a.toast = None; a.asks(); let t = now(&a); say(&mut a, "MESSAGE_CREATE", theirs("0190aaaa-0000-7000-8000-000000000013", "01a-vex", t)); assert!(!a.shakes() && a.toast.is_some(), "{size:?}"); assert!(a.asks().iter().any(|x| matches!(x, Ask::Ring { text, .. } if text.contains("สะกิดคุณ"))));
        // whoever wants none of it has the line and nothing else
        a.act(Act::Open(to)); rest(&mut a); a.asks(); a.act(Act::Desk(Deed::Shakes(false))); let c = calls(&a.asks()).pop().expect("kept"); assert_eq!((c.2.as_str(), &c.3), ("/api/me/settings", &json!({ "appTheme": { "nudges": "off" } }))); let t = now(&a); say(&mut a, "MESSAGE_CREATE", theirs("0190aaaa-0000-7000-8000-000000000014", "01a-vex", t)); assert!(!a.shakes()); assert_eq!(lines(&a, to).len(), 4);
    }
}
#[test] fn a_group_has_it_and_a_talk_of_a_crew_has_not() {
    for (w, h) in BOTH {
        let mut a = open(sample(), w, h); let g = a.talks().into_iter().find(|t| matches!(t, To::Many(_))).expect("a group"); let To::Many(k) = g else { panic!() }; a.act(Act::Open(g)); rest(&mut a); a.act(Act::Desk(Deed::Open(Desk::More(About::Crowd(k))))); rest(&mut a); press(&mut a, Act::Desk(Deed::Nudge(g))); assert_eq!(lines(&a, g).last().map(String::as_str), Some("คุณสะกิดทุกคน"), "{w}");
        let a = super::crews_by_hand::with(json!([]), false); let t = a.where_is(&a.house.crews[0].talks[0].id).expect("known"); assert!(!a.can_nudge(t));
    }
}
#[test] fn it_can_be_kept_from_shaking_where_one_is_told_of_things() {
    let (mut a, _) = with_vex(BOTH[0]); a.show(Place::Settings(settings::Set::Bell)); a.settings_are(&json!({ "hush": [] })); rest(&mut a); press(&mut a, Act::Desk(Deed::Shakes(false))); assert!(a.nudges.off); press(&mut a, Act::Desk(Deed::Shakes(true))); assert!(!a.nudges.off);
    a.settings_are(&json!({ "appTheme": { "nudges": "off" } })); assert!(a.nudges.off, "what was chosen in the old chat holds here");
}
