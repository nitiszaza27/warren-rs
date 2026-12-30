//! What is said in a crew's talks and in groups: whom it calls, where its links lead, and what is told of the crew itself.
use super::*;
use super::crews_by_hand::{crew, sent, with};
use super::super::account::{About, Desk, Do as Deed};

const TALK: &str = "0190cccc-0000-7000-8000-000000000001";
/// As wide as a Mac's window, and a phone.
const BOTH: [(f32, f32); 2] = [(1470.0, 849.0), (402.0, 874.0)];

#[test] fn a_crew_can_be_told_about_and_nobody_is_blocked_with_it() {
    for (w, h) in BOTH {
        let mut a = with(json!(["post"]), false); a.resize(w, h, 2.0, [0.0; 2]); a.act(Act::Desk(Deed::Open(Desk::Tell(About::Crew(0))))); rest(&mut a); a.asks();
        assert!(a.spoken().iter().any(|s| s.words.contains("คนในแก๊งจะไม่รู้")), "{w}: who hears of it is said"); assert!(spot(&a, Act::Desk(Deed::Also)).is_none(), "nobody is blocked with a crew");
        press(&mut a, Act::Desk(Deed::Reason(1))); let c = calls(&press(&mut a, Act::Desk(Deed::Send))).pop().expect("sent"); assert_eq!((c.1.as_str(), c.2.as_str()), ("POST", "/api/reports")); assert_eq!((&c.3["target"], &c.3["block"]), (&json!({ "kind": "crew", "crewId": "cr-1", "userId": "01a-vex" }), &json!(false)));
        a.answer(c.0, 200, r#"{"ok":true}"#); rest(&mut a); assert!(a.over.is_none() && a.in_crew("cr-1"), "one is still in it"); assert_eq!(a.notice.as_ref().map(|n| n.0.as_str()), Some("ขอบคุณที่บอก เราจะเข้าไปดู"), "it does not say that it is gone");
    }
}

/// In a talk of the crew, with these messages from Vex in it.
fn talking(can: Value, owner: bool, (w, h): (f32, f32), said: &[(&str, Value)]) -> (App, To) {
    let mut a = with(can, owner); a.resize(w, h, 2.0, [0.0; 2]); a.net.site = "http://localhost:5180".into(); let to = a.where_is(TALK).expect("known"); a.act(Act::Open(to)); let c = calls(&shell(&mut a)).into_iter().find(|c| c.2.starts_with(&format!("/api/channels/{TALK}/messages"))).expect("read").0;
    let all: Vec<Value> = said.iter().enumerate().map(|(n, (t, more))| { let mut m = json!({ "id": format!("0190dddd-0000-7000-8000-00000000000{n}"), "channelId": TALK, "authorId": "01a-vex", "content": t, "createdAt": 1_700_000_100_000i64 + n as i64, "by": { "user": person("01a-vex", "Vex") } }); for (k, v) in more.as_object().into_iter().flatten() { m[k] = v.clone(); } m }).collect();
    a.answer(c, 200, &json!({ "messages": all }).to_string()); rest(&mut a); (a, to)
}

#[test] fn the_link_into_a_crew_is_a_card_and_opens_in_here() {
    for size in BOTH {
        let url = "https://warren.watsocial.net/crew/abc123"; let (mut a, to) = talking(json!(["post"]), false, size, &[(url, json!({})), ("มาดิ http://localhost:5180/crew/gone99 เร็ว", json!({})), ("https://example.com/crew/abc123", json!({}))]);
        rest(&mut a); let c = calls(&shell(&mut a)); let ask = |c: &[(u32, String, String, Value)], p: &str| c.iter().find(|c| c.2 == p).map(|c| c.0); let (one, two) = (ask(&c, "/api/crew-invites/abc123").expect("asked"), ask(&c, "/api/crew-invites/gone99").expect("asked")); assert_eq!(c.iter().filter(|c| c.2.starts_with("/api/crew-invites/")).count(), 2, "somebody else's address is not ours: {c:?}");
        let mut k = crew(json!([]), false); (k["id"], k["name"], k["me"], k["rooms"], k["handle"]) = (json!("cr-9"), json!("วงใต้สะพาน"), Value::Null, json!([]), json!("under")); a.answer(one, 200, &json!({ "crew": k }).to_string()); a.answer(two, 404, r#"{"error":{"code":"not_found","message":"x"}}"#); rest(&mut a);
        let said: Vec<String> = a.spoken().into_iter().map(|s| s.words).collect(); assert!(said.iter().any(|s| s.contains("วงใต้สะพาน") && s.contains("12")), "{size:?}: its name and how many: {said:#?}"); assert!(said.iter().any(|s| s.contains("ใช้ไม่ได้แล้ว")), "a dead one says so: {said:#?}");
        a.asks(); let asks = press(&mut a, Act::Link(to, 0)); assert!(!asks.iter().any(|x| matches!(x, Ask::Open { .. })), "it does not leave the app"); assert!(calls(&asks).iter().any(|c| c.2 == "/api/crew-invites/abc123"), "{asks:?}");
        let asks = press(&mut a, Act::Link(to, 2)); assert!(asks.contains(&Ask::Open { url: "https://example.com/crew/abc123".into() }), "{asks:?}");
    }
}
#[test] fn an_address_of_ours_is_one_only_where_the_app_has_a_place_for_it() {
    let mut a = inside(); a.net.site = "http://10.0.0.5:5170".into(); for (u, p) in [("https://warren.watsocial.net/@kit", Some("/@kit")), ("http://10.0.0.5:5170/app/p/9", Some("/app/p/9")), ("https://warren.watsocial.net/privacy", None), ("https://warren.watsocial.net", None), ("https://warren.watsocial.net.evil.test/crew/a", None), ("http://10.0.0.5:51709/crew/a", None), ("https://warren.watsocial.net/register?next=/app", None)] { assert_eq!(a.ours(u), p, "{u}"); }
}
#[test] fn names_are_offered_while_one_is_typed_and_what_is_chosen_is_written() {
    for size in BOTH {
        let (mut a, to) = talking(json!(["post"]), false, size, &[("ว่าไง", json!({}))]); a.act(Act::Type("talk")); shell(&mut a); a.typed("ไง @", false); rest(&mut a); let vex = who(&a, "01a-vex"); assert!(spot(&a, Act::Call(naming::Whom::Person(vex))).is_some(), "{size:?}: whoever spoke here");
        let c = calls(&shell(&mut a)); let c = c.iter().find(|c| c.2.contains("/people?")).expect("the others are asked for").clone(); assert_eq!(c.2, format!("/api/crews/cr-1/people?q=&room={TALK}")); a.answer(c.0, 200, &json!({ "people": [{ "user": person("01a-may", "Maywa"), "ranks": [], "joinedAt": 1 }], "here": 1 }).to_string()); a.typed("ไง @wa", false); rest(&mut a);
        let may = who(&a, "01a-may"); assert!(spot(&a, Act::Call(naming::Whom::Person(vex))).is_none()); let asks = press(&mut a, Act::Call(naming::Whom::Person(may))); assert!(!asks.contains(&Ask::Blur), "one goes on writing"); let h = a.house.rooms[may].handle.clone(); assert_eq!(a.text("talk"), format!("ไง @{h} ")); rest(&mut a); assert!(!a.names_open());
        // return takes the first one, and only then sends
        a.typed("@ve", false); rest(&mut a); let n = a.house.talk(to).len(); a.typed("@ve", true); assert_eq!((a.house.talk(to).len(), a.text("talk")), (n, format!("@{} ", a.house.rooms[vex].handle))); let t = a.text("talk"); a.typed(&t, true); assert_eq!(a.house.talk(to).len(), n + 1); assert_eq!(a.house.talk(to).last().map(|m| m.calls.clone()), Some(vec![a.house.rooms[vex].handle.to_lowercase()]), "and it stands out at once");
        // nobody of that name, or somebody who does not want to choose: it is sent as it is
        a.typed("me@example @nobody", false); assert!(!a.names_open()); a.typed("@v", false); a.key("escape"); assert!(!a.names_open()); a.typed("@ve", false); assert!(a.names_open(), "with the next letter it is asked again");
    }
}
#[test] fn everybody_is_called_only_by_whoever_may_and_the_others_hear_why() {
    let see = |a: &App| spot(a, Act::Call(naming::Whom::Everybody)).is_some(); let (mut a, _) = talking(json!(["post"]), false, BOTH[1], &[]); a.act(Act::Type("talk")); shell(&mut a); a.typed("@ทุก", false); rest(&mut a); assert!(!see(&a)); assert!(a.spoken().iter().any(|s| s.words.contains("เฉพาะยศที่มีสิทธิ์นี้")), "{:#?}", a.spoken());
    // (a rank that few have may be called by anybody)
    a.typed("@ผู้", false); rest(&mut a); assert!(spot(&a, Act::Call(naming::Whom::Rank(0))).is_some()); assert_eq!(a.calls_out(a.chat.expect("open"), "@ผู้ดูแล @ทุกคน"), ["ผู้ดูแล"]);
    let (mut a, _) = talking(json!(["post", "all"]), false, BOTH[1], &[]); a.act(Act::Type("talk")); shell(&mut a); a.typed("@", false); rest(&mut a); assert!(see(&a)); press(&mut a, Act::Call(naming::Whom::Everybody)); assert_eq!(a.text("talk"), "@ทุกคน ");
}
#[test] fn what_calls_somebody_stands_out_and_what_only_looks_like_it_does_not() {
    let (a, to) = talking(json!(["post"]), false, BOTH[0], &[("@me @vex @ทุกคน", json!({ "calls": ["me", "vex"], "named": true })), ("@ทุกคน", json!({})), ("@everyone", json!({ "calls": ["ทุกคน", "everyone", "สมาชิก"], "named": true }))]);
    let of = |k: usize| { let m = &a.house.talk(to)[k]; let c = a.calls_in(to, m); crate::words::called(&m.text, &c).into_iter().map(|x| (c[x.1].word.clone(), c[x.1].you)).collect::<Vec<_>>() };
    let me = a.house.rooms[0].handle.to_lowercase(); assert_eq!(me, "me"); assert_eq!(of(0), [("me".into(), true), ("vex".into(), false)]); assert_eq!(of(1), []); assert_eq!(of(2), [("everyone".into(), true)]);
}
#[test] fn in_a_group_everybody_in_it_can_be_called() {
    for size in BOTH {
        let mut a = inside(); a.resize(size.0, size.1, 2.0, [0.0; 2]); say(&mut a, "CHANNEL_CREATE", json!({ "id": "0190aaaa-0000-7000-8000-0000000000aa", "type": "group", "name": "us", "members": [person("01a-vex", "Vex"), person("01a-me", "Me")], "lastMessageId": "" })); let g = a.house.groups.iter().position(|g| g.name == "us").expect("a group"); let to = To::Many(g);
        a.act(Act::Open(to)); shell(&mut a); a.act(Act::Type("talk")); shell(&mut a); a.typed("@v", false); rest(&mut a); let vex = who(&a, "01a-vex"); press(&mut a, Act::Call(naming::Whom::Person(vex))); let t = a.text("talk"); a.typed(&t, true); let m = a.house.talk(to).last().expect("said").clone(); let c = a.calls_in(to, &m); assert_eq!(crate::words::called(&m.text, &c).len(), 1);
        assert!(!sent(&mut a).iter().any(|c| c.1.contains("/people")), "a group is all here");
    }
}
#[test] fn a_name_is_found_where_it_is_one() {
    use crate::words::{Call, called}; let c = |w: &str| Call { word: w.into(), shown: w.into(), you: false }; let all = [c("ann"), c("ann_b"), c("ผู้ดูแล")]; let at = |t: &str| called(t, &all).into_iter().map(|x| (t[x.0].to_string(), x.1)).collect::<Vec<_>>();
    assert_eq!(at("@Ann, @ann_b! @annie a@ann @ผู้ดูแลครับ"), [("@Ann".into(), 0), ("@ann_b".into(), 1), ("@ผู้ดูแล".into(), 2)]);
}
#[test] fn a_refusal_from_a_crew_says_what_it_is() {
    use super::super::desk::refusal; let of = |code: &str, about: Value| refusal(&json!({ "error": { "code": code, "about": about } })).expect(code);
    for c in ["crew_hushed", "crew_not_in", "crew_may_not", "crew_above", "crew_more", "crew_slow", "crew_owner_only"] { of(c, Value::Null); } let stranger = of("not_yet", Value::Null); assert!(stranger.contains("จนกว่าเขาจะตอบ")); for a in ["crew_link", "new_link", "new"] { let t = of("not_yet", json!(a)); assert!(t.contains("บัญชีของคุณยังใหม่") && !t.contains("เขาจะตอบ"), "{t}"); }
}
#[test] fn under_a_post_of_a_crew_there_is_no_field_for_whoever_may_not_write() {
    for size in BOTH { for (what, says) in [("in", None), ("quiet", Some("คุณถูกให้เงียบไว้ถึง")), ("out", Some("เข้าแก๊งก่อน"))] {
        let mut a = with(json!(["post"]), false); a.resize(size.0, size.1, 2.0, [0.0; 2]); let when = a.now(); a.house.posts.push(Post { id: "0190eeee-0000-7000-8000-000000000001".into(), by: "01a-vex".into(), text: "ซ้อมวันเสาร์".into(), crew: "cr-1".into(), when, ..Post::default() });
        let k = &mut a.house.crews[0]; match what { "quiet" => k.me.as_mut().expect("in").hushed = when + 600_000, "out" => k.me = None, _ => {} } let k = a.house.posts.len() - 1; a.act(Act::Post(k)); rest(&mut a); shell(&mut a); rest(&mut a);
        assert_eq!(spot(&a, Act::Type("note")).is_some(), says.is_none(), "{what} at {size:?}"); assert_eq!(a.spoken().iter().any(|s| s.words.contains("พูดก่อนเลย")), says.is_none(), "nobody is asked to say what they may not"); if let Some(t) = says { assert!(a.spoken().iter().any(|s| s.words.contains(t)), "{what} at {size:?}: {:#?}", a.spoken()); }
    } }
}
#[test] fn whoever_keeps_the_peace_makes_quiet_from_what_was_said() {
    use account::{About, Desk, Do as Deed}; use crews::Do;
    let one = |ranks: Value, until: i64| json!({ "user": person("01a-vex", "Vex"), "ranks": ranks, "owner": false, "hushedUntil": until, "here": true });
    for size in BOTH { for (can, theirs, may) in [(json!(["post", "keep"]), json!([]), true), (json!(["post", "keep"]), json!(["r-1"]), false), (json!(["post"]), json!([]), false)] {
        let mut a = with(can, false); a.resize(size.0, size.1, 2.0, [0.0; 2]); a.house.crews[0].me.as_mut().expect("in").ranks = vec![]; let keeper = a.house.crews[0].me.as_ref().expect("in").can.iter().any(|c| c == "keep"); if may { let k = &mut a.house.crews[0]; k.me.as_mut().expect("in").ranks = vec!["r-1".into()]; }
        let to = a.where_is("0190cccc-0000-7000-8000-000000000001").expect("known"); a.act(Act::Open(to)); shell(&mut a); say(&mut a, "MESSAGE_CREATE", json!({ "id": "0190cccc-0000-7000-8000-0000000000a1", "channelId": "0190cccc-0000-7000-8000-000000000001", "authorId": "01a-vex", "content": "ขายของ", "createdAt": 1_700_000_100_000i64, "by": { "user": person("01a-vex", "Vex") } })); rest(&mut a); a.asks();
        let k = a.house.talk(to).iter().position(|m| m.text == "ขายของ").expect("said"); a.act(Act::Menu(to, k)); rest(&mut a); let asked = calls(&a.asks()).into_iter().find(|c| c.2.contains("/people?q=")); assert_eq!(asked.is_some(), keeper, "only whoever could do something with it asks"); if let Some(c) = asked { a.answer(c.0, 200, &json!({ "people": [one(theirs, 0)], "after": null }).to_string()); }
        let who = a.house.find("01a-vex").expect("met"); press(&mut a, Act::Desk(Deed::Open(Desk::More(About::Said(to, k))))); rest(&mut a); let hour = Act::Crew(Do::Hush(0, who, 60)); assert_eq!(spot(&a, hour).is_some(), may, "at {size:?}"); if !may { continue; }
        assert!(a.spoken().iter().any(|s| s.words == "ให้เงียบ 1 ชั่วโมง"), "{:#?}", a.spoken()); let c = calls(&press(&mut a, hour)).into_iter().find(|c| c.1 == "PATCH").expect("asked"); assert_eq!((c.2.as_str(), &c.3["hushMinutes"]), ("/api/crews/cr-1/people/01a-vex", &json!(60)));
        let until = a.now() + 3_600_000; a.answer(c.0, 200, &json!({ "person": one(json!([]), until) }).to_string()); rest(&mut a); assert!(a.over.is_none()); assert!(a.notice.as_ref().is_some_and(|n| n.0.starts_with("Vex ต้องเงียบถึง")), "{:?}", a.notice);
        // the next time it is the way back
        a.act(Act::Menu(to, k)); rest(&mut a); press(&mut a, Act::Desk(Deed::Open(Desk::More(About::Said(to, k))))); rest(&mut a); assert!(spot(&a, hour).is_none() && spot(&a, Act::Crew(Do::Hush(0, who, 0))).is_some());
    } }
}
#[test] fn what_is_chosen_about_a_crew_is_heard_as_chosen() {
    use crews::{Do, Part}; for size in BOTH {
        let mut a = with(json!(["post", "invite", "rooms", "tidy", "keep", "ranks"]), true); a.resize(size.0, size.1, 2.0, [0.0; 2]);
        // (further down on a phone, under all the years there are)
        let on = |a: &mut App, d: Do| { rest(a); let id = format!("{:?}", Act::Crew(d)); for _ in 0..12 { if a.spoken().iter().any(|s| s.id == id) { break; } a.wheel(a.w * 0.6, a.h * 0.6, 0.0, -90.0, 0); rest(a); } a.spoken().into_iter().find(|s| s.id == id).map(|s| s.on) };
        a.act(Act::Crew(Do::Part(0, Part::Front))); assert_eq!((on(&mut a, Do::How(1)), on(&mut a, Do::How(0))), (Some(true), Some(false)), "at {size:?}"); a.act(Act::Crew(Do::How(0))); assert_eq!((on(&mut a, Do::How(1)), on(&mut a, Do::How(0))), (Some(false), Some(true)));
        a.act(Act::Crew(Do::Part(0, Part::Talk(1)))); assert_eq!((on(&mut a, Do::Every(false)), on(&mut a, Do::Every(true)), on(&mut a, Do::Who(true, 0))), (Some(true), Some(false), Some(true)));
        a.act(Act::Crew(Do::Part(0, Part::Menu))); assert_eq!((on(&mut a, Do::Notify(0, 1)), on(&mut a, Do::Notify(0, 0))), (Some(true), Some(false)));
    }
}
