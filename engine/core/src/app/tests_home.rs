//! The first screen in one request, and what happens when it does not come.
use super::*;

pub(super) fn long(k: usize) -> String { format!("0190a0a0-0000-7000-8000-{k:012}") }
pub(super) fn home() -> Value {
    let (me, vex, bad, new) = (person(&long(1), "Me"), person(&long(2), "Vex"), person(&long(3), "Bad"), person(&long(4), "New")); let whole = |u: &Value, line: &str| json!({ "user": u, "profile": { "statusText": line, "updatedAt": MS }, "top8": [], "mutualFriends": [], "counts": { "friends": 7 } });
    json!({ "me": me, "profile": {}, "settings": {}, "features": { "gifs": true }, "at": MS, "profiles": [whole(&me, "mine"), whole(&vex, "awake")], "relationships": [{ "type": "friend", "user": vex }, { "type": "blocked", "user": bad }],
        "channels": [{ "id": "c-vex", "type": "dm", "members": [me, vex], "lastMessageId": null, "lastReadMessageId": null }, { "id": "c-bad", "type": "dm", "members": [me, bad], "lastMessageId": long(90), "lastReadMessageId": null }],
        "stories": [], "posts": [{ "id": long(50), "author": vex, "caption": "from home", "media": [], "likeCount": 0, "commentCount": 0, "likedByMe": false, "createdAt": MS - 60_000 }], "suggestions": [{ "user": new, "mutuals": 2 }] })
}
fn ready() -> Value { let h = home(); json!({ "me": h["me"], "profile": {}, "ops": [], "relationships": h["relationships"], "presences": [{ "userId": long(2), "status": "online" }], "channels": h["channels"] }) }
pub(super) fn paths(a: &mut App) -> Vec<(u32, String)> { calls(&a.asks()).into_iter().map(|c| (c.0, c.2)).collect() }
fn asked(v: &[(u32, String)], p: &str) -> usize { v.iter().filter(|c| c.1.starts_with(p)).count() }
/// Signed in some other day, opened again.
fn again() -> App { let mut a = mac(); a.move_in_as(&long(1)); let kept: House = serde_json::from_str(&a.saved()).expect("reads"); let mut a = App::new(kept); a.resize(1470.0, 849.0, 1.0, [0.0; 2]); a.clock(MS, 420); a }
fn all_there(a: &App) { let v = who(a, &long(2)); assert_eq!((a.house.rooms[v].bond, a.house.rooms[v].line.as_str(), a.house.rooms[v].many), (Bond::Friend, "awake", 7)); assert!(a.house.posts.iter().any(|p| p.id == long(50))); assert!(!a.house.rooms[who(a, &long(4))].why.is_empty()); let bad = who(a, &long(3)); assert!(a.house.rooms[bad].bond == Bond::Blocked && !a.talks().contains(&To::One(bad)), "the conversation with somebody blocked stays out of sight"); }

#[test] fn opening_the_app_asks_once_and_the_line_does_not_ask_again() {
    let mut a = again(); a.tick(0.01); let c = paths(&mut a); assert_eq!(c.iter().map(|c| c.1.as_str()).collect::<Vec<_>>(), ["/api/home"]); a.tick(0.01); assert!(paths(&mut a).is_empty(), "once");
    a.answer(c[0].0, 200, &home().to_string()); all_there(&a); assert!(a.asks().contains(&Ask::Socket { on: true })); a.socket(true); say(&mut a, "READY", ready()); rest(&mut a); all_there(&a); assert!(a.house.rooms[who(&a, &long(2))].here, "who is here only the line knows");
    let c = paths(&mut a); assert_eq!((asked(&c, "/api/home"), asked(&c, "/api/feed"), asked(&c, "/api/stories/feed"), asked(&c, "/api/relationships/suggestions")), (0, 0, 0, 0), "{c:?}"); assert!(!c.iter().any(|c| c.1.contains("by-ids") && c.1.contains(&long(2))), "{c:?}");
}
#[test] fn signing_in_shows_all_of_it_whichever_comes_first() {
    for line_first in [true, false] { let mut a = mac(); a.asks(); a.move_in_as(&long(1)); a.clock(MS, 420); let c = paths(&mut a); let h = c.iter().find(|c| c.1 == "/api/home").expect("asked").0; a.socket(true); if line_first { say(&mut a, "READY", ready()); rest(&mut a); let c = paths(&mut a); assert_eq!((asked(&c, "/api/home"), asked(&c, "/api/feed"), asked(&c, "/api/profiles")), (0, 0, 0), "it is on its way: {c:?}"); }
        a.answer(h, 200, &home().to_string()); if !line_first { say(&mut a, "READY", ready()); } rest(&mut a); all_there(&a); let c = paths(&mut a); assert_eq!((asked(&c, "/api/home"), asked(&c, "/api/feed")), (0, 0), "{c:?}"); }
}
#[test] fn without_it_everything_is_asked_for_by_itself() {
    // an old server, when the app opens
    let mut a = again(); a.tick(0.01); let c = paths(&mut a); a.answer(c[0].0, 404, "{}"); let c = paths(&mut a); assert_eq!(c[0].1, "/api/me"); a.answer(c[0].0, 200, "{}"); assert!(a.asks().contains(&Ask::Socket { on: true })); a.socket(true); say(&mut a, "READY", ready()); rest(&mut a); let c = paths(&mut a); assert_eq!((asked(&c, "/api/home"), asked(&c, "/api/feed"), asked(&c, "/api/stories/feed"), asked(&c, "/api/relationships/suggestions")), (0, 1, 1, 1), "{c:?}"); assert!(asked(&c, "/api/profiles/by-ids") > 0);
    // a server that has a bad moment, after signing in
    let mut a = mac(); a.asks(); a.move_in_as(&long(1)); a.clock(MS, 420); let h = paths(&mut a).into_iter().find(|c| c.1 == "/api/home").expect("asked").0; a.socket(true); say(&mut a, "READY", ready()); a.asks(); a.answer(h, 500, ""); let c = paths(&mut a); assert_eq!((asked(&c, "/api/home"), asked(&c, "/api/feed")), (0, 1), "{c:?}");
    // no net at all when the app opens: it tries again, and is still signed in
    let mut a = again(); a.tick(0.01); let c = paths(&mut a); a.answer(c[0].0, 0, ""); a.tick(0.01); assert!(paths(&mut a).is_empty() && a.net.on()); a.clock(MS + 9_000, 420); a.tick(0.01); assert_eq!(paths(&mut a)[0].1, "/api/home");
    // signed out elsewhere
    let mut a = again(); a.tick(0.01); let c = paths(&mut a); a.answer(c[0].0, 401, "{}"); assert!(!a.net.on());
}
#[test] fn half_an_emoji_does_not_take_the_rest_with_it() {
    use super::super::net::read;
    for (sent, text) in [(r#"{"a":"hi \ud83d you"}"#, "hi  you"), (r#"{"a":"\ud83d\ude00\ud83d"}"#, "😀"), (r#"{"a":"\udE00ก\u0e01"}"#, "กก"), (r#"{"a":"\\ud83d \ud83d"}"#, "\\ud83d "), (r#"{"a":"\ud83d\n\"x\""}"#, "\n\"x\"")] { assert_eq!(read(sent).expect(sent)["a"].as_str(), Some(text), "{sent}"); }
    for no in ["", "{", "\\", r#"{"a":"\ud83d"#, r#"{"a":"\"#, "\\ก", "\\u12"] { assert!(read(no).is_none(), "{no}"); }
    let mut a = again(); a.tick(0.01); let c = paths(&mut a); let mut h = home().to_string(); h = h.replace("\"statusText\":\"awake\"", "\"statusText\":\"awake\\ud83d\""); assert!(h.contains("ud83d")); a.answer(c[0].0, 200, &h); all_there(&a);
}
#[test] fn a_server_that_cannot_give_the_first_screen_is_asked_for_its_parts() {
    let mut a = again(); a.tick(0.01); let c = paths(&mut a); a.answer(c[0].0, 500, ""); let c = paths(&mut a); assert_eq!(c[0].1, "/api/me"); a.answer(c[0].0, 200, "{}"); a.socket(true); say(&mut a, "READY", ready()); let c = paths(&mut a); let h = c.iter().find(|c| c.1 == "/api/home").expect("it may have come round").0; a.answer(h, 500, ""); let c = paths(&mut a); assert_eq!((asked(&c, "/api/home"), asked(&c, "/api/feed")), (0, 1), "{c:?}");
}
/// Signed out, on the page of somebody real, as a link in a bio leads there.
fn by_link(k: usize) -> App { let mut a = mac(); a.clock(MS, 420); a.asks(); a.go("/@vex"); let c = paths(&mut a); a.answer(c[0].0, 200, &json!({ "user": person(&long(k), "Vex"), "profile": {} }).to_string()); rest(&mut a); assert_eq!(a.place, Place::Page(who(&a, &long(k)))); a }
#[test] fn what_the_sample_counts_stays_in_the_sample_house() {
    let mut a = mac(); let (n, m) = (a.waiting(Place::Chats), a.waiting(Place::People)); assert!(n > 0 && m > 0); a.said("raven", "มาเร็ว".into(), None); rest(&mut a); assert_eq!(a.waiting(Place::Chats), n + 1); assert!(!a.asks().iter().any(|x| matches!(x, Ask::Badge { n: 1.. })), "not in the Dock"); assert_eq!(a.net.badge, Some(0));
    // beside somebody who exists none of it is said: not in the bar, not on a page that counts letters
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] { for (y, _) in eras() {
        let mut a = by_link(5); a.resize(w, h, 1.0, [0.0; 2]); let i = who(&a, &long(5)); a.house.rooms[i].era = Some(Wear { id: y.into(), ..Wear::default() }); a.web.rev += 1; rest(&mut a); assert!(a.waiting(Place::Chats) + a.waiting(Place::People) == 0); for k in ["@mail", "@asks", "@online"] { assert_eq!(a.tells(i, k).as_deref(), Some("0"), "{y} {k}"); }
        a.act(Act::Tab(Place::Feed)); rest(&mut a); assert_eq!(a.waiting(Place::Chats), n, "at home they are there"); let k = who(&a, "kittie"); a.enter("kittie"); rest(&mut a); assert_eq!(a.waiting(Place::Chats), n); assert_ne!(a.tells(k, "@mail").as_deref(), Some("0"));
    } }
    // your own are counted, in the Dock too, and are gone from it when you sign out
    let mut a = again(); a.tick(0.01); let c = paths(&mut a); a.answer(c[0].0, 200, &home().to_string()); a.socket(true); say(&mut a, "READY", ready()); a.frame(); a.tick(0.1); a.asks(); let v = 1; a.house.rooms[v].unread = 3; a.tick(0.1); let u = a.unheard(); assert!(u >= 3 && a.asks().contains(&Ask::Badge { n: u })); a.act(Act::SignOut); rest(&mut a); assert!(!a.net.on()); assert!(a.asks().contains(&Ask::Badge { n: 0 }), "the Dock forgets it");
}
#[test] fn nothing_is_said_to_be_done_that_needs_an_account() {
    use super::super::account::{About, Desk, Do}; let k = 4; let mut a = by_link(k); let i = who(&a, &long(k));
    for w in [Act::Add(i), Act::Pop(To::One(i)), Act::Open(To::One(i)), Act::Desk(Do::Open(Desk::Tell(About::Room(i)))), Act::Desk(Do::Open(Desk::Block(i)))] { a.act(w); assert!(matches!(a.over, Some(over::Over::Desk(Desk::Up))), "{w:?}"); assert_eq!(a.house.rooms[i].bond, Bond::None); assert!(a.toast.is_none()); a.act(Act::Shut); assert!(a.mine.wish.is_none(), "changed their mind"); }
    a.act(Act::Add(who(&a, "kittie"))); assert!(a.over.is_none(), "the samples are there to try");
}
#[test] fn whoever_joins_from_a_link_stays_there_and_the_request_is_sent() {
    for home_first in [true, false] { let k = 4; let mut a = by_link(k); a.act(Act::Add(who(&a, &long(k)))); a.asks(); a.move_in_as(&long(1)); a.clock(MS, 420); let c = paths(&mut a); let (h, p) = (c.iter().find(|c| c.1 == "/api/home").expect("home").0, c.iter().find(|c| c.1 == "/api/profiles/vex").expect("them").0);
        let them = json!({ "user": person(&long(k), "Vex"), "profile": {} }).to_string(); let all = home().to_string(); for (n, t) in if home_first { [(h, &all), (p, &them)] } else { [(p, &them), (h, &all)] } { a.answer(n, 200, t); }
        rest(&mut a); let i = who(&a, &long(k)); assert_eq!(a.place, Place::Page(i)); assert_eq!(a.house.rooms[i].bond, Bond::Asked); let c = calls(&a.asks()); assert_eq!(c.iter().filter(|c| c.1 == "PUT" && c.2 == format!("/api/relationships/{}", long(k))).count(), 1, "{c:?}"); assert!(a.mine.wish.is_none()); }
}
fn told(a: &mut App, t: &str) -> bool { a.frame(); a.spoken().iter().any(|s| s.words.contains(t)) }
#[test] fn a_conversation_on_its_way_is_said_to_be_and_no_other_is_opened_for_it() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        // opened by its address with a house that is known already: somebody wrote meanwhile, and that stays unread
        let mut a = again(); a.resize(w, h, 1.0, [0.0; 2]); let v = a.meet(&person(&long(2), "Vex")); a.house.rooms[v].bond = Bond::Friend; a.house.rooms[v].chat = Some("c-vex".into()); a.house.rooms[v].last = MS - 9_000; a.house.rooms[v].unread = 2;
        a.go(&format!("/app/chat/{}", long(70))); shell(&mut a); rest(&mut a); assert_eq!((a.place, a.chat), (Place::Chats, None)); assert!(told(&mut a, "กำลังเปิดแชท"), "{w}"); assert_eq!(a.house.rooms[v].unread, 2, "nobody has read that");
        // no net: said, and what is here can be read
        let c = paths(&mut a); let c = c.iter().find(|c| c.1 == "/api/home").expect("asked").0; a.answer(c, 0, ""); rest(&mut a); assert!(!told(&mut a, "กำลังเปิดแชท")); assert!(if w > 1000.0 { told(&mut a, "ยังต่อไม่ติด กำลังลองใหม่") } else { spot(&a, Act::Open(To::One(v))).is_some() });
        // the first screen has it: open at once, before the line
        a.clock(MS + 60_000, 420); a.tick(0.01); let c = paths(&mut a); let c = c.iter().find(|c| c.1 == "/api/home").expect("again").0; let mut d = home(); d["channels"].as_array_mut().expect("some").push(json!({ "id": long(70), "type": "dm", "members": [person(&long(1), "Me"), person(&long(4), "New")], "lastMessageId": null, "lastReadMessageId": null }));
        a.answer(c, 200, &d.to_string()); rest(&mut a); let to = To::One(who(&a, &long(4))); assert_eq!(a.chat, Some(to)); assert!(told(&mut a, "ยังไม่เคยคุยกัน ทักก่อนเลย") && !told(&mut a, "กำลังเปิดแชท"), "nothing was said yet, and that is known");
    }
}
#[test] fn a_conversation_that_is_not_there_is_said_not_to_be() {
    let mut a = again(); a.tick(0.01); a.go("/app/chat/nowhere"); let c = paths(&mut a); a.answer(c[0].0, 200, &home().to_string()); rest(&mut a); assert!(told(&mut a, "กำลังเปิดแชท"), "the line may know of it"); a.socket(true); say(&mut a, "READY", ready()); for _ in 0..30 { a.tick(1.0 / 60.0); } assert!(told(&mut a, "ไม่เจอแชทนี้")); let said = a.spoken().into_iter().find(|s| s.words.contains("ไม่เจอแชทนี้")).expect("said").at; let f = a.field().expect("where one writes"); assert!(said[1] + said[3] < f.y, "not on the field: {said:?}"); rest(&mut a); assert_eq!(a.chat, Some(To::One(who(&a, &long(2)))));
    // where no line gets through, the first screen has the last word
    let mut a = again(); a.tick(0.01); a.go("/app/chat/nowhere"); let c = paths(&mut a); a.answer(c[0].0, 200, &home().to_string()); a.socket(false); a.tick(0.01); a.clock(MS + 30_000, 420); for _ in 0..30 { a.tick(1.0 / 60.0); } assert!(told(&mut a, "ไม่เจอแชทนี้"));
    // whoever opened another one meanwhile stays there
    let mut a = again(); a.tick(0.01); let c = paths(&mut a); a.answer(c[0].0, 200, &home().to_string()); a.go("/app/chat/nowhere"); let v = To::One(who(&a, &long(2))); a.act(Act::Open(v)); a.socket(true); say(&mut a, "READY", ready()); for _ in 0..30 { a.tick(1.0 / 60.0); } assert!(!told(&mut a, "ไม่เจอแชทนี้")); assert_eq!(a.chat, Some(v));
}
#[test] fn words_that_have_not_come_yet_are_not_said_to_be_missing() {
    let mut a = again(); a.tick(0.01); let c = paths(&mut a); let mut d = home(); d["channels"][0]["lastMessageId"] = json!("0190a0a0-0000-7000-8000-0000000000aa"); a.answer(c[0].0, 200, &d.to_string()); let v = To::One(who(&a, &long(2))); a.act(Act::Open(v)); rest(&mut a); assert!(told(&mut a, "รอข้อความแป๊บนึง") && !told(&mut a, "ยังไม่เคยคุยกัน"));
    a.socket(true); let mut r = ready(); r["channels"] = d["channels"].clone(); say(&mut a, "READY", r); let c = paths(&mut a); let m = c.iter().find(|c| c.1.contains("/messages")).expect("asked for").0; assert!(told(&mut a, "รอข้อความแป๊บนึง")); a.answer(m, 200, r#"{"messages":[]}"#); assert!(!told(&mut a, "รอข้อความแป๊บนึง"));
}
/// Nobody you know knows them: no sound, no banner, no number, and nothing of them in the list of chats.
#[test] fn somebody_nobody_knows_waits_quietly() {
    let mut a = again(); a.tick(0.01); let c = paths(&mut a); a.answer(c[0].0, 200, &home().to_string()); a.socket(true); say(&mut a, "READY", ready()); a.frame(); a.tick(0.1); a.asks(); let rings = |a: &mut App| a.asks().iter().filter(|x| matches!(x, Ask::Ring { .. })).count(); let badge = a.net.badge; let (k, m) = (long(70), long(71));
    say(&mut a, "RELATIONSHIP_ADD", json!({ "type": "pending_in", "tie": false, "user": person(&k, "No one") })); a.frame(); assert_eq!(rings(&mut a), 0); let i = who(&a, &k); assert!(a.house.rooms[i].far());
    let chat = long(72); say(&mut a, "CHANNEL_CREATE", json!({ "id": chat, "type": "dm", "tie": false, "members": [person(&m, "Writer"), person(&long(1), "Me")], "lastMessageId": "" })); say(&mut a, "MESSAGE_CREATE", json!({ "id": long(73), "channelId": chat, "authorId": m, "author": person(&m, "Writer"), "content": "hello?" })); a.frame(); a.tick(0.1);
    let w = who(&a, &m); assert_eq!(a.house.rooms[w].talk.len(), 1, "it is there to be read"); assert_eq!(rings(&mut a), 0); assert!(a.toast.is_none()); assert_eq!(a.net.badge, badge); assert!(a.house.rooms[w].far() && !a.talks().contains(&To::One(w)));
    // the server says so once you have answered: an ordinary one from then on
    say(&mut a, "CHANNEL_UPDATE", json!({ "id": chat, "type": "dm", "members": [person(&m, "Writer"), person(&long(1), "Me")], "lastMessageId": long(73) })); assert!(!a.house.rooms[w].far() && a.talks().contains(&To::One(w))); say(&mut a, "MESSAGE_CREATE", json!({ "id": long(74), "channelId": chat, "authorId": m, "author": person(&m, "Writer"), "content": "hi" })); assert_eq!(rings(&mut a), 1);
    // a friend of a friend asks as loudly as ever
    say(&mut a, "RELATIONSHIP_ADD", json!({ "type": "pending_in", "user": person(&long(75), "Near") })); assert_eq!(rings(&mut a), 1);
}
pub(super) fn in_line() -> App { let mut a = again(); a.tick(0.01); let c = paths(&mut a); a.answer(c[0].0, 200, &home().to_string()); a.socket(true); say(&mut a, "READY", ready()); a.frame(); a.tick(0.1); a.asks(); a }
/// Said while the server was away: it goes out by itself, in order, once, when the line is back. What the server refused does not.
#[test] fn what_the_net_kept_back_goes_out_by_itself() {
    let mut a = in_line(); let i = who(&a, &long(2)); let to = To::One(i); a.house.rooms[i].here = true; a.socket(false); a.socket(false); assert!(!a.house.rooms.iter().any(|r| r.here), "nobody is known to be here"); let mut sent = vec![];
    for t in ["one", "two", "three"] { a.utter(to, t.into(), None, None); for c in calls(&a.asks()) { if c.2.ends_with("/messages") { sent.push(c.3["content"].clone()); a.answer(c.0, 0, ""); } } } assert_eq!(sent, ["one"], "nothing overtakes what did not get there"); let mine = |a: &App| a.house.talk(to).iter().filter(|m| m.me && !m.id.starts_with("0190")).map(|m| (m.text.clone(), m.state)).collect::<Vec<_>>(); assert!(mine(&a).iter().all(|m| m.1 == State::Failed)); assert!(a.house.talk(to).iter().filter(|m| m.state == State::Failed).all(|m| a.waits(m)), "it is said that it waits");
    a.socket(true); say(&mut a, "READY", ready()); let mut out = vec![]; for _ in 0..8 { for c in calls(&a.asks()) { if c.1 == "POST" && c.2.ends_with("/messages") { out.push(c.3["content"].as_str().unwrap_or("").to_string()); let n = out.len(); if out.last().is_some_and(|t| t == "two") { a.answer(c.0, 403, r#"{"error":{"code":"no"}}"#); } else { a.answer(c.0, 200, &json!({ "message": { "id": long(80 + n), "createdAt": MS } }).to_string()); } } } }
    assert_eq!(out, ["one", "two", "three"]); say(&mut a, "READY", ready()); assert!(!calls(&a.asks()).iter().any(|c| c.2.ends_with("/messages")), "what was refused waits for you"); assert_eq!(mine(&a), [("two".to_string(), State::Failed)]);
}
#[test] fn what_you_reported_or_blocked_stays_gone() {
    let mut a = in_line(); let (k, g) = (long(2), long(60)); let i = who(&a, &k); say(&mut a, "CHANNEL_CREATE", json!({ "id": g, "type": "group", "name": "us", "members": [person(&k, "Vex"), person(&long(61), "Other"), person(&long(1), "Me")], "lastMessageId": "" })); let to = a.where_is(&g).expect("a group");
    let from = |a: &mut App, n: usize, by: &str, t: &str| say(a, "MESSAGE_CREATE", json!({ "id": long(n), "channelId": g, "authorId": by, "author": person(by, "x"), "content": t })); from(&mut a, 62, &long(61), "hi"); from(&mut a, 63, &k, "secret words"); a.hide_it_now(&long(62)); assert!(a.house.talk(to).iter().all(|m| m.text != "hi")); let kept: House = serde_json::from_str(&a.saved()).expect("reads"); assert_eq!(kept.account.map(|h| h.hid), Some(vec![long(62)]), "also after closing the app");
    a.shun(i); a.act(Act::Open(to)); rest(&mut a); let said: Vec<String> = a.spoken().into_iter().map(|s| s.words).collect(); assert!(!said.iter().any(|t| t.contains("secret words") || t.contains("Vex")), "{said:?}"); assert!(said.iter().any(|t| t.contains("คนที่บล็อกไว้"))); a.asks(); from(&mut a, 64, &k, "again"); assert!(!a.asks().iter().any(|x| matches!(x, Ask::Ring { .. }))); let at = a.place; a.act(Act::Card(i)); assert_eq!(a.place, at, "their page does not open");
}
#[test] fn nothing_of_theirs_stays_once_they_have_signed_out() { let mut a = in_line(); a.act(Act::SignOut); let asks = a.asks(); let at = |k: &Ask| asks.iter().position(|x| x == k); assert!(at(&Ask::Save).is_some() && at(&Ask::Forget) > at(&Ask::Save), "{asks:?}"); }
/// The number on the app's icon: nothing for the sample's people, nothing left of them after signing in, and nothing of yours after signing out.
#[test] fn the_icon_counts_only_what_somebody_real_wrote() {
    let last = |a: &mut App| { a.tick(0.01); a.asks().into_iter().filter_map(|x| match x { Ask::Badge { n } => Some(n), _ => None }).last() };
    let mut a = mac(); assert!(a.unheard() > 0, "the sample has unread ones"); assert_eq!((last(&mut a), a.net.badge), (Some(0), Some(0))); a.move_in_as(&long(1)); a.clock(MS, 420); let h = paths(&mut a).into_iter().find(|c| c.1 == "/api/home").expect("asked").0; a.answer(h, 200, &home().to_string()); a.socket(true); say(&mut a, "READY", ready()); a.act(Act::Shut); a.frame(); assert_eq!(last(&mut a), None, "still none");
    say(&mut a, "MESSAGE_CREATE", json!({ "id": long(73), "channelId": "c-vex", "authorId": long(2), "author": person(&long(2), "Vex"), "content": "hello" })); assert_eq!(last(&mut a), Some(1)); a.act(Act::SignOut); assert_eq!(last(&mut a), Some(0));
}
/// As many as there are from the moment they can be counted, and the same however often the server is asked.
#[test] fn what_is_unread_does_not_change_by_itself() {
    let said = |k: usize, by: usize| json!({ "id": long(k), "channelId": "c-vex", "authorId": long(by), "author": person(&long(by), "x"), "content": format!("no {k}"), "createdAt": MS - 1000 + k as i64 }); let mut h = home(); (h["channels"][0]["lastMessageId"], h["channels"][0]["lastReadMessageId"]) = (json!(long(35)), json!(long(30))); let mut r = ready(); r["channels"] = h["channels"].clone();
    let mut a = again(); a.tick(0.01); let c = paths(&mut a); a.answer(c[0].0, 200, &h.to_string()); a.socket(true); say(&mut a, "READY", r.clone()); let to = a.where_is("c-vex").expect("a conversation"); assert_eq!(a.house.unread(to), 1, "something is there; nobody knows yet how much"); a.frame(); a.tick(0.1);
    let c = paths(&mut a); let t = c.iter().find(|c| c.1.starts_with("/api/channels/c-vex/messages")).unwrap_or_else(|| panic!("{c:?}")).0; a.answer(t, 200, &json!({ "messages": (28..36).rev().map(|k| said(k, 2)).collect::<Vec<_>>() }).to_string()); assert_eq!(a.house.unread(to), 5, "counted when they are here"); a.socket(false); a.socket(true); say(&mut a, "READY", r.clone()); assert_eq!(a.house.unread(to), 5, "and not only when the line comes back");
    // read here; what the server says next was on its way before it knew
    a.act(Act::Open(to)); rest(&mut a); assert_eq!(a.house.unread(to), 0); a.act(Act::Tab(Place::Feed)); rest(&mut a); say(&mut a, "CHANNEL_UPDATE", h["channels"][0].clone()); assert_eq!(a.house.unread(to), 0, "nothing comes back");
    say(&mut a, "MESSAGE_CREATE", said(36, 2)); say(&mut a, "MESSAGE_CREATE", said(37, 2)); assert_eq!(a.house.unread(to), 2); say(&mut a, "MESSAGE_CREATE", said(38, 1)); assert_eq!(a.house.unread(to), 0, "answered on another machine");
}
/// The server says why it does not take something: that is said in our words, and what was typed is still there to be mended.
#[test] fn what_the_server_will_not_have_says_why_and_keeps_the_words() {
    let no = |code: &str, about: &str| json!({ "error": { "code": code, "message": "x", "about": about } }).to_string();
    let mut a = in_line(); let i = who(&a, &long(2)); let to = To::One(i); a.house.rooms[i].bond = Bond::Friend; a.act(Act::Open(to)); rest(&mut a); a.asks(); a.utter(to, "see http://1.2.3.4".into(), None, None); let c = calls(&a.asks()).into_iter().find(|c| c.2.ends_with("/messages")).expect("sent"); a.answer(c.0, 400, &no("cannot_link", "number")); rest(&mut a);
    assert!(a.spoken().iter().any(|s| s.words.contains("มีแต่ตัวเลข")), "it stands under the message"); let k = a.house.talk(to).iter().position(|m| m.state == State::Failed).expect("not lost"); a.act(Act::Again(to, k)); assert_eq!(a.drafts.get(&to).map(String::as_str), Some("see http://1.2.3.4")); assert!(!a.house.talk(to).iter().any(|m| m.state == State::Failed)); assert!(!calls(&a.asks()).iter().any(|c| c.2.ends_with("/messages")), "the same is not sent again");
    a.house.posts.push(Post { id: long(70), by: long(2), text: "hi".into(), when: MS, ..Post::default() }); a.go_to_post(long(70)); a.asks(); let under = a.whom("note").expect("it is open"); a.send_off(under, "bad word"); let c = calls(&a.asks()).into_iter().find(|c| c.2.ends_with("/comments")).expect("sent"); a.answer(c.0, 400, &no("cannot_post", "slur")); let p = a.house.posts.iter().find(|p| p.id == long(70)).expect("there"); assert_eq!((p.notes.len(), p.notes[0].text.as_str()), (1, "bad word"), "it stands where it was said, for you alone"); rest(&mut a); assert!(a.spoken().iter().any(|s| s.words.contains("มีคำที่ใช้ตรงนี้ไม่ได้"))); let k = a.house.posts.iter().position(|p| p.id == long(70)).expect("there"); press(&mut a, Act::Again(under, 0)); assert_eq!(a.text("note"), "bad word"); let p = &a.house.posts[k]; assert!(p.notes.is_empty() && p.said == 0);
}
#[test] fn a_line_in_a_guestbook_can_be_told_about() {
    let mut a = in_line(); let i = who(&a, &long(2)); a.meet(&person(&long(61), "Other")); a.house.rooms[i].handle = "vex".into(); a.house.rooms[i].book = vec![Note { raw: String::new(), id: long(71), by: long(61), text: "nasty".into(), when: MS, ago: 0 }, Note { raw: String::new(), id: long(72), by: long(2), text: "fine".into(), when: MS, ago: 0 }];
    a.lift_up(over::Over::Shelf(i, shelf::Shelf::Book)); rest(&mut a); a.asks(); press(&mut a, Act::Desk(account::Do::Open(account::Desk::More(account::About::Wall(i, 0))))); press(&mut a, Act::Desk(account::Do::Open(account::Desk::Tell(account::About::Wall(i, 0))))); press(&mut a, Act::Desk(account::Do::Reason(0))); let asks = press(&mut a, Act::Desk(account::Do::Send)); let c = calls(&asks).into_iter().find(|c| c.2 == "/api/reports").expect("sent");
    assert_eq!(c.3["target"], json!({ "kind": "guestbook", "entryId": long(71), "userId": long(61) })); a.answer(c.0, 200, r#"{"ok":true}"#); assert_eq!(a.house.rooms[i].book.iter().map(|n| n.text.as_str()).collect::<Vec<_>>(), ["fine"]);
}
/// Some networks let no open line through, only ordinary requests: messages are read, come in and go out all the same.
#[test] fn without_a_line_it_asks_instead() {
    let mut a = again(); a.tick(0.01); let c = paths(&mut a); a.answer(c[0].0, 200, &home().to_string()); let i = who(&a, &long(2)); let to = To::One(i); a.house.rooms[i].talk.clear(); a.house.rooms[i].last = MS; /* the line hangs: nobody says that it failed */ a.act(Act::Open(to)); rest(&mut a);
    assert!(a.spoken().iter().any(|s| s.words.contains("รอข้อความ")), "not that they never talked"); assert!(!a.spoken().iter().any(|s| s.words.contains("ยังไม่เคยคุยกัน"))); let talk = |a: &mut App| calls(&a.asks()).into_iter().filter(|c| c.1 == "GET" && c.2.contains("/messages")).collect::<Vec<_>>(); let c = talk(&mut a); assert!(!c.is_empty(), "asked for at once");
    let said = |n: usize| json!({ "messages": [{ "id": long(90 + n), "channelId": "c", "authorId": long(2), "content": format!("line {n}"), "createdAt": MS + n as i64 }] }).to_string(); for x in &c { a.answer(x.0, 200, &said(1)); } assert!(a.house.talk(to).iter().any(|m| m.text == "line 1"));
    a.clock(MS + 9_000, 420); a.tick(0.1); let c = talk(&mut a); assert!(!c.is_empty(), "and again after some seconds"); for x in &c { a.answer(x.0, 200, &said(2)); } assert!(a.house.talk(to).iter().any(|m| m.text == "line 2"));
    a.clock(MS + 40_000, 420); a.tick(0.1); assert!(calls(&a.asks()).iter().any(|c| c.2 == "/api/home"), "and who wrote elsewhere"); a.socket(true); say(&mut a, "READY", ready()); for _ in 0..6 { for x in talk(&mut a) { a.answer(x.0, 200, &said(2)); } a.tick(0.1); } a.clock(MS + 60_000, 420); a.tick(0.1); let c = talk(&mut a); assert!(c.is_empty(), "not once there is a line: {c:?}");
}
/// Whose house it is and who is signed in are kept in two places. When they do not agree, nobody sees anything of the other's.
#[test] fn a_login_of_somebody_else_does_not_open_this_house() {
    let mut a = inside(); let v = who(&a, "01a-vex"); a.act(Act::Open(To::One(v))); shell(&mut a); a.act(Act::Type("talk")); a.typed("ของฉันคนเดียว", false); let kept: House = serde_json::from_str(&a.saved()).expect("reads"); let mut a = open(kept, 390.0, 844.0); a.net.on(); let mut home = None; for _ in 0..4 { rest(&mut a); if let Some(c) = calls(&a.asks()).into_iter().find(|c| c.2 == "/api/home") { home = Some(c); break; } } let c = home.expect("asked who it is");
    a.answer(c.0, 200, &json!({ "me": person("01b-zoe", "Zoe"), "relationships": [{ "type": "friend", "user": person("01b-ida", "Ida") }], "channels": [], "posts": [], "stories": [], "crews": [] }).to_string()); rest(&mut a);
    assert_eq!(a.house.rooms[0].id, "01b-zoe"); assert!(a.house.find("01a-vex").is_none() && a.net.on()); assert!(!a.drafts.values().any(|d| d.contains("ของฉัน")), "what was half written is not theirs");
    let c = calls(&a.asks()).into_iter().find(|c| c.2 == "/api/home").expect("their own first screen is asked for"); a.answer(c.0, 200, &json!({ "me": person("01b-zoe", "Zoe"), "relationships": [{ "type": "friend", "user": person("01b-ida", "Ida") }], "channels": [], "posts": [], "stories": [], "crews": [] }).to_string()); rest(&mut a); assert!(a.house.find("01b-ida").is_some()); assert_eq!(a.house.rooms[0].name, "Zoe");
    // the line says the same, when it is quicker
    say(&mut a, "READY", json!({ "me": person("01a-me", "Me"), "profile": {}, "relationships": [], "presences": [], "channels": [] })); rest(&mut a); assert_eq!(a.house.rooms[0].id, "01a-me"); assert!(a.house.find("01b-ida").is_none());
}
