//! Crews, used by hand and with a pretend server.
use super::*;
use super::super::crews::{Do, Part, Risk};

fn talk(id: &str, name: &str, say: Value, may: bool, named: u32) -> Value { json!({ "id": id, "name": name, "look": null, "see": null, "say": say, "slow": 0, "maySay": may, "unread": named > 0, "named": named, "muted": false, "last": { "id": "m0", "by": "01a-vex", "name": "Vex", "text": "มายัง", "at": 1_700_000_000_000i64 }, "lastReadMessageId": null, "here": [person("01a-vex", "Vex")] }) }
/// A crew you are in: `can` is what you may there.
pub(super) fn crew(can: Value, owner: bool) -> Value { json!({ "id": "cr-1", "handle": "nightowls", "name": "นกฮูก", "iconUrl": null, "year": "2007", "hue": 0, "members": 12, "about": "ไม่มีใครนอน", "join": "ask", "listed": true, "rules": ["อย่าปลุก"], "ownerId": "01a-vex", "here": 3, "faces": [person("01a-vex", "Vex")], "lastAt": 1_700_000_000_000i64,
    "ranks": [{ "id": "r-1", "name": "ผู้ดูแล", "colour": "#ff00aa", "can": ["post", "invite", "tidy", "keep"], "n": 1 }, { "id": "r-0", "name": "สมาชิก", "colour": null, "can": ["post", "invite"], "base": true, "n": 12 }],
    "rooms": [talk("0190cccc-0000-7000-8000-000000000001", "คุยเล่น", Value::Null, true, 0), talk("0190cccc-0000-7000-8000-000000000002", "ประกาศ", json!(["r-1"]), false, 0)], "me": { "ranks": [], "can": can, "owner": owner, "notify": "mentions" }, "asks": 2 }) }
pub(super) fn with(can: Value, owner: bool) -> App { let mut a = inside(); say(&mut a, "CREW", json!({ "crew": crew(can, owner) })); rest(&mut a); a.asks(); a }
pub(super) fn sent(a: &mut App) -> Vec<(String, String, Value)> { calls(&a.asks()).into_iter().map(|c| (c.1, c.2, c.3)).collect() }

#[test] fn the_samples_crews_open_and_every_page_about_one_draws_in_every_window() {
    for (w, h) in [(1470.0, 849.0), (900.0, 700.0), (390.0, 844.0), (320.0, 568.0)] {
        let mut a = open(sample(), w, h); a.act(Act::Tab(Place::Crews)); rest(&mut a); assert!(spot(&a, Act::Crew(Do::To(0))).is_some(), "{w}: yours are there"); press(&mut a, Act::Crew(Do::To(0))); rest(&mut a); assert_eq!(a.place, Place::Crew(0));
        for c in 0..a.house.crews.len() { a.act(Act::Tab(Place::Crews)); a.show(Place::Crew(c)); rest(&mut a); for k in 0..a.house.crews[c].talks.len() { let g = a.house.groups.iter().position(|g| g.id == a.house.crews[c].talks[k].id).expect("its talk"); a.act(Act::Open(To::Many(g))); rest(&mut a); assert_eq!((a.place, a.chat), (Place::Crew(c), Some(To::Many(g)))); a.act(Act::Back); rest(&mut a); assert_eq!((a.place, a.chat.filter(|_| a.place.talks())), (if a.wide() { Place::Crews } else { Place::Crew(c) }, None), "{w}: back to its front, and where the talks stand beside it to all of yours"); a.show(Place::Crew(c)); } }
        a.house.crews[0].me.as_mut().expect("in it").owner = true; for p in [Part::Make, Part::Menu, Part::Front, Part::People, Part::Person(1), Part::Asks, Part::Bans, Part::Ranks, Part::Rank(0), Part::Rank(9), Part::Talk(0), Part::Talk(9), Part::Invite, Part::Log, Part::Rules] { a.show(Place::Keep(0, p)); rest(&mut a); a.frame(); assert!(!a.hits.is_empty(), "{p:?} at {w}"); }
    }
}
#[test] fn the_talks_of_a_crew_are_not_among_your_chats() {
    let mut a = with(json!(["post"]), false); let g = a.where_is("0190cccc-0000-7000-8000-000000000001").expect("known"); assert!(!a.talks().contains(&g)); assert_eq!(a.unheard(), 0); assert!(a.house.rooms.iter().filter(|r| r.crew).count() == 1 && a.strangers().iter().all(|i| !a.house.rooms[*i].crew));
    a.house.crews[0].asks = 0; let m = |id: &str, t: &str, named: bool| json!({ "id": id, "channelId": "0190cccc-0000-7000-8000-000000000001", "authorId": "01a-vex", "content": t, "createdAt": 1_700_000_100_000i64, "by": { "user": person("01a-vex", "Vex") }, "named": named });
    say(&mut a, "MESSAGE_CREATE", m("m1", "เงียบจัง", false)); rest(&mut a); assert!(a.toast.is_none(), "nobody called you"); assert_eq!((a.crews_heard(), a.crews_stir()), (0, true), "a dot, not a number");
    say(&mut a, "MESSAGE_CREATE", m("m2", "@me มาดิ", true)); rest(&mut a); assert_eq!(a.crews_heard(), 1); assert!(a.toast.is_some_and(|t| t.0 == g)); a.act(Act::Open(g)); rest(&mut a); assert_eq!((a.crews_heard(), a.crews_stir()), (0, false)); assert_eq!(a.stands_in(), "0190cccc-0000-7000-8000-000000000001");
}
#[test] fn what_is_said_goes_into_the_talk_and_where_one_may_not_there_is_no_field() {
    let mut a = with(json!(["post"]), false); let (one, two) = (a.where_is("0190cccc-0000-7000-8000-000000000001").expect("known"), a.where_is("0190cccc-0000-7000-8000-000000000002").expect("known")); a.act(Act::Open(one)); let c = calls(&shell(&mut a)); rest(&mut a); assert!(c.iter().any(|c| c.2.starts_with("/api/channels/0190cccc-0000-7000-8000-000000000001/messages")), "read afresh each time it is opened: {c:?}");
    assert!(spot(&a, Act::Type("talk")).is_some()); a.act(Act::Type("talk")); shell(&mut a); a.typed("มาแล้ว", true); let c = sent(&mut a); assert!(c.iter().any(|c| c.0 == "POST" && c.1 == "/api/channels/0190cccc-0000-7000-8000-000000000001/messages"), "{c:?}");
    a.act(Act::Open(two)); shell(&mut a); rest(&mut a); assert!(spot(&a, Act::Type("talk")).is_none()); assert_eq!(a.crew_silent(two).as_deref(), Some("ห้องนี้เขียนได้เฉพาะ ผู้ดูแล"));
    let now = a.now(); a.house.crews[0].me.as_mut().expect("in").hushed = now + 600_000; assert!(a.crew_silent(one).is_some_and(|t| t.starts_with("คุณถูกให้เงียบ"))); a.house.crews[0].me = None; assert!(a.crew_silent(one).is_some_and(|t| t.starts_with("เข้าแก๊งก่อน")));
}
#[test] fn a_slow_talk_counts_down_and_keeps_what_was_written() {
    let mut a = with(json!(["post"]), false); let to = a.where_is("0190cccc-0000-7000-8000-000000000001").expect("known"); a.house.crews[0].talks[0].slow = 60; a.act(Act::Open(to)); shell(&mut a); a.act(Act::Type("talk")); a.typed("หนึ่ง", true); assert!(a.slowed(to) > 55); a.asks(); let n = a.house.talk(to).len(); a.typed("สอง", true); assert_eq!(a.house.talk(to).len(), n); assert_eq!(a.drafts.get(&to).map(String::as_str), Some("สอง")); assert!(!sent(&mut a).iter().any(|c| c.0 == "POST"));
}
#[test] fn what_is_put_on_the_board_goes_to_the_crew_and_comes_by_in_the_feed_with_its_name() {
    let mut a = with(json!(["post"]), false); a.act(Act::Crew(Do::Post(0))); shell(&mut a); a.act(Act::Type("caption")); a.typed("ใครมีสายเทป", false); a.act(Act::Publish); let c = sent(&mut a); let p = c.iter().find(|c| c.0 == "POST").expect("sent"); assert_eq!(p.1, "/api/crews/cr-1/posts"); let k = a.house.posts.iter().position(|p| p.crew == "cr-1").expect("there at once"); assert!(a.feeds(&a.house.posts[k]) && a.posts_of(0).is_empty(), "not on your own page");
    // what was begun for the crew does not turn up in what is for everybody
    a.act(Act::Crew(Do::Post(0))); shell(&mut a); a.act(Act::Type("caption")); a.typed("ร่าง", false); a.act(Act::Shut); a.act(Act::NewPost); shell(&mut a); assert_eq!(a.text("caption"), ""); a.act(Act::Shut); a.act(Act::Crew(Do::Post(0))); shell(&mut a); assert_eq!(a.text("caption"), "ร่าง");
}
#[test] fn there_is_a_button_only_for_what_one_may() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] { for (can, owner, sees) in [(json!(["post", "invite"]), false, [true, false, false, false]), (json!(["post", "keep", "rooms"]), false, [false, true, false, true]), (json!([]), true, [true, true, true, true])] {
        let mut a = with(can, owner); a.resize(w, h, 2.0, [0.0; 2]); a.act(Act::Crew(Do::Part(0, Part::Menu))); rest(&mut a); let have = |a: &mut App, p: Part| { for _ in 0..30 { if spot(a, Act::Crew(Do::Part(0, p))).is_some() { return true; } a.slide(Pane::Keep, [0.0, -60.0]); a.frame(); } for _ in 0..30 { a.slide(Pane::Keep, [0.0, 60.0]); } a.frame(); false };
        for (p, yes) in [Part::Invite, Part::Asks, Part::Ranks, Part::Talk(0)].into_iter().zip(sees) { assert_eq!(have(&mut a, p), yes, "{p:?} for {owner} at {w}"); }
    } }
}
#[test] fn nothing_that_cannot_be_undone_happens_on_the_first_press() {
    let mut a = with(json!([]), true); a.resize(390.0, 844.0, 3.0, [47.0, 34.0]); a.act(Act::Crew(Do::Part(0, Part::Menu))); rest(&mut a); a.asks(); a.act(Act::Crew(Do::Sure(Risk::End(0)))); assert!(sent(&mut a).is_empty()); a.act(Act::Crew(Do::Calm)); assert!(a.den.sure.is_none()); a.act(Act::Crew(Do::Sure(Risk::End(0)))); a.act(Act::Crew(Do::End(0))); let c = calls(&a.asks()).pop().expect("asked"); assert_eq!((c.1.as_str(), c.2.as_str()), ("DELETE", "/api/crews/cr-1")); a.answer(c.0, 200, r#"{"ok":true}"#); rest(&mut a);
    assert!(!a.in_crew("cr-1") && a.where_is("0190cccc-0000-7000-8000-000000000001").is_none_or(|t| !a.talks().contains(&t))); assert!(!matches!(a.place, Place::Keep(..)), "and one does not stay on its page: {:?}", a.place);
}
#[test] fn forms_send_what_stands_in_them() {
    let mut a = with(json!([]), true); a.resize(390.0, 844.0, 3.0, [47.0, 34.0]); a.act(Act::Crew(Do::Part(0, Part::Talk(1)))); rest(&mut a); assert_eq!(a.text("talk-name"), "ประกาศ"); press(&mut a, Act::Crew(Do::Every(true))); press(&mut a, Act::Crew(Do::Slow(10))); a.asks(); let c = calls(&press(&mut a, Act::Crew(Do::Save))).pop().expect("sent"); assert_eq!((c.1.as_str(), c.2.as_str()), ("PATCH", "/api/crews/cr-1/rooms/0190cccc-0000-7000-8000-000000000002")); assert_eq!(c.3, json!({ "name": "ประกาศ", "see": null, "say": null, "slow": 10 }));
    a.den.busy = false; a.act(Act::Crew(Do::Part(0, Part::Rank(9)))); rest(&mut a); a.asks(); a.act(Act::Crew(Do::Save)); assert!(sent(&mut a).is_empty() && a.den.wrong.is_some(), "it needs a name"); a.texts.insert("rank-name", "ช่าง".into()); a.act(Act::Crew(Do::Can(0))); a.act(Act::Crew(Do::Colour(2))); a.act(Act::Crew(Do::Save)); let c = sent(&mut a).pop().expect("sent"); assert_eq!((c.0.as_str(), c.1.as_str(), &c.2), ("POST", "/api/crews/cr-1/ranks", &json!({ "name": "ช่าง", "colour": "#e0b000", "can": ["post"] })));
}
#[test] fn a_link_leads_to_a_crew_one_does_not_know_and_lets_one_in() {
    let mut a = inside(); a.go("/crew/abc123"); let c = calls(&a.asks()).pop().expect("asked"); assert_eq!(c.2, "/api/crew-invites/abc123"); let mut k = crew(json!([]), false); k["me"] = Value::Null; k["rooms"] = json!([]); a.answer(c.0, 200, &json!({ "crew": k }).to_string()); rest(&mut a); assert_eq!(a.place, Place::Crew(0));
    // one that is only for whoever has a link is there for whoever has it, also when it is asked for again
    let c: Vec<_> = calls(&a.asks()).into_iter().map(|c| c.2).filter(|c| c.starts_with("/api/crews/cr-1")).collect(); assert!(c.contains(&"/api/crews/cr-1?code=abc123".into()) && c.iter().all(|c| c.ends_with("?code=abc123")), "{c:?}"); a.act(Act::Crew(Do::Join(0))); let c = calls(&a.asks()).pop().expect("asked"); assert_eq!((c.1.as_str(), c.2.as_str(), &c.3), ("PUT", "/api/crews/cr-1/me", &json!({ "code": "abc123" })));
    a.answer(c.0, 200, &json!({ "crew": crew(json!(["post"]), false) }).to_string()); rest(&mut a); assert!(a.in_crew("cr-1")); a.go("/app/crew/nightowls/0190cccc-0000-7000-8000-000000000001"); assert_eq!((a.place, a.chat), (Place::Crew(0), a.where_is("0190cccc-0000-7000-8000-000000000001"))); assert_eq!(a.at(), "/app/crew/nightowls/0190cccc-0000-7000-8000-000000000001");
}
#[test] fn put_out_of_a_crew_one_is_told_and_stands_somewhere_else() { let mut a = with(json!(["post"]), false); let to = a.where_is("0190cccc-0000-7000-8000-000000000001").expect("known"); a.act(Act::Open(to)); rest(&mut a); say(&mut a, "CREW_GONE", json!({ "id": "cr-1" })); rest(&mut a); assert!(!a.in_crew("cr-1") && a.chat.is_none() && a.notice.is_some()); assert!(!matches!(a.place, Place::Crew(_)), "{:?}", a.place); }
#[test] fn where_you_stand_is_said_on_the_line() {
    let mut a = with(json!(["post"]), false); a.net.ops.push("VISIT".into()); let said = |a: &mut App| -> Vec<Value> { let mut v = vec![]; for _ in 0..3 { rest(a); v.extend(a.asks()); } v.into_iter().filter_map(|x| if let Ask::Tell { text } = x { serde_json::from_str::<Value>(&text).ok() } else { None }).filter(|v| v["op"] == "VISIT").map(|v| v["d"].clone()).collect() };
    a.act(Act::Crew(Do::To(0))); assert_eq!(said(&mut a).last(), Some(&json!({ "u": null, "c": "cr-1", "p": null }))); let to = a.where_is("0190cccc-0000-7000-8000-000000000001").expect("known"); a.act(Act::Open(to)); assert_eq!(said(&mut a).last(), Some(&json!({ "u": null, "c": "0190cccc-0000-7000-8000-000000000001", "p": null }))); a.act(Act::Tab(Place::Feed)); assert_eq!(said(&mut a).last(), Some(&json!({ "u": null, "c": null, "p": null })));
}

/// The same crew with these talks, by the last digit of each.
fn talks(of: &[u32]) -> Value { let mut k = crew(json!([]), true); k["rooms"] = of.iter().map(|n| talk(&format!("0190cccc-0000-7000-8000-00000000000{n}"), &format!("ห้อง {n}"), Value::Null, true, 0)).collect(); k }
#[test] fn a_page_about_a_talk_goes_on_being_about_that_talk() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = inside(); a.resize(w, h, 2.0, [0.0; 2]); say(&mut a, "CREW", json!({ "crew": talks(&[1, 2, 3]) })); a.show(Place::Crew(0)); a.act(Act::Crew(Do::Part(0, Part::Menu))); a.act(Act::Crew(Do::Part(0, Part::Talk(1)))); rest(&mut a); a.act(Act::Crew(Do::Sure(Risk::Drop(0, Part::Talk(1))))); a.asks();
        // somebody else takes the first one away while the question stands there
        say(&mut a, "CREW", json!({ "crew": talks(&[2, 3]) })); assert_eq!((a.place, a.den.sure), (Place::Keep(0, Part::Talk(0)), Some(Risk::Drop(0, Part::Talk(0)))), "{w}"); let q = a.den.sure.expect("asked"); let Risk::Drop(c, p) = q else { panic!() }; a.act(Act::Crew(Do::Drop(c, p))); let s = sent(&mut a); assert!(s.iter().any(|c| c.0 == "DELETE" && c.1.ends_with("0002")), "{s:?}");
        // and the one it is about goes away itself
        say(&mut a, "CREW", json!({ "crew": talks(&[3]) })); rest(&mut a); assert_eq!((a.place, a.den.sure), (Place::Keep(0, Part::Menu), None), "{w}: back to what lies behind it");
        // another order: it is still the same one
        say(&mut a, "CREW", json!({ "crew": talks(&[3, 4, 5]) })); a.act(Act::Crew(Do::Part(0, Part::Talk(2)))); rest(&mut a); a.asks(); a.act(Act::Crew(Do::Up(0, Part::Talk(2)))); let c = calls(&a.asks()).pop().expect("sent"); a.answer(c.0, 200, &json!({ "crew": talks(&[3, 5, 4]) }).to_string()); assert_eq!(a.place, Place::Keep(0, Part::Talk(1)), "it can be pressed again at once");
    }
}
#[test] fn what_was_written_and_not_saved_is_there_when_one_comes_back() {
    let mut a = with(json!([]), true); a.resize(390.0, 844.0, 3.0, [47.0, 34.0]); a.show(Place::Crew(0)); a.act(Act::Crew(Do::Part(0, Part::Menu))); a.act(Act::Crew(Do::Part(0, Part::Front))); rest(&mut a); a.act(Act::Back); rest(&mut a); assert!(a.notice.is_none() && a.den.kept.is_none(), "nothing was changed");
    a.act(Act::Crew(Do::Part(0, Part::Front))); rest(&mut a); a.texts.insert("crew-about", "ใหม่".into()); a.act(Act::Crew(Do::Year(0))); a.asks(); a.act(Act::Back); rest(&mut a); assert!(a.notice.as_ref().is_some_and(|n| n.0.starts_with("ยังไม่ได้บันทึก"))); assert!(!sent(&mut a).iter().any(|c| c.0 == "PATCH"), "nothing goes out by itself");
    a.act(Act::Crew(Do::Part(0, Part::Front))); rest(&mut a); assert_eq!((a.text("crew-about").as_str(), a.den.form.year), ("ใหม่", 0)); a.asks(); a.act(Act::Crew(Do::Save)); let c = calls(&a.asks()).into_iter().find(|c| c.1 == "PATCH").expect("sent"); a.answer(c.0, 200, &json!({ "crew": crew(json!([]), true) }).to_string()); rest(&mut a); assert_eq!((a.place, a.den.kept.is_none()), (Place::Keep(0, Part::Menu), true));
}
#[test] fn wherever_there_is_a_crew_there_is_a_way_to_all_there_is_to_do_with_it() {
    for (w, h) in [(1470.0, 849.0), (900.0, 700.0), (390.0, 844.0)] { let mut a = with(json!(["post", "keep"]), false); a.resize(w, h, 2.0, [0.0; 2]); a.show(Place::Crew(0)); rest(&mut a); a.frame(); assert!(spot(&a, Act::Crew(Do::Part(0, Part::Menu))).is_some(), "{w}: the menu"); assert!(spot(&a, Act::Crew(Do::Part(0, Part::Asks))).is_some(), "{w}: two wait at the door"); a.act(Act::Crew(Do::Part(0, Part::Menu))); rest(&mut a); a.frame(); assert!(spot(&a, Act::Crew(Do::Part(0, Part::Rules))).is_some(), "{w}: the rules"); }
}
#[test] fn links_can_end_and_be_ended() {
    let mut a = with(json!([]), true); a.resize(390.0, 844.0, 3.0, [47.0, 34.0]); a.act(Act::Crew(Do::Part(0, Part::Invite))); let c = calls(&a.asks()).into_iter().find(|c| c.2 == "/api/crews/cr-1/invites").expect("asked"); assert_eq!((c.1.as_str(), &c.3), ("POST", &json!({}))); a.answer(c.0, 200, r#"{"code":"abc","url":"https://x.test/crew/abc"}"#); let c = calls(&a.asks()).pop().expect("and all of them"); assert_eq!((c.1.as_str(), c.2.as_str()), ("GET", "/api/crews/cr-1/invites"));
    a.answer(c.0, 200, &json!({ "invites": [{ "code": "abc", "by": person("01a-vex", "Vex"), "until": null, "uses": null, "used": 3 }, { "code": "def", "by": person("01a-vex", "Vex"), "until": 1_700_009_000_000i64, "uses": 1, "used": 0 }] }).to_string()); rest(&mut a); a.act(Act::Crew(Do::Days(7))); let c = sent(&mut a); assert!(c.iter().any(|c| c.0 == "POST" && c.2 == json!({ "days": 7 })), "{c:?}");
    rest(&mut a); a.frame(); press(&mut a, Act::Crew(Do::Sure(Risk::Unlink(0, 1)))); a.asks(); a.act(Act::Crew(Do::Unlink(0, 1))); let c = sent(&mut a); assert!(c.iter().any(|c| c.0 == "DELETE" && c.1 == "/api/crews/cr-1/invites/def"), "{c:?}"); assert_eq!(a.den.links.as_ref().map(Vec::len), Some(1));
}
#[test] fn who_may_not_say_anything_under_a_post_of_a_crew_reads_why() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] { let mut a = with(json!(["post"]), false); a.resize(w, h, 2.0, [0.0; 2]); let when = a.now(); a.house.posts.push(Post { id: "0190dddd-0000-7000-8000-000000000001".into(), by: "01a-vex".into(), text: "ไง".into(), when, crew: "cr-1".into(), ..Post::default() }); let k = a.house.posts.len() - 1; a.act(Act::Post(k)); rest(&mut a); a.frame(); assert!(spot(&a, Act::Type("note")).is_some(), "{w}"); a.house.crews[0].me.as_mut().expect("in").hushed = when + 600_000; a.frame(); assert!(spot(&a, Act::Type("note")).is_none(), "{w}"); a.house.crews[0].me = None; a.frame(); assert!(spot(&a, Act::Type("note")).is_none(), "{w}"); }
    // a board that is not for you says so
    let mut a = with(json!(["post"]), false); a.house.crews[0].me = None; a.asks(); a.net_board(0, false); let c = calls(&a.asks()).pop().expect("asked"); a.answer(c.0, 403, r#"{"error":{"code":"crew_not_in","message":"no"}}"#); assert!(a.den.seen.contains(&0));
}
#[test] fn a_crew_can_be_told_on_from_inside_and_from_outside() {
    let tell = Act::Desk(account::Do::Open(account::Desk::Tell(account::About::Crew(0))));
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] { let mut a = with(json!(["post"]), false); a.resize(w, h, 2.0, [0.0; 2]); a.act(Act::Crew(Do::Part(0, Part::Menu))); rest(&mut a); a.frame(); assert!(spot(&a, tell).is_some(), "{w}: in it"); a.house.crews[0].me = None; a.show(Place::Crew(0)); rest(&mut a); a.frame(); assert!(spot(&a, tell).is_some(), "{w}: not in it"); press(&mut a, tell); assert!(matches!(a.over, Some(over::Over::Desk(account::Desk::Tell(_)))), "{w}"); }
}

// ---- what could not be read
fn says(a: &mut App, t: &str) -> bool { rest(a); a.frame(); a.spoken().iter().any(|s| s.words.contains(t)) }
fn last(a: &mut App, path: &str) -> u32 { calls(&a.asks()).into_iter().rfind(|c| c.2.split('?').next() == Some(path)).unwrap_or_else(|| panic!("{path} was not asked for")).0 }
const WAIT: &str = "รอแป๊บนึง"; const MAY_NOT: &str = r#"{"error":{"code":"crew_may_not","message":"no"}}"#;
/// Refused, broken or without a connection: a page says which, does not go on waiting, and what is pressed there asks again.
#[test] fn a_page_of_a_crew_that_could_not_be_read_says_why_and_can_be_asked_again() {
    let who = person("01a-vex", "Vex"); let pages = [
        (Part::Asks, "/asks", json!({ "asks": [{ "user": who.clone() }] }), "Vex"), (Part::Bans, "/bans", json!({ "bans": [{ "user": who.clone() }] }), "Vex"), (Part::Log, "/log", json!({ "log": [{ "by": who.clone(), "what": "banned", "whom": null, "about": { "name": "ใครสักคน" }, "at": 1_700_000_000_000i64 }] }), "ใครสักคน"),
        (Part::Invite, "/invites", json!({ "code": "abc", "url": "https://x.test/crew/abc" }), "x.test/crew/abc"), (Part::People, "/people", json!({ "people": [{ "user": who.clone(), "ranks": [], "owner": true, "here": true }], "after": null }), "Vex")];
    for (w, h) in [(390.0, 844.0), (1440.0, 860.0)] { for (p, path, good, there) in &pages { for (status, body, why) in [(403, MAY_NOT, "ยศของคุณยังทำอันนี้ไม่ได้"), (500, "", "เปิดไม่ขึ้นตอนนี้"), (0, "", "ต่อเน็ตไม่ได้")] {
        let mut a = with(json!([]), true); a.resize(w, h, 2.0, [0.0; 2]); let path = format!("/api/crews/cr-1{path}"); let again = Act::Crew(Do::Again(0, Some(*p))); a.act(Act::Crew(Do::Part(0, *p))); let q = last(&mut a, &path); assert!(says(&mut a, WAIT) && spot(&a, again).is_none(), "{p:?} waits first");
        a.answer(q, status, body); assert!(says(&mut a, why), "{p:?} after {status}"); assert!(!says(&mut a, WAIT), "{p:?} does not go on waiting after {status}");
        // and once more, with the same end, and then with a good one
        let asks = press(&mut a, again); let q = calls(&asks).into_iter().rfind(|c| c.2.split('?').next() == Some(path.as_str())).expect("asked again").0; assert!(says(&mut a, WAIT) && !says(&mut a, why), "{p:?} waits again"); a.answer(q, status, body); assert!(says(&mut a, why)); let asks = press(&mut a, again); let q = calls(&asks).into_iter().rfind(|c| c.2.split('?').next() == Some(path.as_str())).expect("and again").0;
        a.answer(q, 200, &good.to_string()); assert!(says(&mut a, there), "{p:?} is there after {status}"); assert!(!says(&mut a, why) && spot(&a, again).is_none(), "{p:?}: nothing is left of it");
    } } }
}
#[test] fn a_board_that_could_not_be_read_says_why_and_is_not_asked_for_all_the_time() {
    for (status, why) in [(500, "เปิดไม่ขึ้นตอนนี้"), (0, "ต่อเน็ตไม่ได้")] {
        let mut a = with(json!(["post"]), false); a.resize(390.0, 844.0, 2.0, [0.0; 2]); a.act(Act::Crew(Do::To(0))); let path = "/api/crews/cr-1/posts"; let q = last(&mut a, path); assert!(says(&mut a, "กำลังเปิดบอร์ด")); a.answer(q, status, ""); assert!(says(&mut a, why) && !says(&mut a, "กำลังเปิดบอร์ด"), "after {status}"); a.asks();
        let mut n = 0; for _ in 0..200 { a.tick(1.0 / 60.0); a.frame(); n += calls(&a.asks()).iter().filter(|c| c.2.starts_with(path)).count(); } assert_eq!(n, 0, "only when it is pressed"); let asks = press(&mut a, Act::Crew(Do::Again(0, None))); assert!(calls(&asks).iter().any(|c| c.2.starts_with(path)));
        // the same of what is older, at its end
        let post = |n: u32| json!({ "id": format!("0190dddd-0000-7000-8000-0000000000{n:02}"), "author": person("01a-vex", "Vex"), "caption": format!("ใบที่ {n}"), "photos": [], "createdAt": 1_700_000_000_000i64 - n as i64 * 1000, "crew": { "id": "cr-1", "name": "นกฮูก", "handle": "nightowls", "year": "2007", "hue": 0 } }); let q = calls(&asks).into_iter().rfind(|c| c.2.starts_with(path)).unwrap().0; a.answer(q, 200, &json!({ "pinned": [], "posts": (10..20).map(post).collect::<Vec<_>>() }).to_string()); rest(&mut a); a.asks();
        let mut asked = vec![]; for _ in 0..200 { a.slide(Pane::Crew(0), [0.0, -400.0]); a.tick(1.0 / 60.0); a.frame(); asked.extend(calls(&a.asks()).into_iter().filter(|c| c.2.starts_with(&format!("{path}?before")))); if let Some(c) = asked.last() { a.answer(c.0, status, ""); } } assert_eq!(asked.len(), 1, "{status}: once, however long one looks"); assert!(says(&mut a, why)); let asks = press(&mut a, Act::Crew(Do::Again(0, None))); assert!(calls(&asks).iter().any(|c| c.2.contains("?before=")), "and it goes on where it stopped");
    }
}
#[test] fn a_search_that_failed_does_not_say_there_is_no_such_crew() {
    let mut a = with(json!([]), true); a.resize(390.0, 844.0, 2.0, [0.0; 2]); a.act(Act::Tab(Place::Crews)); rest(&mut a); a.asks(); a.texts.insert("crew-find", "นก".into()); a.net_find(); let q = last(&mut a, "/api/crews/find"); a.answer(q, 0, ""); assert!(says(&mut a, "ต่อเน็ตไม่ได้") && !says(&mut a, "ไม่เจอแก๊งชื่อ")); let q = calls(&press(&mut a, Act::Crew(Do::Again(usize::MAX, None)))).into_iter().rfind(|c| c.2.starts_with("/api/crews/find")).expect("again").0; a.answer(q, 200, r#"{"crews":[]}"#); assert!(says(&mut a, "ไม่เจอแก๊งชื่อ “นก”") && !says(&mut a, "ต่อเน็ตไม่ได้"));
}
/// It leaves its list at once; when the server did not do it, it has to be back: somebody who thinks a link is closed tells nobody about it.
#[test] fn what_was_not_undone_is_in_its_list_again() {
    for status in [403, 500] { let mut a = with(json!([]), true); a.resize(390.0, 844.0, 2.0, [0.0; 2]); let all = json!({ "invites": [{ "code": "old-one", "by": person("01a-vex", "Vex"), "until": null, "uses": null, "used": 3 }] }).to_string();
        a.act(Act::Crew(Do::Part(0, Part::Invite))); let q = last(&mut a, "/api/crews/cr-1/invites"); a.answer(q, 200, r#"{"code":"abc","url":"https://x.test/crew/abc"}"#); let q = last(&mut a, "/api/crews/cr-1/invites"); a.answer(q, 200, &all); assert!(says(&mut a, "old-one")); a.act(Act::Crew(Do::Unlink(0, 0))); let q = last(&mut a, "/api/crews/cr-1/invites/old-one"); assert!(!says(&mut a, "old-one"));
        a.answer(q, status, ""); let q = last(&mut a, "/api/crews/cr-1/invites"); a.answer(q, 200, r#"{"code":"abc","url":"https://x.test/crew/abc"}"#); let q = last(&mut a, "/api/crews/cr-1/invites"); a.answer(q, 200, &all); assert!(says(&mut a, "old-one"), "after {status}");
        a.act(Act::Crew(Do::Part(0, Part::Bans))); let q = last(&mut a, "/api/crews/cr-1/bans"); let bans = json!({ "bans": [{ "user": person("01a-vex", "Vex") }] }).to_string(); a.answer(q, 200, &bans); rest(&mut a); let i = a.den.banned.as_ref().unwrap()[0]; a.act(Act::Crew(Do::Unban(0, i))); let c = calls(&a.asks()).into_iter().rfind(|c| c.1 == "DELETE").expect("asked"); assert!(a.den.banned.as_ref().is_some_and(Vec::is_empty)); a.answer(c.0, status, ""); let q = last(&mut a, "/api/crews/cr-1/bans"); a.answer(q, 200, &bans); assert!(says(&mut a, "Vex")); }
}
#[test] fn who_asks_at_one_crew_is_never_shown_at_another() {
    let mut a = with(json!([]), true); let mut k = crew(json!([]), true); k["id"] = json!("cr-2"); k["handle"] = json!("others"); k["name"] = json!("อีกแก๊ง"); k["rooms"] = json!([]); say(&mut a, "CREW", json!({ "crew": k })); rest(&mut a); a.asks();
    a.act(Act::Crew(Do::Part(0, Part::Asks))); let one = last(&mut a, "/api/crews/cr-1/asks"); a.act(Act::Crew(Do::Part(1, Part::Asks))); let two = last(&mut a, "/api/crews/cr-2/asks"); a.answer(one, 200, &json!({ "asks": [{ "user": person("01a-vex", "Vex") }] }).to_string()); assert!(!says(&mut a, "@vex") && says(&mut a, WAIT), "that was about the first"); a.answer(two, 200, r#"{"asks":[]}"#); assert!(says(&mut a, "ตอนนี้ไม่มีใครรออยู่"));
    a.act(Act::Back); rest(&mut a); assert_eq!(a.place, Place::Keep(0, Part::Asks)); assert!(calls(&a.asks()).iter().any(|c| c.2 == "/api/crews/cr-1/asks") || a.den.near == Some(0), "back at the first it is asked for again");
}
/// Nobody is told that no AI may come in when that could not be read; the same of who sees you.
#[test] fn settings_that_could_not_be_read_say_so_and_nothing_else() {
    for (s, path, wrong) in [(settings::Set::Ais, "/api/me/ais", "ยังไม่มี AI"), (settings::Set::Seen, "/api/me", "ให้เฉพาะเพื่อนเห็นโพสต์")] { for (status, why) in [(500, "เปิดไม่ขึ้นตอนนี้"), (0, "ต่อเน็ตไม่ได้")] {
        let mut a = inside(); a.resize(390.0, 844.0, 2.0, [0.0; 2]); a.mine = Default::default(); a.asks(); a.show(Place::Settings(s)); a.set_needs(s); let q = last(&mut a, path); assert!(says(&mut a, WAIT)); a.answer(q, status, ""); assert!(says(&mut a, why) && !says(&mut a, wrong) && !says(&mut a, WAIT), "{s:?} after {status}"); assert!(calls(&press(&mut a, Act::Desk(account::Do::Again(s)))).iter().any(|c| c.2 == path));
    } }
}
/// A field holds what is there, or says in grey what belongs into it. The one that is in use is written by the shell, which is told both.
#[test] fn no_field_of_any_form_is_an_empty_box() {
    for (w, h) in [(390.0, 844.0), (1440.0, 860.0)] { for lang in ["th", "en"] {
        let mut a = with(json!([]), true); a.resize(w, h, 2.0, [0.0; 2]); a.manner(lang, false); for f in suit::trial::FORMS { a.form_shown(f); rest(&mut a); a.frame(); let all: Vec<&'static str> = a.hits.iter().filter_map(|h| if let Act::Type(id) = h.act { Some(id) } else { None }).collect(); for id in all { assert!(!a.text(id).is_empty() || a.hints.get(id).is_some_and(|h| !h.0.trim().is_empty()), "{id} of {f} at {w} says nothing"); } if let Some(x) = a.field() { assert!(!x.text.is_empty() || a.hints.get(x.id.as_str()).is_some_and(|h| !h.0.trim().is_empty()), "{} of {f}", x.id); } }
        // what is there already is in them
        for (p, id, there) in [(Part::Rank(0), "rank-name", "ผู้ดูแล"), (Part::Talk(0), "talk-name", "คุยเล่น"), (Part::Front, "crew-name", "นกฮูก"), (Part::Front, "crew-about", "ไม่มีใครนอน"), (Part::Front, "crew-rules", "อย่าปลุก"), (Part::Front, "crew-handle", "nightowls")] { a.act(Act::Crew(Do::Part(0, p))); rest(&mut a); a.frame(); assert_eq!(a.text(id), there, "{p:?}"); }
        a.act(Act::Crew(Do::Part(0, Part::Rank(0)))); rest(&mut a); a.frame(); if let Some(f) = a.field().filter(|f| f.id == "rank-name") { assert_eq!(f.text, "ผู้ดูแล", "and the shell is told"); }
        // a new one is empty, and says what it wants
        a.act(Act::Crew(Do::Part(0, Part::Rank(usize::MAX)))); rest(&mut a); a.frame(); assert!(a.text("rank-name").is_empty()); assert_eq!(a.hints["rank-name"].0, a.tr("ชื่อยศ"));
    } }
}

// ---- small things about crews that fresh eyes found (round 47)
#[test] fn a_talk_that_was_just_made_is_open_and_what_it_was_made_on_is_not_behind_it() {
    let new = "0190cccc-0000-7000-8000-000000000003"; for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] { for from_menu in [false, true] {
        let mut a = with(json!(["post", "rooms"]), true); a.resize(w, h, 1.0, [0.0; 2]); a.act(Act::Tab(Place::Crews)); a.act(Act::Crew(Do::To(0))); if from_menu { a.act(Act::Crew(Do::Part(0, Part::Menu))); } a.act(Act::Crew(Do::Part(0, Part::Talk(usize::MAX)))); shell(&mut a); rest(&mut a); a.asks();
        a.act(Act::Type("talk-name")); a.typed("ซ้อมเพลง", false); a.act(Act::Crew(Do::Save)); let c = calls(&a.asks()).into_iter().find(|c| c.1 == "POST").expect("sent"); assert_eq!(c.2, "/api/crews/cr-1/rooms");
        let mut k = crew(json!(["post", "rooms"]), true); k["rooms"].as_array_mut().expect("talks").push(talk(new, "ซ้อมเพลง", Value::Null, true, 0)); a.answer(c.0, 200, &json!({ "crew": k, "roomId": new }).to_string()); shell(&mut a); rest(&mut a);
        let to = a.where_is(new).expect("there"); assert_eq!((a.place, a.chat), (Place::Crew(0), Some(to)), "{w}"); assert!(spot(&a, Act::Type("talk")).is_some(), "{w}: something can be said in it at once"); assert!(!a.trail.iter().any(|w| matches!(w.place, Place::Keep(_, Part::Talk(_)))));
        a.act(Act::Back); rest(&mut a); assert_eq!(a.place, if w > 1000.0 { Place::Crews } else { Place::Crew(0) }, "{w}: never the page it was made on");
        // changed, one stays with what is about the crew
        a.act(Act::Crew(Do::To(0))); a.act(Act::Crew(Do::Part(0, Part::Menu))); a.act(Act::Crew(Do::Part(0, Part::Talk(2)))); shell(&mut a); a.asks(); a.act(Act::Type("talk-name")); a.typed("ซ้อมวันเสาร์", false); a.act(Act::Crew(Do::Save)); let c = calls(&a.asks()).into_iter().find(|c| c.1 == "PATCH").expect("sent"); a.answer(c.0, 200, &json!({ "crew": k }).to_string()); rest(&mut a); assert_eq!(a.place, Place::Keep(0, Part::Menu), "{w}");
    } }
}
#[test] fn what_is_written_goes_on_under_the_bar_with_what_it_stands_on() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = with(json!(["post", "dress", "keep"]), true); a.resize(w, h, 1.0, [0.0; 2]); a.act(Act::Crew(Do::To(0))); a.act(Act::Crew(Do::Part(0, Part::Front))); shell(&mut a); rest(&mut a); let roof = if w > 1000.0 { a.top } else { a.top + super::super::post::HEAD };
        for typing in [false, true] {
            if typing { a.act(Act::Type("crew-name")); shell(&mut a); a.is_typing(true); } a.frame(); let f = a.field().expect("the name"); assert_eq!((f.id.as_str(), f.band), ("crew-name", [0.0; 2]), "{w}: all of it is seen"); let y = f.y;
            for by in [y - roof + 4.0, 300.0] { a.rolls.insert(Pane::Keep, [by, 1e4]); a.frame(); let f = a.field().expect("still the one"); assert!((f.y - (y - by)).abs() < 1.5, "{w}: it goes with the page"); assert!(f.band[0] >= roof - 0.5 && f.band[1] > f.band[0], "{w}: and stops at the bar, which ends at {roof}: {f:?}"); }
            a.rolls.insert(Pane::Keep, [0.0, 1e4]); a.frame();
        }
        // where the engine writes the words itself they are cut there too, and so is the caret
        let y = a.field().expect("there").y; a.rolls.insert(Pane::Keep, [y - roof + 4.0, 1e4]); a.words_own(0.0, [0.0, 0.4, 0.8]); a.words_hold(true); a.front = true; a.frame(); let mine = a.pen(|a, pen| a.words_draw(pen)); assert!(!mine.is_empty() && a.words_caret().is_some(), "{w}");
        for i in mine { assert!(i.quad.clip[1] >= roof - 0.5, "{w}: {:?}", i.quad); }
    }
}
#[test] fn what_lights_up_under_the_pointer_has_the_shape_of_what_it_lies_on() {
    let mut seen = 0; let mut o = std::collections::BTreeSet::new(); for year in eras().into_iter().map(|e| e.0).chain([""]) { for (w, h) in [(1470.0, 849.0), (760.0, 640.0)] {
        let mut a = with(json!(["post", "invite", "keep", "rooms"]), true); let i = a.crew_room(0).expect("its page"); a.house.rooms[i].era = (!year.is_empty()).then(|| Wear { id: year.into(), ..Wear::default() }); a.resize(w, h, 1.0, [0.0; 2]); for p in [Place::Crew(0), Place::Crews] {
            a.show(p); rest(&mut a); let all: Vec<[f32; 4]> = a.hits.iter().filter(|h| !matches!(h.act, Act::Panel | Act::Pane(_) | Act::Nothing) && h.half[0] < 400.0).map(|h| [h.c[0], h.c[1], h.half[0], h.half[1]]).collect();
            for r in all {
                a.mouse = [r[0], r[1]]; for s in a.frame() { for (n, i) in s.items.iter().enumerate().filter(|(_, i)| i.quad.a[0] == 11.0 && (i.quad.tint[3] - 0.07).abs() < 0.0001) {
                    let q = &i.quad; let Some(under) = s.items[..n].iter().rev().map(|i| &i.quad).find(|p| p.a[0] == 11.0 && p.m[0] == 0.0 && (0..2).all(|k| (p.a[k + 1] - q.a[k + 1]).abs() < 0.6 && (p.b[k] - q.b[k]).abs() < 0.6)) else { continue }; seen += 1;
                    let round = |p: &crate::pen::Quad| p.b[2].min(p.b[0]).min(p.b[1]); if (round(under) - round(q)).abs() > 0.6 || (under.m[1] - q.m[1]).abs() > 0.1 { o.insert(format!("{year} {w} {p:?}: {:?} on {:?} at {:?}", q.b, under.b, &q.a[1..3])); }
                } }
            }
        }
    } } assert!(seen > 40, "{seen}"); assert!(o.is_empty(), "{o:#?}");
}
#[test] fn an_invitation_says_that_it_ends_tomorrow_and_the_board_has_one_name() {
    for (lang, tomorrow, later) in [("th", "ถึงพรุ่งนี้ ", "ถึงวัน"), ("en", "until tomorrow ", "until ")] {
        let mut a = with(json!(["invite"]), true); a.manner(lang, false); a.show(Place::Keep(0, Part::Invite)); shell(&mut a); rest(&mut a); let now = a.now(); a.den.near = Some(0); let e = |d: i64| super::super::crews::Entry { code: format!("d{d}"), by: 0, until: now + d * 86_400_000, uses: None, used: 0 }; a.den.links = Some(vec![e(1), e(3)]); a.frame();
        let v: Vec<String> = a.spoken().into_iter().map(|s| s.words).collect(); for t in [tomorrow, later] { assert!(v.iter().any(|w| w.contains(t)), "{t}: {v:?}"); } assert!(!v.iter().any(|w| w.contains("ถึง ถึง") || w.contains("until until")));
    }
    for f in std::fs::read_dir("src/app").expect("the app").flatten().map(|f| f.path()).chain([std::path::PathBuf::from("src/say.rs")]).filter(|f| f.extension().is_some_and(|e| e == "rs") && !f.ends_with("tests_crews.rs")) { assert!(!std::fs::read_to_string(&f).expect("reads").contains("กระดาน"), "{f:?}: it is called บอร์ด everywhere"); }
}
#[test] fn the_sign_of_a_talk_says_what_one_can_do_there_and_never_sound() {
    use super::super::crews::sign; let t = |see: bool, say: bool, mine: bool| crate::data::Talk { see: see.then(Vec::new), say: say.then(Vec::new), mine, ..Default::default() };
    assert_eq!((sign(&t(false, false, true)), sign(&t(false, true, true)), sign(&t(false, true, false)), sign(&t(true, true, false))), (icons::CHAT_LINE, icons::CHAT_LINE, icons::EYE, icons::LOCK)); for k in 0..8 { let s = sign(&t(k & 1 > 0, k & 2 > 0, k & 4 > 0)); assert!(s != icons::SOUND && s != icons::MIC); }
}
#[test] fn nobody_is_told_that_they_are_there_themselves() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = with(json!(["post"]), false); a.resize(w, h, 1.0, [0.0; 2]); let words = |a: &mut App| a.spoken().into_iter().map(|s| s.words).collect::<Vec<_>>(); let here = |v: &[String]| v.iter().any(|w| w.contains("อยู่ตอนนี้"));
        for (n, on) in [(0, false), (2, true)] { say(&mut a, "CREW_HERE", json!({ "crewId": "cr-1", "here": n, "rooms": {} })); for p in [Place::Crew(0), Place::Crews] { a.show(p); rest(&mut a); let v = words(&mut a); assert_eq!(here(&v), on, "{w} {p:?} {n}: {v:?}"); } }
        // in the list you stand first, under nothing; the others are counted without you
        a.act(Act::Crew(Do::Part(0, Part::People))); rest(&mut a); let v = a.house.find("01a-vex").expect("met"); let m = |who: usize, here: bool| super::super::crews::Member { who, ranks: vec![], owner: who != 0, hushed: 0, here };
        for (there, on) in [(false, false), (true, true)] { (a.den.of, a.den.met, a.den.people) = (Some(0), true, vec![m(v, there), m(0, true)]); a.frame(); let v = words(&mut a); assert_eq!(v.iter().any(|w| w == "อยู่ตอนนี้ 1"), on, "{w}: {v:?}"); assert!(!v.iter().any(|w| w == "อยู่ตอนนี้ 2" || w == "ไม่อยู่"), "{w}: {v:?}"); let y = |a: &App, i: usize| a.hits.iter().find(|h| h.act == Act::Who(i)).map(|h| h.c[1]); if let (Some(me), Some(they)) = (y(&a, 0), y(&a, a.house.find("01a-vex").unwrap())) { assert!(me < they, "{w}"); } }
    }
}
