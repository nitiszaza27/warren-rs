//! The account sheets, used by hand and with a pretend server.
use super::*;
use super::super::account::{About, Desk, Do, Last};
use super::super::settings::Set;

/// The page of one subject, or the list of them.
fn set_at(a: &mut App, s: Set) { a.act(Act::Set(s)); shell(a); rest(a); }
fn open_at(a: &mut App, d: Desk) { a.act(Act::Desk(Do::Open(d))); shell(a); rest(a); }
fn write(a: &mut App, id: &'static str, t: &str) { press(a, Act::Type(id)); assert_eq!(a.field().map(|f| f.id), Some(id.into())); a.typed(t, false); a.frame(); }
fn last(a: &mut App) -> (u32, String, String, Value) { calls(&a.asks()).pop().expect("something was asked of the server") }
fn at(a: &App) -> Option<Desk> { match a.over { Some(over::Over::Desk(d)) => Some(d), _ => None } }

/// The face and the name at the head of the three dots lead to whoever it is about.
#[test] fn the_head_of_the_three_dots_leads_to_them() {
    let mut a = inside(); let k = (1..a.house.rooms.len()).find(|i| a.house.rooms[*i].bond == Bond::Friend).expect("a friend"); a.act(Act::Open(To::One(k))); rest(&mut a); open_at(&mut a, Desk::More(About::Room(k))); rest(&mut a);
    press(&mut a, Act::Desk(Do::Look(k))); rest(&mut a); assert_eq!((a.place, a.over.is_none()), (Place::Page(k), true));
}
#[test] fn joining_asks_what_it_needs_and_ends_on_your_own_page() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0), (320.0, 568.0)] {
        let mut a = open(sample(), w, h); a.act(Act::Door); shell(&mut a); rest(&mut a); press(&mut a, Act::Desk(Do::Open(Desk::Up))); assert_eq!(at(&a), Some(Desk::Up)); a.asks();
        write(&mut a, "a-name", "ลูน่า"); write(&mut a, "a-user", " @Luna2K "); write(&mut a, "a-born", "24/12/2548"); write(&mut a, "a-mail", "luna"); write(&mut a, "a-pass", "a made up one"); a.asks();
        press(&mut a, Act::Desk(Do::Send)); assert!(!a.asks().contains(&Ask::Human) && at(&a) == Some(Desk::Up), "the email is not one yet"); write(&mut a, "a-mail", "luna@example.com");
        a.asks(); let asks = press(&mut a, Act::Desk(Do::Send)); assert!(asks.contains(&Ask::Human), "is it a person? {asks:?}"); assert!(spot(&a, Act::Desk(Do::Send)).is_none(), "once"); a.human("yes");
        let c = last(&mut a); assert_eq!((c.1.as_str(), c.2.as_str()), ("POST", "/api/auth/register")); assert_eq!(c.3, json!({ "displayName": "ลูน่า", "username": "luna2k", "dateOfBirth": "2005-12-24", "email": "luna@example.com", "password": "a made up one", "human": "yes" }));
        a.answer(c.0, 409, r#"{"error":{"code":"taken","fields":{"username":"x"}}}"#); shell(&mut a); rest(&mut a); assert_eq!(at(&a), Some(Desk::Up)); assert_eq!(a.text("a-user").trim(), "@Luna2K", "nothing typed is lost"); assert_eq!(a.wrong_now(), ("a-user", Some("มีคนใช้ชื่อผู้ใช้นี้แล้ว")), "and it says what was wrong"); write(&mut a, "a-user", "luna3k"); press(&mut a, Act::Desk(Do::Send)); a.human("yes"); let c = last(&mut a);
        a.answer(c.0, 200, &json!({ "me": { "id": "01a-luna", "username": "luna3k", "displayName": "ลูน่า", "guest": false, "email": "luna@example.com", "emailVerified": false } }).to_string()); rest(&mut a); assert!(a.net.on() && a.place == Place::Page(0) && a.dress.to > 0.0 && a.over.is_none(), "dressing your page is the first thing there is"); assert!(a.quick() && a.worn(0).is_some() && ["2023", "2024"].iter().all(|y| spot(&a, Act::Era(nth(y))).is_some()), "in the first of three looks, with the others at hand"); assert!(a.says_now("title").contains("ลูน่า"), "under their own name"); assert!(a.house.rooms[0].era.as_ref().is_some_and(|e| e.words.is_empty()), "and nothing said in it"); assert!(!a.saved().contains("a made up one"));
    }
}
/// The day somebody was born in all the ways people write it: whoever cannot get past this is not coming back.
#[test] fn a_birthday_is_understood_however_it_is_written() {
    for t in ["3/5/1999", "03/05/1999", "03051999", " 03051999 ", "03052542", "3-5-2542", "3 5 1999", "1999-05-03", "19990503", "๐๓/๐๕/๒๕๔๒", "๐๓๐๕๒๕๔๒"] { assert_eq!(super::super::account::born(t).as_deref(), Some("1999-05-03"), "{t}"); }
    for t in ["", "1999", "31021999", "0305199", "031319990"] { assert_eq!(super::super::account::born(t), None, "{t}"); }
}
#[test] fn too_young_is_told_so_and_nothing_is_sent() { let mut a = mac(); open_at(&mut a, Desk::Up); write(&mut a, "a-name", "x"); write(&mut a, "a-user", "xx"); write(&mut a, "a-born", "1/1/2020"); write(&mut a, "a-pass", "12345678"); a.asks(); press(&mut a, Act::Desk(Do::Send)); assert!(!a.asks().iter().any(|x| matches!(x, Ask::Human | Ask::Call { .. })) && at(&a) == Some(Desk::Up)); }
#[test] fn the_check_that_fails_lets_you_try_again() { let mut a = mac(); open_at(&mut a, Desk::Try); write(&mut a, "a-name", "x"); press(&mut a, Act::Desk(Do::Send)); a.human(""); rest(&mut a); a.asks(); press(&mut a, Act::Desk(Do::Send)); a.human("t"); let c = last(&mut a); assert_eq!(c.2, "/api/auth/guest"); }
#[test] fn an_email_is_theirs_to_give_and_a_birthday_is_asked_for_once() {
    let mut a = mac(); open_at(&mut a, Desk::Up); for (f, t) in [("a-name", "Luna"), ("a-user", "luna2k"), ("a-born", "1/1/2001"), ("a-pass", "12345678")] { write(&mut a, f, t); } press(&mut a, Act::Desk(Do::Send)); a.human("t"); let c = last(&mut a); assert_eq!((c.2.as_str(), &c.3["email"]), ("/api/auth/register", &json!("")));
    // whoever came in with one press has no birthday yet; whoever gave one is not asked again
    for undated in [true, false] { let mut a = inside(); a.mine_is(&json!({ "id": "01a-me", "guest": true, "email": "", "dateOfBirth": if undated { "" } else { "2001-01-01" } })); open_at(&mut a, Desk::Claim); assert_eq!(spot(&a, Act::Type("a-born")).is_some(), undated); if undated { write(&mut a, "a-born", "1/1/2001"); } write(&mut a, "a-user", "luna2k"); write(&mut a, "a-pass", "12345678"); a.asks(); let c = calls(&press(&mut a, Act::Desk(Do::Send))).pop().expect("sent"); assert_eq!(c.2, "/api/auth/guest/claim"); assert_eq!(c.3.get("dateOfBirth"), undated.then_some(&json!("2001-01-01"))); }
}
#[test] fn every_sheet_draws_everywhere_and_can_be_left() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0), (320.0, 568.0), (760.0, 400.0)] { for signed in [false, true] {
        let mut a = if signed { let mut a = inside(); a.resize(w, h, 1.0, [0.0; 2]); rest(&mut a); a } else { open(sample(), w, h) }; let k = 1; let to = To::One(k); a.said(&a.house.rooms[k].id.clone(), "hi".into(), None); let m = a.house.talk(to).len() - 1;
        for d in [Desk::In, Desk::Up, Desk::Try, Desk::Forgot, Desk::Claim, Desk::Set(Set::Write), Desk::Set(Set::Seen), Desk::Set(Set::Style), Desk::Me, Desk::Mail, Desk::Pass, Desk::Set(Set::Blocked), Desk::Gone, Desk::Out, Desk::Set(Set::Ais), Desk::Held, Desk::Shut, Desk::More(About::Room(k)), Desk::More(About::Said(to, m)), Desk::Tell(About::Said(to, m)), Desk::Block(k)] {
            open_at(&mut a, d); assert!(!a.frame().is_empty()); assert_eq!(at(&a), Some(d), "{w}x{h}"); let p = spot(&a, Act::Shut).unwrap_or_else(|| panic!("no way out of {d:?} at {w}x{h}")); tap(&mut a, p[0], p[1]); assert!(a.over.is_none());
        }
    } }
}
#[test] fn blocking_somebody_takes_everything_of_theirs_away_and_can_be_undone() {
    let mut a = mac(); let k = who(&a, "kittie"); assert!(a.house.posts.iter().any(|p| p.by == "kittie")); press(&mut a, Act::Tab(Place::People)); press(&mut a, Act::Card(k)); assert_eq!(a.place, Place::Page(k));
    press(&mut a, Act::Desk(Do::Open(Desk::More(About::Room(k))))); press(&mut a, Act::Desk(Do::Open(Desk::Block(k)))); press(&mut a, Act::Desk(Do::Send)); assert_ne!(a.place, Place::Page(k), "nobody stands in the page of somebody they blocked");
    assert!(!a.house.posts.iter().any(|p| p.by == "kittie" || p.notes.iter().any(|n| n.by == "kittie")) && !a.house.stories.iter().any(|s| s.by == "kittie") && !a.talks().contains(&To::One(k)) && !a.strangers().contains(&k)); a.texts.insert("find", "kittie".into()); assert!(!a.found().contains(&k));
    set_at(&mut a, Set::Blocked); press(&mut a, Act::Desk(Do::Unblock(k))); assert_eq!(a.house.rooms[k].bond, Bond::None);
}
#[test] fn blocking_over_the_server_comes_back_when_it_fails() { let mut a = inside(); let k = who(&a, "01a-vex"); a.asks(); open_at(&mut a, Desk::Block(k)); a.asks(); a.act(Act::Desk(Do::Send)); let c = last(&mut a); assert_eq!((c.1.as_str(), c.2.as_str()), ("PUT", "/api/relationships/01a-vex/block")); assert_eq!(a.house.rooms[k].bond, Bond::Blocked); a.answer(c.0, 500, "{}"); assert_eq!(a.house.rooms[k].bond, Bond::None); }
#[test] fn a_message_can_be_reported_and_is_gone_for_you() {
    let mut a = inside(); let k = who(&a, "01a-vex"); let to = To::One(k); say(&mut a, "MESSAGE_CREATE", json!({ "id": "01b-bad", "channelId": "c-vex", "authorId": "01a-vex", "content": "something nasty", "createdAt": MS })); let m = a.house.talk(to).iter().position(|m| m.id == "01b-bad").expect("it came");
    press(&mut a, Act::Tab(Place::Chats)); press(&mut a, Act::Open(to)); a.act(Act::Menu(to, m)); rest(&mut a); press(&mut a, Act::Desk(Do::Open(Desk::More(About::Said(to, m))))); press(&mut a, Act::Desk(Do::Open(Desk::Tell(About::Said(to, m))))); assert!(spot(&a, Act::Desk(Do::Send)).is_none(), "say what it is first");
    press(&mut a, Act::Desk(Do::Reason(0))); press(&mut a, Act::Desk(Do::Also)); a.asks(); let asks = press(&mut a, Act::Desk(Do::Send)); let c = calls(&asks).pop().expect("sent"); assert_eq!(c.2, "/api/reports"); assert_eq!(c.3, json!({ "target": { "kind": "message", "channelId": "c-vex", "messageId": "01b-bad", "authorId": "01a-vex" }, "reason": "harassment", "block": true }));
    a.answer(c.0, 200, "{}"); rest(&mut a); assert!(a.over.is_none() && !a.house.talk(to).iter().any(|m| m.id == "01b-bad") && a.house.rooms[k].bond == Bond::Blocked);
}
#[test] fn deleting_the_account_needs_the_password_and_leaves_nothing_here() {
    let mut a = inside(); open_at(&mut a, Desk::Gone); a.asks(); a.act(Act::Desk(Do::Send)); assert!(calls(&a.asks()).is_empty() && a.net.on()); a.texts.insert("pass", "wrong".into()); a.act(Act::Desk(Do::Send)); let c = last(&mut a); assert_eq!(c.2, "/api/me/delete"); a.answer(c.0, 400, r#"{"error":{"code":"validation","fields":{"password":"no"}}}"#); assert!(a.net.on(), "still here"); assert_eq!(a.wrong_now(), ("pass", Some("รหัสผ่านไม่ถูก")));
    a.texts.insert("pass", "right".into()); a.act(Act::Desk(Do::Send)); let c = last(&mut a); a.answer(c.0, 200, r#"{"ok":true}"#); rest(&mut a); assert!(!a.net.on() && a.house.find("kittie").is_some() && !a.saved().contains("01a-me"));
}
#[test] fn settings_say_what_the_server_says_and_change_there() {
    let mut a = inside(); a.asks(); a.act(Act::Set(Set::Write)); let c = calls(&a.asks()).into_iter().find(|c| c.2 == "/api/me").expect("asks how it is"); a.answer(c.0, 200, &json!({ "me": { "id": "01a-me", "email": "me@example.com", "emailVerified": true, "guest": false }, "settings": { "dmPrivacy": "everyone", "status": "online" } }).to_string()); rest(&mut a);
    let asks = press(&mut a, Act::Desk(Do::Friends(true))); let c = calls(&asks).pop().expect("saved"); assert_eq!((c.1.as_str(), c.2.as_str(), c.3), ("PATCH", "/api/me/settings", json!({ "dmPrivacy": "friends" }))); assert!(spot(&a, Act::Desk(Do::Friends(false))).is_some());
}
#[test] fn an_address_leads_somewhere_and_the_shell_hears_where_you_are() {
    let mut a = mac(); let k = who(&a, "luna"); a.asks(); a.go("/app/@luna"); let c = last(&mut a); assert_eq!(c.2, "/api/profiles/luna"); a.answer(c.0, 404, "{}"); assert_eq!(a.place, Place::Feed, "an address is a real person's, never the sample's"); a.go("/app/sample/luna"); assert_eq!(a.at(), "/app/sample/luna"); assert_eq!(a.place, Place::Page(k)); a.asks(); a.tick(0.01); assert!(a.asks().contains(&Ask::At { path: a.at() })); a.tick(0.01); assert!(!a.asks().iter().any(|x| matches!(x, Ask::At { .. })), "told once"); a.go("/u/kittie"); let c = last(&mut a); a.answer(c.0, 0, ""); assert_eq!(a.place, Place::Page(k), "no net: you stay where you are");
    a.go("/settings"); assert_eq!(a.place, Place::Settings(Set::List)); a.go("/friends"); assert_eq!((a.place, at(&a)), (Place::Feed, Some(Desk::In)), "yours, and nobody is signed in: who are you?"); a.act(Act::Shut); a.act(Act::Tab(Place::People)); let p = a.at(); assert_eq!(p, "/app/sample/friends"); a.act(Act::Tab(Place::Feed)); a.go(&p); assert_eq!(a.place, Place::People); a.go("/@a<b>"); a.go("//"); a.go("/@"); a.go("/app"); a.go(""); let mut a = inside(); a.go("/channels/@me/c-vex"); assert_eq!(a.at(), "/app/chat/c-vex", "how the website used to call it"); a.act(Act::Tab(Place::Feed)); a.go("/app/chat/c-vex"); assert_eq!(a.place, Place::Chats); assert_eq!(a.chat, Some(To::One(who(&a, "01a-vex")))); a.asks();
    a.go("/@somebody"); let c = last(&mut a); assert_eq!(c.2, "/api/profiles/somebody"); a.answer(c.0, 200, &json!({ "user": person("01a-some", "Someone"), "profile": {} }).to_string()); assert_eq!(a.place, Place::Page(who(&a, "01a-some")));
}
#[test] fn every_address_we_give_leads_back() {
    let mut a = inside(); let vex = To::One(who(&a, "01a-vex")); for to in [Place::Feed, Place::Swipe, Place::Chats, Place::People, Place::Page(who(&a, "01a-vex"))] { a.act(Act::Tab(Place::Feed)); a.show(to); if to == Place::Chats { a.act(Act::Open(vex)); } rest(&mut a); let p = a.at(); a.show(if to == Place::People { Place::Feed } else { Place::People }); rest(&mut a); a.go(&p); assert_eq!(a.at(), p); if to != Place::Feed { assert_eq!(a.place, to); } }
    // one that nobody has told us about yet: the list, and the conversation as soon as it is known; not if you went on meanwhile
    let ready = json!({ "me": person("01a-me", "Me"), "profile": {}, "relationships": [], "presences": [], "channels": [{ "id": "c-new", "type": "dm", "members": [person("01a-me", "Me"), person("01a-new", "New")], "lastMessageId": null, "lastReadMessageId": null }] });
    a.go("/app/chat/c-new"); assert_eq!(a.place, Place::Chats); assert_ne!(a.at(), "/app/chat/c-new"); say(&mut a, "READY", ready); assert_eq!(a.at(), "/app/chat/c-new");
}
#[test] fn a_refused_sign_up_says_why() {
    let mut a = open(sample(), 1470.0, 849.0); a.act(Act::Door); shell(&mut a); rest(&mut a); press(&mut a, Act::Desk(Do::Open(Desk::Up))); write(&mut a, "a-name", "Me"); write(&mut a, "a-user", "taken"); write(&mut a, "a-born", "24/12/2005"); write(&mut a, "a-mail", "me@example.com"); write(&mut a, "a-pass", "a made up one"); press(&mut a, Act::Desk(Do::Send)); a.asks(); a.human("yes"); let c = last(&mut a);
    a.answer(c.0, 409, &json!({ "error": { "code": "taken", "fields": { "username": "taken" } } }).to_string()); rest(&mut a); assert!(!a.net.on()); assert_eq!(at(&a), Some(Desk::Up), "still where it was asked"); assert_eq!(a.mine.wrong, Some("มีคนใช้ชื่อผู้ใช้นี้แล้ว"), "and it says why");
}
#[test] fn the_whole_of_the_settings_shows_where_there_is_room() {
    let mut a = inside(); set_at(&mut a, Set::Account); a.frame(); rest(&mut a); a.frame(); for d in [Act::Desk(Do::Open(Desk::Sure(Last::Out))), Act::Desk(Do::Open(Desk::Gone))] { let p = spot(&a, d.clone()).unwrap_or_else(|| panic!("{d:?} cannot be seen")); assert!(p[1] < 849.0); }
}
#[test] fn whoever_only_looks_around_is_told_that_leaving_deletes_it() {
    let mut a = inside(); a.mine_is(&json!({ "id": "01a-me", "guest": true })); set_at(&mut a, Set::List); a.asks(); a.act(Act::SignOut); rest(&mut a); assert!(a.net.on() && !calls(&a.asks()).iter().any(|c| c.2.contains("logout")), "asked first"); assert_eq!(at(&a), Some(Desk::Out));
    press(&mut a, Act::Desk(Do::Open(Desk::Claim))); assert_eq!(at(&a), Some(Desk::Claim)); a.act(Act::Desk(Do::Back)); rest(&mut a); a.asks(); let asks = press(&mut a, Act::Desk(Do::Send)); assert_eq!(calls(&asks)[0].2, "/api/auth/logout"); assert!(!a.net.on() && !a.mine.guest && a.over.is_none());
}
#[test] fn a_wrong_password_does_not_sign_you_out() { let mut a = inside(); set_at(&mut a, Set::Write); a.act(Act::Desk(Do::Friends(true))); let c = last(&mut a); a.answer(c.0, 401, r#"{"error":{"code":"invalid_credentials"}}"#); assert!(a.net.on()); a.act(Act::Desk(Do::Friends(false))); let c = last(&mut a); a.answer(c.0, 401, r#"{"error":{"code":"unauthorized"}}"#); assert!(!a.net.on()); }
#[test] fn whether_new_people_may_find_you_is_asked_once_and_only_where_it_exists() {
    let mut a = inside(); a.act(Act::Dress); a.act(Act::Done); rest(&mut a); assert!(a.over.is_none(), "nothing is asked where the server has no such thing"); set_at(&mut a, Set::Seen); assert!(spot(&a, Act::Desk(Do::Found(true))).is_none()); a.back(); rest(&mut a);
    a.settings_are(&json!({ "dmPrivacy": "friends", "status": "online", "discover": false })); a.act(Act::Dress); a.act(Act::Done); shell(&mut a); rest(&mut a); assert_eq!(at(&a), Some(Desk::Open)); a.asks(); press(&mut a, Act::Shut); assert!(!calls(&a.asks()).iter().any(|c| c.1 == "PATCH" && c.2.contains("settings")), "no is no");
    a.act(Act::Dress); a.act(Act::Done); rest(&mut a); assert!(a.over.is_none(), "once"); let kept: House = serde_json::from_str(&a.saved()).expect("reads"); assert!(kept.account.is_some_and(|h| h.asked));
    set_at(&mut a, Set::Seen); a.asks(); let asks = press(&mut a, Act::Desk(Do::Found(true))); let c = calls(&asks).pop().expect("sent"); assert_eq!((c.1.as_str(), c.2.as_str(), c.3), ("PATCH", "/api/me/settings", json!({ "discover": true }))); a.frame(); rest(&mut a); a.frame(); assert!(spot(&a, Act::Desk(Do::Found(false))).is_some());
    // the way out, and the end of it all, can be found
    for (s, d) in [(Set::List, Act::Desk(Do::Open(Desk::Sure(Last::Out)))), (Set::Account, Act::Desk(Do::Open(Desk::Gone)))] { set_at(&mut a, s);
    assert!(spot(&a, d.clone()).is_some_and(|p| p[1] < 849.0), "{d:?} cannot be seen"); }
}
#[test] fn a_thai_name_is_as_long_as_it_looks() {
    let mut a = mac(); open_at(&mut a, Desk::Try); a.texts.insert("a-born", "1/1/2001".into()); let fine = "น้ำผึ้งที่นี่".repeat(3); assert!(fine.chars().count() > 32); a.texts.insert("a-name", fine); a.act(Act::Desk(Do::Send)); assert!(a.asks().contains(&Ask::Human)); a.human("");
    a.texts.insert("a-name", "ก".repeat(33)); a.act(Act::Desk(Do::Send)); assert_eq!(a.wrong_now().0, "a-name"); a.texts.insert("a-name", format!("ก{}", "้".repeat(100))); a.act(Act::Desk(Do::Send)); assert_eq!(a.wrong_now().0, "a-name");
    let mut a = mac(); open_at(&mut a, Desk::Up); for (id, t) in [("a-name", "x"), ("a-born", "1/1/2001"), ("a-mail", "x@example.com"), ("a-pass", "long enough")] { a.texts.insert(id, t.into()); } for no in [".luna", "luna.", "lu..na"] { a.texts.insert("a-user", no.into()); a.act(Act::Desk(Do::Send)); assert_eq!(a.wrong_now().0, "a-user", "{no}"); }
    let mut a = inside(); a.house.rooms[0].handle = "old.".into(); open_at(&mut a, Desk::Me); a.texts.insert("a-name", "New".into()); a.asks(); a.act(Act::Desk(Do::Send)); assert_eq!(last(&mut a).3["displayName"], "New", "a name from before the rule stays");
}
#[test] fn a_link_to_somebody_opens_them_without_an_account() {
    let mut a = mac(); a.asks(); a.go("/@realone"); let c = last(&mut a); assert_eq!(c.2, "/api/profiles/realone"); a.answer(c.0, 200, &json!({ "user": person("01a-real", "Real"), "profile": {} }).to_string()); assert_eq!(a.place, Place::Page(who(&a, "01a-real"))); rest(&mut a); assert!(!a.net.on());
}
#[test] fn whoever_joins_on_somebodys_page_has_a_page_of_their_own_too() {
    let mut a = mac(); a.go("/@realone"); let c = last(&mut a); let them = json!({ "user": person("01a1e6a6-ccbf-7438-a00f-4b600ecee352", "Real"), "profile": {} }).to_string(); a.answer(c.0, 200, &them); rest(&mut a); let i = who(&a, "01a1e6a6-ccbf-7438-a00f-4b600ecee352"); a.act(Act::Add(i)); assert_eq!(at(&a), Some(Desk::Up));
    for (id, t) in [("a-name", "มาจากลิงก์"), ("a-user", "fromlink"), ("a-born", "1/1/2001"), ("a-mail", "x@example.com"), ("a-pass", "long enough")] { a.texts.insert(id, t.into()); } a.act(Act::Desk(Do::Send)); a.human("ok"); let c = last(&mut a); assert_eq!(c.2, "/api/auth/register");
    let me = json!({ "id": "01a29fee-964c-7661-8770-6db571971f58", "username": "fromlink", "displayName": "มาจากลิงก์" }); a.answer(c.0, 200, &json!({ "me": me }).to_string()); assert!(a.worn(0).is_none(), "nobody picks one for them");
    let c = calls(&a.asks()); let back = c.iter().find(|c| c.2.starts_with("/api/profiles/")).expect("back to them").0; a.answer(back, 200, &them); assert!(matches!(a.place, Place::Page(i) if i != 0)); let h = c.iter().find(|c| c.2 == "/api/home").expect("home").0; a.answer(h, 200, &json!({ "me": me, "profiles": [{ "user": me, "profile": {} }] }).to_string());
    assert!(matches!(a.place, Place::Page(i) if i != 0), "still with them"); assert!(!calls(&a.asks()).iter().any(|c| c.2 == "/api/me/page" && c.1 == "PUT"), "nothing was picked, so nothing is told"); assert_eq!(a.house.rooms[0].name, "มาจากลิงก์"); assert!(!a.house.rooms[0].page.things.is_empty(), "and it is there: the one whoever picked nothing has");
}
#[test] fn an_ai_that_dresses_your_page_can_be_seen_and_cut_off() {
    let mut a = inside(); set_at(&mut a, Set::List); a.asks(); let asks = press(&mut a, Act::Set(Set::Ais)); let c = calls(&asks).into_iter().find(|c| c.2 == "/api/me/ais").expect("asked"); a.frame(); assert_eq!(a.place, Place::Settings(Set::Ais));
    a.answer(c.0, 200, &json!({ "address": "https://example.com/mcp", "ais": [{ "id": "one", "name": "Claude", "host": "claude.ai", "since": 1, "lastAt": 5, "did": "change", "didAt": 5 }, { "id": "two", "name": "Other", "host": "x.example", "since": 1, "lastAt": null, "did": null, "didAt": null }] }).to_string()); rest(&mut a);
    let said: Vec<String> = a.spoken().into_iter().map(|s| s.words).collect(); for w in ["Claude", "แต่งห้องให้", "claude.ai", "ยังไม่เคยทำอะไร", "https://example.com/mcp"] { assert!(said.iter().any(|s| s.contains(w)), "{w}: {said:?}"); }
    assert!(press(&mut a, Act::Desk(Do::Address)).contains(&Ask::Copy { text: "https://example.com/mcp".into() })); a.frame(); let asks = press(&mut a, Act::Desk(Do::Cut(1))); let c = calls(&asks).pop().expect("cut"); assert_eq!((c.1.as_str(), c.2.as_str()), ("DELETE", "/api/me/ais/two")); a.frame(); assert!(spot(&a, Act::Desk(Do::Cut(1))).is_none());
    a.answer(c.0, 500, ""); assert_eq!(last(&mut a).2, "/api/me/ais", "the list is asked for again, not guessed");
}
#[test] fn an_account_that_is_held_back_or_closed_is_told_so() {
    let no = |code: &str| json!({ "error": { "code": code, "message": "x" } }).to_string(); let why = Ask::Open { url: "/api/standing".into() };
    let mut a = inside(); set_at(&mut a, Set::Write); assert!(spot(&a, Act::Desk(Do::Friends(true))).is_none(), "what the server has not said yet is not shown as off"); a.settings_are(&json!({ "dmPrivacy": "everyone" })); rest(&mut a); let f = !a.mine_friends(); let asks = press(&mut a, Act::Desk(Do::Friends(f))); let c = calls(&asks).pop().expect("sent"); a.answer(c.0, 403, &no("held")); shell(&mut a); rest(&mut a); assert_eq!(at(&a), Some(Desk::Held)); assert!(press(&mut a, Act::Desk(Do::Send)).contains(&why)); a.act(Act::Shut);
    set_at(&mut a, Set::List); assert!(spot(&a, Act::Desk(Do::Why)).is_some(), "still there to be read");
    // closed: the first screen is refused. It is said once, and the server is not asked every few seconds
    let mut a = inside(); a.go_home_again(); let c = calls(&a.asks()).into_iter().find(|c| c.2 == "/api/home").expect("asked"); a.answer(c.0, 403, &no("closed")); shell(&mut a); rest(&mut a); assert_eq!(at(&a), Some(Desk::Shut)); a.asks(); for _ in 0..120 { a.tick(1.0); } assert!(!calls(&a.asks()).iter().any(|c| c.2 == "/api/home"), "not again and again"); assert!(spot(&a, Act::Desk(Do::Open(Desk::Gone))).is_some(), "it can be deleted");
    // and at the door
    let mut a = mac(); open_at(&mut a, Desk::In); a.texts.insert("login", "x@example.com".into()); a.texts.insert("pass", "made up".into()); a.act(Act::SignIn); let c = last(&mut a); a.answer(c.0, 403, &no("closed")); shell(&mut a); rest(&mut a); assert_eq!(at(&a), Some(Desk::Shut)); assert!(!a.net.on()); assert!(press(&mut a, Act::Desk(Do::Send)).contains(&why)); a.frame();
    press(&mut a, Act::Desk(Do::Open(Desk::Gone))); a.frame(); a.texts.insert("pass", "made up".into()); let asks = press(&mut a, Act::Desk(Do::Send)); let c = calls(&asks).pop().expect("it can be deleted from here"); assert_eq!(c.2, "/api/me/delete"); a.answer(c.0, 200, "{}"); a.frame();
    open_at(&mut a, Desk::In); a.texts.insert("login", "y@example.com".into()); a.texts.insert("pass", "made up".into()); a.act(Act::SignIn); let c = last(&mut a); a.answer(c.0, 200, &json!({ "me": { "id": "01a-other", "username": "other", "displayName": "Other" } }).to_string()); assert!(a.net.on(), "another account gets in");
    // something to read: one line, a dot, a row
    let mut a = inside(); a.notice = None; a.notice(true); assert!(a.notice.is_some()); a.notice = None; a.notice(true); assert!(a.notice.is_none(), "once"); set_at(&mut a, Set::List); assert!(press(&mut a, Act::Desk(Do::Why)).contains(&why)); assert!(!a.mine.notice);
}
#[test] fn tab_goes_to_the_next_field_and_a_mended_mistake_is_not_held_against_you() {
    let mut a = mac(); open_at(&mut a, Desk::In); assert_eq!(a.field().map(|f| f.id), Some("login".into())); a.typed("luna", false); a.key("tab"); shell(&mut a); a.frame(); assert_eq!(a.field().map(|f| (f.id, f.secret)), Some(("pass".into(), true))); a.key("backtab"); shell(&mut a); a.frame(); assert_eq!(a.field().map(|f| f.id), Some("login".into())); assert_eq!(a.text("login"), "luna");
    let mut a = mac(); open_at(&mut a, Desk::Up); a.act(Act::Desk(Do::Send)); assert_eq!(a.wrong_now().0, "a-name"); rest(&mut a); let v = a.spoken(); let y = |w: &str| v.iter().find(|s| s.words.contains(w)).map(|s| s.at[1]).unwrap_or_else(|| panic!("{w}")); assert!(y("ใส่ชื่อก่อน") < y("ชื่อผู้ใช้ เช่น"), "it stands under the field it is about"); write(&mut a, "a-name", "Mina"); assert_eq!(a.wrong_now().1, None);
}
#[test] fn a_mail_that_never_came_can_be_sent_again() {
    let mut a = inside(); a.mine_is(&json!({ "id": "me", "email": "x@example.com", "emailVerified": false })); a.settings_are(&json!({ "dmPrivacy": "friends" })); open_at(&mut a, Desk::Mail); let asks = press(&mut a, Act::Desk(Do::Prove)); let c = calls(&asks).pop().expect("sent"); assert_eq!((c.1.as_str(), c.2.as_str()), ("POST", "/api/auth/verify/resend")); a.answer(c.0, 200, "{}"); a.frame(); assert!(a.spoken().iter().any(|s| s.words.contains("ส่งลิงก์ไปที่อีเมลแล้ว")));
    set_at(&mut a, Set::Write); let v = a.spoken(); assert!(v.iter().any(|s| s.on && s.words.contains("ให้เฉพาะเพื่อนทักได้")), "a switch says that it is on");
}
#[test] fn who_may_write_to_you_is_yours_to_say() {
    let mut a = inside(); a.settings_are(&json!({ "dmPrivacy": "everyone" })); set_at(&mut a, Set::Write); assert!(spot(&a, Act::Desk(Do::Under(true))).is_none(), "not where the server has no such thing");
    a.settings_are(&json!({ "dmPrivacy": "everyone", "commentsFrom": "everyone", "wallFrom": "friends" })); rest(&mut a); for (act, b) in [(Do::Under(true), json!({ "commentsFrom": "friends" })), (Do::Wall(false), json!({ "wallFrom": "everyone" }))] { let asks = press(&mut a, Act::Desk(act)); let c = calls(&asks).pop().expect("saved"); assert_eq!((c.1.as_str(), c.2.as_str(), c.3), ("PATCH", "/api/me/settings", b)); }
    let v = a.spoken(); let on = |w: &str| v.iter().find(|s| s.words.contains(w)).map(|s| s.on); assert_eq!((on("ใต้โพสต์"), on("สมุดเยี่ยม")), (Some(true), Some(false)), "{v:#?}");
}
#[test] fn a_group_can_be_left_and_told_about() {
    let mut a = inside(); say(&mut a, "CHANNEL_CREATE", json!({ "id": "0190aaaa-0000-7000-8000-0000000000aa", "type": "group", "name": "us", "members": [person("01a-vex", "Vex"), person("01a-me", "Me")], "lastMessageId": "" })); let g = a.house.groups.iter().position(|g| g.name == "us").expect("a group"); open_at(&mut a, Desk::More(About::Crowd(g))); assert!(a.spoken().iter().any(|s| s.words.ends_with("us")), "it says which");
    press(&mut a, Act::Desk(Do::Open(Desk::Tell(About::Crowd(g))))); assert!(spot(&a, Act::Desk(Do::Also)).is_none(), "nobody is blocked with a group"); press(&mut a, Act::Desk(Do::Reason(0))); let asks = press(&mut a, Act::Desk(Do::Send)); let c = calls(&asks).pop().expect("sent"); assert_eq!(c.3["target"], json!({ "kind": "group", "channelId": "0190aaaa-0000-7000-8000-0000000000aa", "userId": "01a-vex" })); a.answer(c.0, 200, r#"{"ok":true}"#);
    open_at(&mut a, Desk::More(About::Crowd(g))); let sure = Desk::Sure(Last::Quit(g)); press(&mut a, Act::Desk(Do::Open(sure))); assert!(a.talks().contains(&To::Many(g)), "it is asked first"); let asks = press(&mut a, Act::Desk(Do::Send)); let c = calls(&asks).into_iter().find(|c| c.1 == "DELETE" && c.2 == "/api/channels/0190aaaa-0000-7000-8000-0000000000aa/members/01a-me").expect("asked");
    // nobody is out before the server says so
    a.answer(c.0, 0, ""); assert!(a.talks().contains(&To::Many(g)) && a.notice.as_ref().is_some_and(|t| t.0.contains("ออกไม่ได้ตอนนี้"))); a.act(Act::Desk(Do::Quit(g))); let c = last(&mut a); a.answer(c.0, 200, r#"{"ok":true}"#); assert!(!a.talks().contains(&To::Many(g)));
}
#[test] fn signing_in_may_ask_whether_you_are_a_person() {
    let mut a = mac(); open_at(&mut a, Desk::In); write(&mut a, "login", "me"); write(&mut a, "pass", "not a real one"); a.asks(); a.act(Act::SignIn); let c = last(&mut a); a.answer(c.0, 400, r#"{"error":{"code":"human_check"}}"#); assert!(a.asks().contains(&Ask::Human)); assert!(a.net.wrong().is_none()); a.human("yes"); let c = last(&mut a); assert_eq!((c.2.as_str(), c.3["human"].as_str(), c.3["login"].as_str()), ("/api/auth/login", Some("yes"), Some("me"))); a.answer(c.0, 200, &json!({ "me": person("01a-me", "Me") }).to_string()); assert!(a.net.on());
    let mut a = mac(); open_at(&mut a, Desk::In); write(&mut a, "login", "me"); write(&mut a, "pass", "not a real one"); a.act(Act::SignIn); let c = last(&mut a); a.answer(c.0, 400, r#"{"error":{"code":"human_check"}}"#); a.human(""); assert_eq!(a.net.wrong(), Some("ตรวจไม่ผ่าน ลองอีกครั้ง"));
}
#[test] fn those_nobody_knows_wait_in_a_place_of_their_own() {
    let mut a = inside(); let far = |k: &str, n: &str, via: &str| json!({ "type": "pending_in", "tie": false, "via": via, "user": person(k, n) }); say(&mut a, "RELATIONSHIP_ADD", far("01a-one", "One", "")); say(&mut a, "RELATIONSHIP_ADD", far("01a-two", "Two", "mine")); let (one, two) = (who(&a, "01a-one"), who(&a, "01a-two")); assert_eq!(a.far_ones(), [two, one], "whoever came from your page stands first");
    open_at(&mut a, Desk::Far); let v = a.spoken(); assert!(v.iter().any(|s| s.words.contains("Two") && s.words.contains("มาจากห้องของคุณ")), "{v:#?}"); press(&mut a, Act::Desk(Do::Open(Desk::Let(two)))); assert!(a.spoken().iter().any(|s| s.words.contains("เขาจะเห็นโพสต์กับสตอรี่ของคุณ")), "what a friend can do is said first"); assert_eq!(a.house.rooms[two].bond, Bond::Asks);
    let asks = press(&mut a, Act::Desk(Do::Let(two, true))); assert_eq!(a.house.rooms[two].bond, Bond::Friend); assert!(calls(&asks).iter().any(|c| c.1 == "PUT" && c.2 == "/api/relationships/01a-two")); assert_eq!(at(&a), Some(Desk::Far), "the others are still there"); press(&mut a, Act::Desk(Do::Open(Desk::Let(one)))); let asks = press(&mut a, Act::Desk(Do::Shun(one))); assert_eq!(a.house.rooms[one].bond, Bond::Blocked); assert!(calls(&asks).iter().any(|c| c.2.ends_with("/block"))); assert!(a.over.is_none() && a.far_ones().is_empty());
}
#[test] fn those_nobody_knows_are_one_quiet_row_and_never_a_number() {
    let mut a = inside(); say(&mut a, "RELATIONSHIP_ADD", json!({ "type": "pending_in", "tie": false, "user": person("01a-one", "One") })); let one = who(&a, "01a-one"); let to = Act::Desk(Do::Open(Desk::Far));
    a.act(Act::Tab(Place::People)); rest(&mut a); a.frame(); assert!(spot(&a, to.clone()).is_some(), "a way to them in friends"); assert!(spot(&a, Act::Accept(one)).is_none(), "not among those who ask"); a.act(Act::Tab(Place::Chats)); rest(&mut a); a.frame(); assert!(spot(&a, to).is_some(), "and in the chats"); assert_eq!(a.net.badge, Some(0));
    // whoever wrote says so above the conversation, until they are answered
    a.house.rooms[one].talks_far = true; a.house.rooms[one].bond = Bond::None; a.act(Act::Open(To::One(one))); rest(&mut a); a.frame(); assert!(spot(&a, Act::Desk(Do::Shun(one))).is_some()); assert!(a.spoken().iter().any(|s| s.words.contains("ยังไม่รู้จักกัน"))); a.house.rooms[one].talks_far = false; rest(&mut a); a.frame(); assert!(spot(&a, Act::Desk(Do::Shun(one))).is_none());
}
/// Whoever opens a link to you sees your page and nothing else: the picture is the same whether you have friends, letters, requests, guests and people on the line, or nobody at all.
#[test] fn nothing_only_you_see_is_on_the_picture_for_links() {
    let id = |n: u32| format!("0190aaaa-0000-7000-8000-{n:012}");
    for (year, _) in eras() {
        let mut a = inside(); a.clock(MS + 5000, 420); a.house.rooms[0].id = id(1); a.house.rooms[0].era = Some(warren_page::Page { id: year.into(), ..Default::default() }); let _ = (a.my_card(), a.shot(1)); let alone = a.my_card(); let page = a.shot(1).expect("a page").scene; let many = a.house.rooms.len();
        for n in 2..9 { let i = a.meet(&json!({ "id": id(n), "username": format!("p{n}"), "displayName": format!("Person {n}") })); let r = &mut a.house.rooms[i]; (r.bond, r.here, r.unread) = (if n < 7 { Bond::Friend } else { Bond::Asks }, true, 3); r.talk = vec![Msg { id: id(100 + n), text: "read me".into(), when: MS, ..Msg::default() }]; r.chat = Some(id(200 + n)); }
        let r = &mut a.house.rooms[0]; r.top = (2..6).map(id).collect(); r.book = vec![Note { id: id(300), by: id(3), text: "love ur page".into(), when: MS, ..Note::default() }]; r.many = 40; let full = a.my_card();
        assert_eq!(a.house.rooms.len(), many + 7, "nobody is left behind"); assert!(a.net.on(), "still signed in"); assert_eq!(alone.items.len(), full.items.len(), "{year}: something of others, or only yours, is on it"); assert!(alone == full, "{year}: the same picture"); assert!(page == a.shot(1).expect("a page").scene, "{year}: the same page");
    }
}
/// The picture is seen as small as a hand: it is as close as it can be with their name and their own photo on it, however wide the window is that they dressed their page in.
#[test] fn the_picture_for_links_has_the_name_and_the_face_on_it() {
    for (year, w) in eras().into_iter().flat_map(|(y, _)| [402.0, 1000.0, 1440.0, 2200.0].map(|w| (y, w))) {
        let mut a = inside(); a.clock(MS + 5000, 420); a.resize(w, 860.0, 1.0, [0.0; 2]); a.house.rooms[0].era = Some(warren_page::Page { id: year.into(), ..Default::default() }); rest(&mut a); a.frame(); let k = a.shot(0).expect("a card"); let (s, [cw, ch]) = (k.scene, k.win); let b = crate::board::of(year).expect("a year");
        assert!(cw <= s.size[0] && (cw / ch - CARD[0] as f32 / CARD[1] as f32).abs() < 0.01, "{year}: {:?} {cw}x{ch}", s.size); let on = |g: usize, r: [f32; 4]| { let o = b.off(g, s.size, 0.0, &[]); [r[0] + o[0] + s.at[0], r[1] + o[1] + s.at[1], r[2], r[3]] };
        let t = b.words.iter().find(|t| t.id == "title").map(|t| on(t.g, t.at)).expect("a name"); let f = b.draw.iter().find_map(|d| if let crate::board::What::Art { id: Some(k), .. } = &d.what && k == "me" { d.at.map(|r| on(d.g, r)) } else { None }).expect("a face");
        let runs = b.words.iter().any(|t| t.id == "title" && t.pan.is_some()); // (one that goes off the edge does so here too)
        for (r, off) in [(t, runs), (f, false)] { assert!(r[0] >= 0.0 && (off || r[0] + r[2] <= cw) && r[1] >= 0.0 && r[1] + r[3].min(ch * 0.6) <= ch, "{year} at {w}: {r:?} on {cw}x{ch}"); }
        assert!(s.at[0] <= 0.0 && cw - s.at[0] <= s.size[0] + 0.5, "{year}: nothing beside the page is on it");
    }
}
/// That picture stays until the page itself is changed, so a post that was taken down since, or is for friends, would still be read there.
#[test] fn no_post_is_on_the_picture_for_links() {
    for (year, _) in eras() {
        let mut a = inside(); a.house.rooms[0].era = Some(warren_page::Page { id: year.into(), ..Default::default() }); let me = a.house.rooms[0].id.clone(); a.house.posts.retain(|p| p.by != me); let _ = (a.my_card(), a.shot(1)); let (card, page) = (a.my_card(), a.shot(1).expect("a page").scene);
        a.house.posts.push(Post { id: "0190cccc-0000-7000-8000-000000000001".into(), by: me, text: "only today".into(), photos: vec!["era/t_boots.jpg".into()], when: MS, ..Post::default() });
        assert!(card == a.my_card(), "{year}: the top of it"); assert!(page == a.shot(1).expect("a page").scene, "{year}: the page");
    }
}
/// The shell has loaded every picture the page behind the link needs.
fn loaded(a: &mut App) { for p in a.link.needs.clone() { a.got(p, 10.0, 10.0); } }
#[test] fn the_picture_for_links_is_painted_when_one_is_wanted_and_only_then() {
    let mut a = inside(); let mut ms = MS + 1000; let mut pass = |a: &mut App, s: i64| for _ in 0..s { ms += 1000; a.clock(ms, 420); a.tick(0.05); }; pass(&mut a, 1); a.house.rooms[0].era = Some(warren_page::Page { starter: true, ..Default::default() }); a.asks(); a.card_later(); pass(&mut a, 12); assert!(a.asks().iter().all(|x| !matches!(x, Ask::Call { path, .. } if path.ends_with("/card"))), "a page without a year would come out black: the server makes that one"); a.house.rooms[0].era = Some(warren_page::Page { id: "2007".into(), ..Default::default() }); a.house.rooms[0].top = vec!["01a-vex".into()]; a.asks(); a.card_later(); pass(&mut a, 2); assert!(a.asks().iter().all(|x| !matches!(x, Ask::Call { path, .. } if path.ends_with("/card"))), "not at once"); pass(&mut a, 8);
    let find = |v: &[Ask]| v.iter().find_map(|x| if let Ask::Call { id, path, .. } = x && path == "/api/me/page/card" { Some(*id) } else { None }); let id = find(&a.asks()).expect("asked after a while of calm"); a.answer(id, 200, r#"{"rev":7,"card":{"rev":7,"at":1}}"#); pass(&mut a, 8); assert!(!a.asks().iter().any(|x| matches!(x, Ask::Card { .. })), "there is one already");
    a.card_later(); pass(&mut a, 8); let id = find(&a.asks()).expect("asked again"); a.answer(id, 200, r#"{"rev":8,"card":null}"#); let mut got = None; for _ in 0..26 { pass(&mut a, 1); loaded(&mut a); if let Some(Ask::Card { id, rev, good, .. }) = a.asks().into_iter().find(|x| matches!(x, Ask::Card { .. })) { got = Some((id, rev, good)); break; } } let (id, rev, good) = got.expect("painted"); assert_eq!((rev, good), (8, 85));
    // another page by now: calm first, then the same way again
    a.answer(id, 409, r#"{"error":{"code":"page_moved"},"rev":9}"#); pass(&mut a, 8); assert!(find(&a.asks()).is_some());
    let s = a.my_card(); assert!((s.size[0] / s.size[1] - CARD[0] as f32 / CARD[1] as f32).abs() < 0.01);
}
#[test] fn a_call_in_a_group_is_said_where_they_talk_and_nobody_is_rung() {
    let mut a = inside(); let g = "0190aaaa-0000-7000-8000-0000000000aa"; say(&mut a, "CHANNEL_CREATE", json!({ "id": g, "type": "group", "name": "us", "members": [person("01a-vex", "Vex"), person("01a-me", "Me")], "lastMessageId": "" })); let to = To::Many(a.house.groups.iter().position(|g| g.name == "us").expect("a group")); a.asks();
    say(&mut a, "CALL_UPDATE", json!({ "channelId": g, "participants": ["01a-vex", "01a-mai"], "ringing": [], "startedAt": 1 })); assert!(!a.asks().iter().any(|x| matches!(x, Ask::Ring { .. }))); assert!(a.whereabouts(to).starts_with("กำลังโทรกันอยู่ 2")); say(&mut a, "CALL_END", json!({ "channelId": g })); assert!(!a.whereabouts(to).contains("โทร"));
}
#[test] fn a_group_stays_a_group_whoever_leaves() {
    let mut a = inside(); let g = "0190aaaa-0000-7000-8000-0000000000aa"; let vex = who(&a, "01a-vex"); let dm = a.house.rooms[vex].chat.clone(); let three = json!({ "id": g, "type": "group_dm", "name": null, "members": [person("01a-me", "Me"), person("01a-vex", "Vex"), person("01a-mai", "Mai")], "lastMessageId": null }); say(&mut a, "CHANNEL_CREATE", three.clone());
    let to = a.where_is(g).expect("a group"); assert!(matches!(to, To::Many(_))); say(&mut a, "CHANNEL_UPDATE", json!({ "id": g, "type": "group_dm", "name": null, "members": [person("01a-me", "Me"), person("01a-vex", "Vex")], "lastMessageId": null }));
    assert_eq!(a.where_is(g), Some(to), "two are left in it, and it is still the group"); assert_eq!(a.house.rooms[vex].chat, dm, "and what you two say to each other goes where it went"); assert!(a.talks().contains(&to)); say(&mut a, "CHANNEL_UPDATE", json!({ "id": g, "type": "group_dm", "name": null, "members": [person("01a-me", "Me")], "lastMessageId": null })); assert!(a.talks().contains(&to), "the last one keeps what was said"); say(&mut a, "CHANNEL_DELETE", json!({ "id": g })); assert!(!a.talks().contains(&to));
}
#[test] fn how_many_are_unread_is_counted_when_they_have_come() {
    let mut a = inside(); let g = "0190aaaa-0000-7000-8000-0000000000aa"; let m = |n: u32| format!("0190bbbb-0000-7000-8000-{n:012}"); a.act(Act::Tab(Place::Feed)); a.asks();
    say(&mut a, "CHANNEL_UPDATE", json!({ "id": g, "type": "group_dm", "name": "us", "members": [person("01a-me", "Me"), person("01a-vex", "Vex"), person("01a-mai", "Mai")], "lastMessageId": m(6), "lastReadMessageId": m(2) })); let to = a.where_is(g).expect("a group"); a.tick(0.05);
    let c = calls(&a.asks()).into_iter().find(|c| c.2.contains(g) && c.1 == "GET").expect("they are asked for"); let list: Vec<Value> = (1..7).map(|n| json!({ "id": m(n), "channelId": g, "authorId": "01a-vex", "content": format!("line {n}"), "createdAt": MS + n as i64 })).collect(); a.answer(c.0, 200, &json!({ "messages": list }).to_string());
    assert_eq!(a.house.unread(to), 4, "all that came after the one read last, not one"); say(&mut a, "CHANNEL_ACK", json!({ "channelId": g, "messageId": m(5) })); assert_eq!(a.house.unread(to), 1);
}
#[test] fn a_word_that_hurts_is_asked_about_once_and_nothing_is_lost() {
    let mut a = inside(); let refused = r#"{"error":{"code":"cannot_post","about":"slur","anyway":true,"message":"x"}}"#; let vex = who(&a, "01a-vex"); a.house.rooms[vex].era = Some(warren_page::Page { id: "2007".into(), ..Default::default() }); let post = |a: &mut App| { a.asks(); a.call(super::super::net::Want::Quiet, "POST", "/api/posts/p1/comments", Some(json!({ "content": "they called me that" }))); last(a) };
    let c = post(&mut a); a.answer(c.0, 400, refused); assert_eq!(at(&a), Some(Desk::Sure(Last::Anyway))); rest(&mut a); let asks = press(&mut a, Act::Desk(Do::Send)); let c = calls(&asks).pop().expect("it goes once more"); assert_eq!((c.2.as_str(), c.3), ("/api/posts/p1/comments", json!({ "content": "they called me that", "anyway": true }))); assert!(a.over.is_none());
    let c = post(&mut a); a.answer(c.0, 400, refused); a.act(Act::Shut); a.tick(0.05); assert!(a.net.again.is_none() && calls(&a.asks()).is_empty(), "no is no");
}
#[test] fn whoever_left_a_group_is_asked_back_and_says_so_themselves() {
    let mut a = inside(); let g = "0190aaaa-0000-7000-8000-0000000000aa"; say(&mut a, "GROUP_ASK", json!({ "channelId": g, "name": "night owls", "members": 5, "by": person("01a-vex", "Vex"), "at": 1 })); assert!(!a.asks().iter().any(|x| matches!(x, Ask::Ring { .. }))); a.act(Act::Tab(Place::People)); rest(&mut a);
    a.frame(); let v = a.spoken(); assert!(v.iter().any(|s| s.words.contains("night owls")), "{v:#?}"); let c = calls(&press(&mut a, Act::Desk(Do::Join(0, true)))).pop().expect("said yes"); assert_eq!((c.1.as_str(), c.2.clone()), ("PUT", format!("/api/me/group-asks/{g}"))); a.answer(c.0, 200, &json!({ "channel": { "id": g, "type": "group_dm", "name": "night owls", "members": [person("01a-me", "Me"), person("01a-vex", "Vex"), person("01a-mai", "Mai")] } }).to_string()); assert!(a.where_is(g).is_some_and(|t| a.talks().contains(&t)));
    say(&mut a, "GROUP_ASK", json!({ "channelId": "x", "name": null, "members": 2, "by": person("01a-vex", "Vex"), "at": 1 })); say(&mut a, "GROUP_ASK_END", json!({ "channelId": "x" })); assert!(a.net.back.is_empty());
}
#[test] fn what_somebody_wrote_can_be_told_about_also_when_they_took_it_back() {
    let mut a = inside(); let g = "0190aaaa-0000-7000-8000-0000000000aa"; let m = |n: u32| format!("0190bbbb-0000-7000-8000-{n:012}"); say(&mut a, "CHANNEL_CREATE", json!({ "id": g, "type": "group_dm", "name": "us", "members": [person("01a-me", "Me"), person("01a-vex", "Vex"), person("01a-mai", "Mai")], "lastMessageId": null })); let to = a.where_is(g).expect("a group");
    for n in 1..4 { say(&mut a, "MESSAGE_CREATE", json!({ "id": m(n), "channelId": g, "authorId": if n == 3 { "01a-mai" } else { "01a-vex" }, "content": format!("line {n}"), "createdAt": MS + n as i64 })); } a.act(Act::Open(to)); rest(&mut a);
    // from the three dots of the conversation: choose it where it stands
    let To::Many(k) = to else { panic!() }; open_at(&mut a, Desk::More(About::Crowd(k))); rest(&mut a); press(&mut a, Act::Desk(Do::Point(to))); rest(&mut a); a.frame(); let tell = |k| Act::Desk(Do::Open(Desk::Tell(About::Said(to, k)))); assert!(spot(&a, tell(1)).is_some(), "it can be chosen"); press(&mut a, tell(1)); rest(&mut a); press(&mut a, Act::Desk(Do::Reason(1))); let asks = press(&mut a, Act::Desk(Do::Send)); let c = calls(&asks).pop().expect("sent"); assert_eq!((c.3["target"]["messageId"].clone(), c.3["reason"].clone()), (json!(m(2)), json!("private"))); a.answer(c.0, 200, r#"{"ok":true}"#); a.act(Act::Shut); assert!(a.mine.telling.is_none());
    // taken back: what it said is gone, that it was there is not
    say(&mut a, "MESSAGE_DELETE", json!({ "channelId": g, "id": m(1) })); a.frame(); assert!(!a.house.talk(to).iter().any(|m| m.text == "line 1")); assert!(!a.saved().contains(&m(1)), "and it is not kept on the disk"); press(&mut a, tell(0)); rest(&mut a); press(&mut a, Act::Desk(Do::Reason(0))); let c = calls(&press(&mut a, Act::Desk(Do::Send))).pop().expect("sent"); assert_eq!(c.3["target"]["messageId"], json!(m(1)));
}
#[test] fn who_sees_what_is_yours_to_say_and_blocking_says_what_it_does_not_do() {
    let mut a = inside(); a.settings_are(&json!({ "dmPrivacy": "friends", "postsFor": "friends", "wallFor": "everyone" })); set_at(&mut a, Set::Seen); let c = calls(&press(&mut a, Act::Desk(Do::Posts(false)))).pop().expect("saved"); assert_eq!(c.3, json!({ "postsFor": "everyone" })); let c = calls(&press(&mut a, Act::Desk(Do::Book(true)))).pop().expect("saved"); assert_eq!(c.3, json!({ "wallFor": "friends" }));
    let vex = who(&a, "01a-vex"); a.act(Act::Shut); open_at(&mut a, Desk::Block(vex)); assert!(!a.spoken().iter().any(|s| s.words.contains("ในกลุ่มที่อยู่ด้วยกัน"))); a.act(Act::Shut); say(&mut a, "CHANNEL_CREATE", json!({ "id": "0190aaaa-0000-7000-8000-0000000000aa", "type": "group_dm", "name": "us", "members": [person("01a-me", "Me"), person("01a-vex", "Vex"), person("01a-mai", "Mai")], "lastMessageId": null })); open_at(&mut a, Desk::Block(vex)); assert!(a.spoken().iter().any(|s| s.words.contains("ในกลุ่มที่อยู่ด้วยกัน")), "{:#?}", a.spoken());
}
#[test] fn whoever_came_for_their_friends_is_asked_who_they_are_and_then_gets_there() {
    let mut a = mac(); a.clock(MS, 420); a.go("/app/friends"); assert_eq!((a.place, at(&a)), (Place::Feed, Some(Desk::In))); assert_eq!(a.mine.came.as_deref(), Some("/app/friends")); shell(&mut a); rest(&mut a); a.typed("me", true); shell(&mut a); rest(&mut a); a.asks(); a.typed("not a real one", true); let c = calls(&a.asks()).pop().expect("asked"); a.answer(c.0, 200, &json!({ "me": person("01a-me", "Me") }).to_string()); assert!(a.net.on()); assert_eq!(a.place, Place::People); assert!(a.mine.came.is_none());
}
#[test] fn a_wall_and_a_post_only_friends_see_say_so() {
    let mut a = inside(); let vex = who(&a, "01a-vex"); a.dress_up(&json!({ "user": person("01a-vex", "Vex"), "profile": { "wallPolicy": "friends" } })); assert!(a.house.rooms[vex].book_shut); a.house.rooms[vex].bond = Bond::None; a.show(Place::Page(vex)); rest(&mut a); a.lift_up(over::Over::Shelf(vex, shelf::Shelf::Book)); rest(&mut a); a.frame(); assert!(a.spoken().iter().any(|s| s.words.contains("มีแต่เพื่อนที่อ่าน")), "{:#?}", a.spoken());
    a.act(Act::Shut); say(&mut a, "MESSAGE_CREATE", json!({ "id": "0190bbbb-0000-7000-8000-000000000009", "channelId": "c-vex", "authorId": "01a-vex", "content": "", "embed": { "type": "post_share", "postId": "0190cccc-0000-7000-8000-000000000001", "thumbUrl": null }, "createdAt": MS })); let to = To::One(vex); let m = a.house.talk(to).last().expect("there"); assert!(m.card.as_ref().is_some_and(|c| c.photo.is_none() && c.text.is_empty())); a.act(Act::Open(to)); rest(&mut a); a.frame();
}
#[test] fn a_photo_that_did_not_come_is_asked_for_again_and_at_once_when_the_line_is_back() {
    let mut a = inside(); let mut ms = MS + 1000; a.clock(ms, 420); a.wants(); let key = "/media/one.jpg"; let Pic::Photo(n) = a.pic(key) else { panic!() }; a.asked.insert(n); let asked = |a: &mut App| a.wants().iter().filter(|w| w.0 == n && w.1 == key).count();
    a.missed(n); a.tick(0.05); assert_eq!(asked(&mut a), 0, "not in the same breath"); ms += 2_100; a.clock(ms, 420); a.tick(0.05); a.tick(0.05); assert_eq!(asked(&mut a), 1, "once"); a.missed(n); ms += 3_000; a.clock(ms, 420); a.tick(0.05); assert_eq!(asked(&mut a), 0, "it waits longer each time");
    a.socket(false); a.socket(true); a.tick(0.05); assert_eq!(asked(&mut a), 1, "the net is back"); a.got(Pic::Photo(n), 10.0, 10.0); ms += 3_600_000; a.clock(ms, 420); a.tick(0.05); assert_eq!(asked(&mut a), 0, "it is here");
}
#[test] fn a_chat_somebody_else_ended_can_still_be_reported_until_it_is_put_away() {
    let mut a = inside(); let g = "0190aaaa-0000-7000-8000-0000000000aa"; let m = "0190bbbb-0000-7000-8000-000000000001"; let group = |a: &mut App| { say(a, "CHANNEL_CREATE", json!({ "id": g, "type": "group_dm", "name": "us", "members": [person("01a-me", "Me"), person("01a-vex", "Vex"), person("01a-mai", "Mai")], "lastMessageId": null })); a.where_is(g).expect("a group") };
    let to = group(&mut a); say(&mut a, "MESSAGE_CREATE", json!({ "id": m, "channelId": g, "authorId": "01a-vex", "content": "i know where you live", "createdAt": MS })); a.act(Act::Open(to)); rest(&mut a); a.asks();
    say(&mut a, "CHANNEL_DELETE", json!({ "id": g })); rest(&mut a); assert!(a.house.talk(to).iter().any(|k| k.text.contains("where you live")), "it is still there"); assert!(!a.saved().contains("where you live"), "but not kept"); a.frame(); assert!(a.field().is_none_or(|f| f.id != "talk"), "nobody to write to"); press(&mut a, Act::Desk(Do::Point(to))); rest(&mut a); press(&mut a, Act::Desk(Do::Open(Desk::Tell(About::Said(to, 0))))); rest(&mut a); press(&mut a, Act::Desk(Do::Reason(0))); let c = calls(&press(&mut a, Act::Desk(Do::Send))).pop().expect("sent"); assert_eq!((c.3["target"]["messageId"].clone(), c.3["target"]["channelId"].clone()), (json!(m), json!(g))); a.answer(c.0, 200, r#"{"ok":true}"#); a.act(Act::Shut); rest(&mut a);
    if a.has_ended(to) { press(&mut a, Act::Desk(Do::Away(to))); } assert!(!a.talks().contains(&to)); let to = group(&mut a); assert!(!a.has_ended(to), "and back in it, it is a chat like any other");
}
/// The server shows no print that lacks one of the page's links: whatever is put away, each of them is on it.
#[test] fn every_link_is_on_the_picture_of_the_page() {
    for y in warren_page::years() {
        let mut parts: Vec<Vec<&str>> = vec![vec![]]; parts.extend(y.parts.iter().map(|q| vec![q.id])); parts.push(y.parts.iter().step_by(2).map(|q| q.id).collect()); // (with nothing left on a page there is nowhere for a link to be, and the server shows its own list of them)
        for away in parts {
            let mut ops: Vec<Value> = (0..4).map(|n| json!({ "do": "add", "thing": { "kind": "link", "title": format!("link {n}"), "url": format!("https://example.com/{n}") } })).collect(); ops.extend(away.iter().map(|q| json!({ "do": "hide", "part": q })));
            let mut a = inside(); a.house.rooms[0].era = Some(warren_page::edit_json(&warren_page::Page { id: y.id.into(), ..Default::default() }.json(), &Value::Array(ops).to_string()).doc); let (_, _, hits) = a.from_outside(|a, i| a.page_on_a_phone(i, [390.0, 6400.0])).expect("a page");
            for n in 0..4 { let h = hits.iter().find(|h| h.1.ends_with(&format!("/{n}"))).unwrap_or_else(|| panic!("{} without {away:?}: link {n} is not on it", y.id)); assert!(h.0[2] >= 24.0 && h.0[3] >= 16.0, "{} without {away:?}: hardly anything of link {n} is left, {:?}", y.id, h.0); }
        }
    }
}
/// Whoever opens the link sees the page as it is on a phone, whole, and can press what was put there to be pressed.
#[test] fn the_page_behind_the_link_goes_up_in_pieces_and_then_as_one() {
    for (year, _) in eras() {
        let mut a = inside(); let mut ms = MS + 1000; a.clock(ms, 420); let mut e = warren_page::Page { id: year.into(), ..Default::default() }; let done = warren_page::edit_at_home(&e, &[warren_page::Op::Add { thing: json!({ "kind": "link", "title": "my shop", "url": "https://example.com/shop" }).as_object().unwrap().clone() }]); assert!(!done.done.is_empty()); e = done.doc; a.house.rooms[0].era = Some(e); let (w, h) = (a.w, a.h);
        a.asks(); a.card_later(); for _ in 0..9 { ms += 1000; a.clock(ms, 420); a.tick(0.05); } let c = calls(&a.asks()).into_iter().find(|c| c.2 == "/api/me/page/card").expect("asked"); a.answer(c.0, 200, r#"{"rev":7,"card":{"rev":7,"at":1},"print":null}"#);
        let (mut n, mut high, mut last) = (0, 0, None); for _ in 0..200 { ms += 1000; a.clock(ms, 420); a.tick(0.05); loaded(&mut a); let asks = a.asks(); if let Some(Ask::Card { id, n: k, path, w, h, rev, .. }) = asks.iter().find(|x| matches!(x, Ask::Card { .. })) { n += 1; assert_eq!((*k, path.as_str(), *w, *rev), (n, format!("/api/me/page/print/{n}").as_str(), 780, 7)); assert!(*h <= 1600); high += h; let s = a.shot(*k).expect("it can be painted"); let k = if s.twice { 2 } else { 1 }; assert_eq!([s.size[0] * k, s.size[1] * k], [780, *h], "{year}"); a.answer(*id, 200, "{}"); } if let Some(c) = calls(&asks).into_iter().find(|c| c.2 == "/api/me/page/print") { last = Some(c); break; } }
        let c = last.expect("and then all of it"); assert_eq!((c.1.as_str(), c.3["rev"].clone(), c.3["of"].clone(), c.3["w"].clone()), ("PUT", json!(7), json!(n), json!(390))); assert!(n > 1 && n <= 8, "{year}: {n}"); assert!((c.3["h"].as_f64().unwrap() * 2.0 - high as f64).abs() < 3.0, "{year}: {} {high}", c.3["h"]);
        println!("{year} {n} pieces, {high} high, {}", c.3["hits"]); assert_eq!([a.w, a.h], [w, h], "the window is as it was"); a.answer(c.0, 200, "{}"); for _ in 0..30 { ms += 1000; a.clock(ms, 420); a.tick(0.05); } assert!(!a.asks().iter().any(|x| matches!(x, Ask::Card { .. })));
    }
}
#[test] fn leaving_a_group_can_take_along_what_you_said_there() {
    let mut a = inside(); let g = "0190aaaa-0000-7000-8000-0000000000aa"; let join = |a: &mut App| { say(a, "CHANNEL_CREATE", json!({ "id": g, "type": "group_dm", "name": "us", "members": [person("01a-me", "Me"), person("01a-vex", "Vex"), person("01a-mai", "Mai")], "lastMessageId": null })); for (n, by) in [(1, "01a-me"), (2, "01a-vex")] { say(a, "MESSAGE_CREATE", json!({ "id": format!("0190bbbb-0000-7000-8000-{n:012}"), "channelId": g, "authorId": by, "content": "words", "createdAt": MS + n })); } a.where_is(g).expect("a group") };
    let to = join(&mut a); let To::Many(k) = to else { panic!() }; let gone = |v: &[Ask]| calls(v).iter().filter(|c| c.1 == "DELETE" && c.2 == format!("/api/channels/{g}/messages?by=me")).count();
    open_at(&mut a, Desk::Sure(Last::Quit(k))); rest(&mut a); assert_eq!(gone(&press(&mut a, Act::Desk(Do::Send))), 0, "not unless they say so"); a.gone(k); let to = join(&mut a); let To::Many(k) = to else { panic!() }; a.asks(); open_at(&mut a, Desk::Sure(Last::Quit(k))); rest(&mut a); press(&mut a, Act::Desk(Do::Also)); rest(&mut a); let v = press(&mut a, Act::Desk(Do::Send)); assert_eq!(gone(&v), 1);
    // first the words, and only when they are gone the group: a line that breaks in between leaves you in it
    assert!(!calls(&v).iter().any(|c| c.2.contains("/members/"))); let c = calls(&v).into_iter().find(|c| c.2.ends_with("by=me")).unwrap(); a.answer(c.0, 0, ""); assert!(a.talks().contains(&to) && !calls(&a.asks()).iter().any(|c| c.2.contains("/members/"))); a.act(Act::Desk(Do::Quit(k))); let c = last(&mut a); assert!(c.2.ends_with("by=me")); a.answer(c.0, 200, "{}"); let c = last(&mut a); assert!(c.2.ends_with("/members/01a-me")); a.answer(c.0, 200, "{}"); assert!(!a.talks().contains(&to));
    // put out of it by somebody else: the same, from what is left on the screen
    let to = join(&mut a); a.act(Act::Open(to)); say(&mut a, "CHANNEL_DELETE", json!({ "id": g })); rest(&mut a); let v = press(&mut a, Act::Desk(Do::Unsay(to))); assert_eq!(gone(&v), 1); a.answer(calls(&v).pop().unwrap().0, 200, "{}"); assert!(a.house.talk(to).iter().all(|m| !m.me)); assert!(a.house.talk(to).iter().any(|m| m.text == "words"), "what the others wrote can still be reported");
}
/// Taken back is gone here at once, stays gone when the server sends it again, and the server is told until it has heard.
#[test] fn what_was_taken_back_without_a_line_is_taken_back_all_the_same() {
    let mut a = inside(); let vex = a.meet(&person("01a-vex", "Vex")); let id = "0190bbbb-0000-7000-8000-000000000001"; a.house.rooms[vex].chat = Some("0190aaaa-0000-7000-8000-0000000000aa".into()); let m = json!({ "id": id, "channelId": "0190aaaa-0000-7000-8000-0000000000aa", "authorId": "01a-me", "content": "too late", "createdAt": MS });
    say(&mut a, "MESSAGE_CREATE", m.clone()); let to = To::One(vex); let k = a.house.talk(to).iter().position(|m| m.text == "too late").expect("said"); a.asks(); a.act(Act::Unsay(to, k)); let c = last(&mut a); assert_eq!((c.1.as_str(), c.2.as_str()), ("DELETE", "/api/channels/0190aaaa-0000-7000-8000-0000000000aa/messages/0190bbbb-0000-7000-8000-000000000001"));
    a.answer(c.0, 0, ""); assert!(a.notice.as_ref().is_some_and(|t| t.0.contains("ยังลบไม่ได้")), "it says so"); assert!(a.saved().contains("\"taken\""), "and it is known after a restart"); a.act(Act::Open(to)); for c in calls(&a.asks()).into_iter().filter(|c| c.2.contains("/messages?")) { a.answer(c.0, 200, &json!({ "messages": [m] }).to_string()); } assert!(!a.house.talk(to).iter().any(|m| m.text == "too late"), "the server does not know yet, and the app does");
    let mut ms = MS + 1000; let mut again = None; for _ in 0..40 { ms += 1000; a.clock(ms, 420); a.tick(0.05); if let Some(c) = calls(&a.asks()).into_iter().find(|c| c.1 == "DELETE") { again = Some(c); break; } } let c = again.expect("told again by itself"); a.answer(c.0, 200, "{}"); assert!(a.house.taken.is_empty()); for _ in 0..40 { ms += 1000; a.clock(ms, 420); a.tick(0.05); } assert!(!calls(&a.asks()).iter().any(|c| c.1 == "DELETE"));
}
/// The answer to "make a group" got lost, and the server's list brought the group here before it was asked again.
#[test] fn whoever_dresses_finds_the_way_for_their_ai() {
    use super::super::dress; let mut a = inside(); a.house.rooms[0].era = Some(warren_page::Page { id: "2007".into(), ..Default::default() }); a.show(Place::Page(0)); a.act(Act::Dress); rest(&mut a); a.frame(); let asks = press(&mut a, Act::Dressing(dress::Do::Ai)); assert!(calls(&asks).iter().any(|c| c.2 == "/api/me/ais")); assert!(matches!(a.over, Some(over::Over::Desk(Desk::Set(Set::Ais))))); a.act(Act::Shut); rest(&mut a); assert!(a.dressing(), "and back to where one was");
    let mut a = mac(); a.show(Place::Page(0)); a.act(Act::Dress); rest(&mut a); a.frame(); assert!(spot(&a, Act::Dressing(dress::Do::Ai)).is_none(), "nobody is signed in: there is no page for an AI");
}
/// Forty strangers a day may ask, with names chosen to hurt: they go with one press, whoever only wrote stays, and nobody is friends with anybody.
#[test] fn all_unknown_requests_are_turned_down_at_once() {
    let mut a = inside(); let who: Vec<usize> = (0..5).map(|n| a.meet(&person(&format!("0190cccc-0000-7000-8000-{n:012}"), &format!("Nobody {n}")))).collect(); for i in &who[..4] { (a.house.rooms[*i].bond, a.house.rooms[*i].asks_far) = (Bond::Asks, true); } { let r = &mut a.house.rooms[who[4]]; r.talks_far = true; r.unread = 1; r.talk.push(Msg { id: "0190bbbb-0000-7000-8000-000000000009".into(), text: "hi".into(), when: MS, ..Msg::default() }); }
    open_at(&mut a, Desk::Far); press(&mut a, Act::Desk(Do::Open(Desk::Sure(Last::Nobody)))); assert_eq!(a.house.rooms[who[0]].bond, Bond::Asks, "it is asked first"); a.asks(); press(&mut a, Act::Desk(Do::Send)); assert_eq!(a.far_ones(), [who[4]], "gone at once"); let (mut ms, mut n) = (MS + 1000, 0);
    for _ in 0..40 { ms += 100; a.clock(ms, 420); a.tick(0.05); let c: Vec<_> = calls(&a.asks()).into_iter().filter(|c| c.2.starts_with("/api/relationships/")).collect(); assert!(c.len() < 2, "one after the other"); for c in c { assert_eq!(c.1, "DELETE"); n += 1; a.answer(c.0, 200, "{}"); } } assert_eq!(n, 4); assert!(who.iter().all(|i| a.house.rooms[*i].bond == Bond::None));
}
/// Whoever sent their link round has to learn that somebody came, and nobody unknown may ring, be counted or be named for it.
#[test] fn a_stranger_who_waits_is_a_dot_until_one_has_looked() {
    let mut a = inside(); for r in &mut a.house.rooms { if r.bond == Bond::Asks { r.bond = Bond::None; } } let i = a.meet(&person("0190cccc-0000-7000-8000-000000000001", "Kid is ugly")); (a.house.rooms[i].bond, a.house.rooms[i].asks_far) = (Bond::Asks, true); rest(&mut a); a.frame(); let tab = |a: &mut App| a.spoken().into_iter().find(|s| s.kind == "tab" && s.words.starts_with("เพื่อน")).expect("the tab").words;
    let t = tab(&mut a); assert!(t.contains("มีคนรออยู่") && !t.contains("ugly") && !t.contains('1'), "{t}"); assert!(!a.asks().iter().any(|x| matches!(x, Ask::Badge { n } if *n > 0)), "and nothing on the icon"); open_at(&mut a, Desk::Far); a.act(Act::Shut); rest(&mut a); a.frame(); assert_eq!(tab(&mut a), "เพื่อน"); assert!(a.saved().contains("\"met\"")); assert!(a.far_any(), "they wait there all the same");
    let j = a.meet(&person("0190cccc-0000-7000-8000-000000000002", "B")); (a.house.rooms[j].bond, a.house.rooms[j].asks_far) = (Bond::Asks, true); a.web.rev += 1; rest(&mut a); a.frame(); assert!(tab(&mut a).contains("มีคนรออยู่"), "another one");
}
#[test] fn friends_of_friends_may_find_you_or_not() {
    let mut a = inside(); a.settings_are(&json!({ "dmPrivacy": "everyone", "viaFriends": true, "discover": true })); set_at(&mut a, Set::Seen); a.frame(); assert!(a.spoken().iter().any(|s| s.words.contains("ให้คนใหม่เจอ"))); let asks = press(&mut a, Act::Desk(Do::Via(false))); let c = calls(&asks).pop().expect("saved"); assert_eq!((c.1.as_str(), c.2.as_str(), c.3), ("PATCH", "/api/me/settings", json!({ "viaFriends": false }))); rest(&mut a); a.frame(); assert!(!a.spoken().iter().any(|s| s.words.contains("ให้คนใหม่เจอ")), "off here is off there too");
    a.settings_are(&json!({ "dmPrivacy": "everyone" })); rest(&mut a); a.frame(); assert!(spot(&a, Act::Desk(Do::Via(false))).is_none() && spot(&a, Act::Desk(Do::Via(true))).is_none(), "a server from before knows nothing of it");
}
/// A picture that scrolled out of sight may have been thrown away: nothing goes out with an empty frame.
#[test] fn no_picture_of_the_page_goes_out_without_all_its_photos() {
    let mut a = inside(); let mut ms = MS + 1000; a.clock(ms, 420); a.house.rooms[0].era = Some(warren_page::edit_json(&warren_page::Page { id: "2009".into(), ..Default::default() }.json(), &json!([{ "do": "add", "thing": { "kind": "sticker", "of": "bow" } }]).to_string()).doc);
    let step = |a: &mut App, ms: &mut i64, n: usize| { let mut v = vec![]; for _ in 0..n { *ms += 1000; a.clock(*ms, 420); a.tick(0.05); v.extend(a.asks()); } v }; let mine = |v: &[Ask]| v.iter().find_map(|x| if let Ask::Card { id, .. } = x { Some(*id) } else { None });
    a.asks(); a.card_later(); let v = step(&mut a, &mut ms, 9); let c = calls(&v).into_iter().find(|c| c.2 == "/api/me/page/card").expect("asked"); a.answer(c.0, 200, r#"{"rev":7,"card":{"rev":7,"at":1},"print":null}"#); assert!(mine(&step(&mut a, &mut ms, 3)).is_none(), "nothing is here yet");
    let all = a.link.needs.clone(); assert!(!all.is_empty()); for p in &all { a.got(*p, 10.0, 10.0); } a.lost(all[0]); assert!(mine(&step(&mut a, &mut ms, 3)).is_none(), "one was thrown away"); assert!(a.wants().iter().any(|w| Pic::Photo(w.0) == all[0]), "and is asked for again"); assert!(a.in_use().contains(&all[0]), "the others stay until it is painted");
    a.got(all[0], 10.0, 10.0); let id = mine(&step(&mut a, &mut ms, 3)).expect("now it goes"); a.answer(id, 0, ""); assert!(mine(&step(&mut a, &mut ms, 20)).is_none()); assert!(calls(&step(&mut a, &mut ms, 50)).iter().any(|c| c.2 == "/api/me/page/card"), "tried again after a minute");
    // one that never comes: no picture at all, and it is tried again
    a.lost(all[0]); let c = { a.card_later(); let v = step(&mut a, &mut ms, 9); calls(&v).into_iter().rfind(|c| c.2 == "/api/me/page/card") }; if let Some(c) = c { a.answer(c.0, 200, r#"{"rev":7,"card":{"rev":7,"at":1},"print":null}"#); } assert!(mine(&step(&mut a, &mut ms, 40)).is_none());
}
#[test] fn a_group_is_made_once() {
    let mut a = inside(); let (vex, mai) = (a.meet(&person("01a-vex", "Vex")), a.meet(&person("01a-mai", "Mai"))); for i in [vex, mai] { a.house.rooms[i].bond = Bond::Friend; } a.act(Act::NewChat); a.act(Act::Choose(vex)); a.act(Act::Choose(mai)); a.asks(); a.act(Act::Start); let c = calls(&a.asks()).into_iter().find(|c| c.2 == "/api/channels/group").expect("made"); let to = a.chat.expect("open"); let nonce = c.3["nonce"].as_str().expect("its own name").to_string(); rest(&mut a); a.frame(); a.typed("are you there?", true); a.answer(c.0, 0, "");
    let g = "0190aaaa-0000-7000-8000-0000000000ab"; let made = json!({ "id": g, "type": "group_dm", "name": null, "ownerId": "01a-me", "members": [person("01a-me", "Me"), person("01a-vex", "Vex"), person("01a-mai", "Mai")], "lastMessageId": null }); say(&mut a, "CHANNEL_CREATE", made.clone()); let To::Many(n) = to else { panic!() }; a.net_group(n); let c = calls(&a.asks()).into_iter().find(|c| c.2 == "/api/channels/group").expect("asked again"); assert_eq!(c.3["nonce"].as_str(), Some(nonce.as_str()), "the same one"); a.answer(c.0, 200, &json!({ "channel": made }).to_string());
    let here: Vec<To> = a.talks().into_iter().filter(|t| matches!(t, To::Many(k) if a.house.groups[*k].who.len() >= 2 && !a.house.groups[*k].out)).collect(); assert_eq!(here.len(), 1, "there is one"); assert_eq!(a.chat, Some(here[0]), "and it is the one that is open"); assert!(a.house.talk(here[0]).iter().any(|m| m.text == "are you there?"), "with what was written there");
}
#[test] fn a_new_name_says_what_becomes_of_the_old_one() {
    let mut a = inside(); let said = |a: &mut App| a.spoken().iter().any(|s| s.words.contains("ชื่อเดิม")); open_at(&mut a, Desk::Me); a.frame(); assert!(!said(&mut a), "nothing is changed yet"); a.texts.insert("a-user".into(), "someone_new".into()); a.web.rev += 1; rest(&mut a); a.frame(); assert!(said(&mut a)); a.mine.guest = true; rest(&mut a); a.frame(); assert!(!said(&mut a), "a guest's old links go on leading here");
    // somebody who has another name by now is found by the old one, and so are you
    let mut a = inside(); let me = a.house.rooms[0].id.clone(); a.go("/app/@guest_ab12cd"); let c = calls(&a.asks()).into_iter().find(|c| c.2.ends_with("/api/profiles/guest_ab12cd")).expect("asked for"); a.answer(c.0, 200, &json!({ "user": { "id": "0190aaaa-0000-7000-8000-000000000077", "username": "nina", "displayName": "Nina" }, "profile": {} }).to_string()); let Place::Page(i) = a.place else { panic!("not there") }; assert_eq!(a.house.rooms[i].handle, "nina");
    a.act(Act::Tab(Place::Feed)); a.go("/app/@guest_ab12cd"); let c = calls(&a.asks()).into_iter().find(|c| c.2.ends_with("/api/profiles/guest_ab12cd")).expect("asked for"); a.answer(c.0, 200, &json!({ "user": { "id": me, "username": "me", "displayName": "Me" }, "profile": {} }).to_string()); assert_eq!(a.place, Place::Page(0));
}
#[test] fn a_group_has_people_a_name_and_can_be_quiet() {
    let mut a = inside(); let g = "0190aaaa-0000-7000-8000-0000000000aa"; let vex = who(&a, "01a-vex"); let made = |m: Value| { let mut c = json!({ "id": g, "type": "group_dm", "name": "us", "members": [person("01a-me", "Me"), person("01a-vex", "Vex")], "lastMessageId": null }); if !m.is_null() { c["muted"] = m; } c };
    say(&mut a, "CHANNEL_CREATE", made(Value::Null)); let to = a.where_is(g).expect("a group"); let To::Many(k) = to else { panic!() }; a.act(Act::Open(to)); open_at(&mut a, Desk::More(About::Crowd(k))); a.frame(); assert!(spot(&a, Act::Desk(Do::Hush(to))).is_none(), "the server knows nothing of it");
    press(&mut a, Act::Desk(Do::Open(Desk::Called(k)))); rest(&mut a); assert_eq!(a.text("a-group"), "us"); a.texts.insert("a-group".into(), "night owls".into()); let c = calls(&press(&mut a, Act::Desk(Do::Send))).pop().expect("asked"); assert_eq!((c.1.as_str(), c.2.as_str(), &c.3["name"]), ("PATCH", format!("/api/channels/{g}").as_str(), &json!("night owls"))); a.act(Act::Shut);
    // who is in it, and friends who are not yet
    let nok = a.meet(&person("0190aaaa-0000-7000-8000-000000000077", "Nok")); a.house.rooms[nok].bond = Bond::Friend; open_at(&mut a, Desk::Folk(k)); a.frame(); assert!(spot(&a, Act::Card(vex)).is_some()); let c = calls(&press(&mut a, Act::Desk(Do::Bring(k, nok)))).pop().expect("asked"); assert_eq!((c.1.as_str(), c.2.as_str()), ("PUT", format!("/api/channels/{g}/members/0190aaaa-0000-7000-8000-000000000077").as_str()));
    a.answer(c.0, 200, r#"{"asked":true}"#); assert_eq!(a.house.groups[k].who.len(), 1, "asked, not in it"); a.act(Act::Shut);
    // quiet: it is still unread, and nothing else says so
    a.act(Act::Tab(Place::Feed)); rest(&mut a); let write = |a: &mut App, n: u32| { say(a, "MESSAGE_CREATE", json!({ "id": format!("0190bbbb-0000-7000-8000-{n:012}"), "channelId": g, "authorId": "01a-vex", "content": "psst", "createdAt": MS + n as i64 })); a.asks().iter().any(|x| matches!(x, Ask::Ring { .. })) }; assert!(write(&mut a, 1)); let before = a.unheard(); assert!(before > 0);
    say(&mut a, "CHANNEL_UPDATE", made(json!(false))); open_at(&mut a, Desk::More(About::Crowd(k))); a.frame(); let c = calls(&press(&mut a, Act::Desk(Do::Hush(to)))).pop().expect("asked"); assert_eq!((c.2.as_str(), &c.3["muted"]), (format!("/api/channels/{g}/mine").as_str(), &json!(true))); rest(&mut a); assert!(!write(&mut a, 2)); assert!(a.house.unread(to) >= 2, "it can be seen in the list"); assert!(a.unheard() < before);
    a.answer(c.0, 500, "{}"); assert!(write(&mut a, 3), "it did not work, so it is not quiet");
}
#[test] fn a_group_with_strangers_waits_quietly_for_a_yes() {
    let mut a = inside(); let g = "0190aaaa-0000-7000-8000-0000000000ab"; let made = |far: bool| { let mut c = json!({ "id": g, "type": "group_dm", "name": "party", "muted": false, "members": [person("01a-me", "Me"), person("01a-vex", "Vex"), person("0190aaaa-0000-7000-8000-000000000078", "Zed")], "lastMessageId": null }); if far { c["tie"] = json!(false); } c };
    let heard = |a: &mut App, n: u32| { say(a, "MESSAGE_CREATE", json!({ "id": format!("0190bbbb-0000-7000-8000-{n:012}"), "channelId": g, "authorId": "0190aaaa-0000-7000-8000-000000000078", "content": "come at four", "createdAt": MS + n as i64 })); a.asks().iter().any(|x| matches!(x, Ask::Ring { .. })) };
    say(&mut a, "CHANNEL_CREATE", made(true)); let to = a.where_is(g).expect("a group"); let To::Many(k) = to else { panic!() }; assert!(!a.talks().contains(&to)); let before = a.unheard(); assert!(!heard(&mut a, 1)); assert_eq!((a.unheard(), a.toast.is_none()), (before, true)); assert!(a.far_any());
    say(&mut a, "CALL_RING", json!({ "channelId": g, "callerId": "01a-vex" })); assert!(!a.asks().iter().any(|x| matches!(x, Ask::Ring { .. })));
    // it is found with the others nobody knows, read there, and one yes makes it like any other
    a.act(Act::Tab(Place::Chats)); rest(&mut a); a.frame(); open_at(&mut a, Desk::Far); a.frame(); press(&mut a, Act::Desk(Do::Enter(k))); rest(&mut a); a.frame(); assert!(a.spoken().iter().any(|s| s.words.contains("come at four"))); assert!(!a.talks().contains(&to), "reading is not a yes");
    let c = calls(&press(&mut a, Act::Desk(Do::Stay(k)))).into_iter().find(|c| c.1 == "PUT").expect("said"); assert_eq!(c.2, format!("/api/me/group-asks/{g}")); assert!(a.talks().contains(&to)); a.answer(c.0, 403, r#"{"error":{"code":"held"}}"#); assert!(!a.talks().contains(&to)); say(&mut a, "CHANNEL_UPDATE", made(false)); assert!(a.talks().contains(&to)); a.act(Act::Tab(Place::Feed)); rest(&mut a); assert!(heard(&mut a, 2));
    // to write in it is one too
    say(&mut a, "CHANNEL_UPDATE", made(true)); assert!(!a.talks().contains(&to)); a.utter(to, "hi".into(), None, None); assert!(a.talks().contains(&to));
}
#[test] fn what_is_so_only_today_is_not_on_the_page_behind_the_link() {
    let mut a = inside(); a.clock(MS, 420); a.house.rooms[0].era = Some(warren_page::Page { id: "2009".into(), ..Default::default() }); let one = a.shot(1).expect("a page").scene; a.clock(MS + 86_400_000, 420); a.web.rev += 1; assert!(one == a.shot(1).expect("a page").scene, "the calendar circles no day");
    // a month later it is painted again, though nothing on it changed
    let wanted = |a: &mut App, at: i64| { a.card_answer(link::Shown::Wanted, 200, &json!({ "rev": 7, "card": { "rev": 7, "at": at }, "print": { "rev": 7, "at": at } })); let mut ms = a.now(); (0..40).any(|_| { ms += 1000; a.clock(ms, 420); a.tick(0.05); loaded(a); a.asks().iter().any(|x| matches!(x, Ask::Card { n: 1, .. })) }) };
    let now = a.now(); assert!(!wanted(&mut a, now)); assert!(wanted(&mut a, now - 40 * 86_400_000));
}
#[test] fn signing_out_is_asked_once() {
    let mut a = inside(); set_at(&mut a, Set::List); rest(&mut a); a.asks(); press(&mut a, Act::Desk(Do::Open(Desk::Sure(Last::Out)))); assert!(a.net.on() && a.spoken().iter().any(|s| s.words.contains("รออยู่ที่เดิม"))); let asks = press(&mut a, Act::Desk(Do::Send)); assert!(calls(&asks).iter().any(|c| c.2 == "/api/auth/logout")); assert!(!a.net.on() && a.over.is_none());
    // what would be gone with it is counted
    let mut a = inside(); let v = a.house.rooms.iter().position(|r| r.bond == Bond::Friend).expect("a friend"); a.drafts.insert(To::One(v), "ยังไม่จบ".into()); a.utter(To::One(v), "รอเน็ต".into(), None, None); open_at(&mut a, Desk::Sure(Last::Out)); rest(&mut a); assert!(a.spoken().iter().any(|s| s.words.contains("มี 2 อย่างในเครื่องนี้")), "{:?}", a.left_here());
    let a = mac();
    assert!(!a.house.rooms[0].face.is_empty() && a.house.rooms[0].face == "era/t_sky.jpg", "whoever is signed out does not wear a stranger's face");
}

#[test] fn every_subject_has_a_page_and_each_goes_back_to_the_list() {
    for (w, h) in [(1470.0, 849.0), (760.0, 400.0), (390.0, 844.0), (320.0, 568.0)] { for (lang, signed) in [("th", true), ("en", true), ("en", false)] { for quiet in [0, 2] {
        let mut a = if signed { let mut a = inside(); a.settings_are(&json!({ "dmPrivacy": "friends", "commentsFrom": "friends", "wallFrom": "friends", "postsFor": "everyone", "wallFor": "friends", "viaFriends": true, "discover": true, "hush": [] })); a } else { mac() }; a.manner(lang, true); a.house.quiet = quiet; a.resize(w, h, 1.0, [0.0; 2]); let from = a.place; press(&mut a, Act::Card(0)); press(&mut a, Act::Set(Set::List)); a.trail.retain(|w| w.place == from); rest(&mut a); assert!(a.over.is_none() && a.place == Place::Settings(Set::List)); let wide = a.wide();
        for (s, _) in Set::NAMES {
            if !signed && !matches!(s, Set::Screen | Set::Style | Set::Warren) { assert!(spot(&a, Act::Set(s)).is_none(), "{s:?} is nobody's yet"); continue; }
            // (what stands on the five keys is come by from the screen, the card, and the keys themselves)
            if s == Set::Keys { a.act(Act::Set(s)); } else { for _ in 0..20 { if spot(&a, Act::Set(s)).is_some() { break; } a.slide(Pane::Settings, [0.0, -60.0]); a.frame(); } press(&mut a, Act::Set(s)); } rest(&mut a); assert_eq!(a.place, Place::Settings(s)); let p = a.at(); let title = a.tr(s.title()).to_string(); assert!(a.spoken().iter().any(|x| x.words.contains(&title)), "{s:?} {w} {lang}");
            for x in &a.hits { if !matches!(x.act, Act::Pane(_) | Act::Panel | Act::Nothing) && a.place == Place::Settings(s) { assert!(x.c[0] - x.half[0] >= -1.0 && x.c[0] + x.half[0] <= w + 1.0, "{:?}", x.act); } }
            // its address leads to it, and one step leads back
            if wide { assert!(a.trail.len() == 1, "beside the list it is no step further"); } else { a.back(); rest(&mut a); assert_eq!(a.place, Place::Settings(Set::List)); } let mut b = if signed { inside() } else { mac() }; b.go(&p); assert_eq!(b.place, Place::Settings(s), "{p}");
        }
        a.back(); rest(&mut a); assert_eq!(a.place, Place::Feed);
    } } }
}
#[test] fn a_window_that_becomes_narrow_keeps_the_subject_and_the_way_back() {
    let mut a = inside(); set_at(&mut a, Set::Style); a.resize(390.0, 844.0, 1.0, [0.0; 2]); rest(&mut a); assert_eq!(a.place, Place::Settings(Set::Style)); a.back(); rest(&mut a); assert_eq!(a.place, Place::Settings(Set::List)); a.act(Act::Set(Set::Account)); rest(&mut a); a.resize(1470.0, 849.0, 1.0, [0.0; 2]); rest(&mut a); assert_eq!(a.place, Place::Settings(Set::Account)); a.back(); rest(&mut a); assert_eq!(a.place, Place::Feed, "the list was beside it all the time");
}
#[test] fn how_much_style_is_chosen_there_too() { let mut a = mac(); set_at(&mut a, Set::Style); press(&mut a, Act::Quiet(2)); rest(&mut a); assert_eq!(a.house.quiet, 2); assert!(a.dressy(0).is_none() && spot(&a, Act::Quiet(0)).is_some()); }
#[test] fn the_list_promises_nothing_about_who_sees_you() { let mut a = inside(); a.settings_are(&json!({ "dmPrivacy": "friends", "commentsFrom": "friends", "wallFrom": "friends", "postsFor": "friends", "wallFor": "friends" })); set_at(&mut a, Set::List); let n = a.spoken().iter().filter(|s| s.words.contains("แค่เพื่อน")).count(); assert_eq!(n, 1, "a page opens for whoever has its address: only who writes to you is said here"); }
/// Whoever has something to say to Warren finds where to, and it is the address the website gives.
#[test] fn there_is_an_address_to_write_to() {
    assert!(include_str!("../../../../shared/site.ts").contains(&format!("contact: '{}'", super::super::account::CONTACT)));
    for (w, h) in [(1470.0, 849.0), (375.0, 700.0)] { let mut a = inside(); a.resize(w, h, 1.0, [0.0; 2]); set_at(&mut a, Set::Warren); a.asks(); assert!(press(&mut a, Act::Desk(Do::Write)).contains(&Ask::Copy { text: "warren@coldter.com".into() })); }
}
