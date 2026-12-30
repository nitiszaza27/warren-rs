//! Talking by a number: how one gets it, how one comes in with it, what stands in the room, and what is said when there is no such room.
use super::*;
use super::super::account::{About, Desk, Do as Deed};
use super::super::number::{Do, FIELD, number_in};

const WINDOWS: [(f32, f32); 5] = [(1440.0, 860.0), (1100.0, 760.0), (820.0, 700.0), (390.0, 844.0), (320.0, 568.0)];
const ROOM: &str = "0190dddd-0000-7000-8000-000000000001";
fn alone(w: f32, h: f32) -> App { let mut a = inside(); a.is_typing(false); a.resize(w, h, 2.0, [0.0; 2]); for r in a.house.rooms.iter_mut().skip(1) { (r.bond, r.chat, r.last) = (Bond::None, None, 0); r.talk.clear(); } a.house.groups.clear(); a.chat = None; a.act(Act::Tab(Place::Chats)); a.chat = None; rest(&mut a); a.asks(); a }
fn room(code: Value, who: &[&str]) -> Value { let mut m = vec![person("01a-me", "Me")]; m.extend(who.iter().map(|n| person(&format!("01a-{}", n.to_lowercase()), n))); json!({ "channel": { "id": ROOM, "type": "group_dm", "ownerId": "01a-me", "members": m, "lastMessageId": null, "lastReadMessageId": null, "code": code, "codeUntil": if code.is_null() { Value::Null } else { json!(MS + 80_000_000) } } }) }
fn asked(a: &mut App, v: Vec<Ask>, method: &str, path: &str) -> u32 { let mut all = v; all.extend(a.asks()); let c = calls(&all); c.iter().find(|c| c.1 == method && c.2 == path).unwrap_or_else(|| panic!("{method} {path} in {c:?}")).0 }
fn words(a: &mut App) -> Vec<String> { rest(a); a.frame(); a.spoken().iter().map(|s| s.words.clone()).collect() }
fn says(a: &mut App, t: &str) -> bool { words(a).iter().any(|s| s.contains(t)) }
fn types(a: &mut App, t: &str) -> Vec<Ask> { let mut v = press(a, Act::Type(FIELD)); a.is_typing(true); a.frame(); assert_eq!(a.field().map(|f| f.id.clone()).as_deref(), Some(FIELD)); a.typed(t, false); v.extend(a.asks()); v }
/// Alone in a room of one's own.
fn opened(w: f32, h: f32) -> App { let mut a = alone(w, h); let v = press(&mut a, Act::Number(Do::Open)); let id = asked(&mut a, v, "POST", "/api/rooms"); a.answer(id, 200, &room(json!("483920"), &[]).to_string()); rest(&mut a); a }

#[test] fn a_number_is_read_however_it_was_sent() {
    for (t, want) in [("483920", Some("483920")), (" 483 920 ", Some("483920")), ("483-920", Some("483920")), ("๔๘๓๙๒๐", Some("483920")), ("https://warren.watsocial.net/r/483920", Some("483920")), ("48392", None), ("4839201", None), ("083920", None), ("48392a", None), ("", None)] { assert_eq!(number_in(t).as_deref(), want, "{t}"); }
}
#[test] fn a_room_opens_with_one_press_and_its_number_can_be_sent() {
    for (w, h) in WINDOWS {
        let mut a = opened(w, h); let to = a.where_is(ROOM).expect("a talk of yours"); assert_eq!((a.place, a.chat), (Place::Chats, Some(to)), "{w}: one is in it"); assert!(says(&mut a, "483 920"), "{w}: {:?}", words(&mut a)); assert_eq!(a.title(to), "ห้องคุย"); let To::Many(g) = to else { panic!() };
        let v = press(&mut a, Act::Number(Do::Send(g))); assert!(v.iter().any(|x| matches!(x, Ask::Share { url, text } if url.ends_with("/r/483920") && text.contains("483 920"))), "{w}: {v:?}"); let v = press(&mut a, Act::Number(Do::Copy(g))); assert!(v.contains(&Ask::Copy { text: "483920".into() }), "{w}: {v:?}");
        // it stands among your chats, above what is older, and says its number
        assert_eq!(a.talks().first(), Some(&to)); assert!(a.last(to).0.contains("483 920"));
        // somebody comes in: the number makes room for them, and stays under the name
        say(&mut a, "CHANNEL_UPDATE", room(json!("483920"), &["Vex"])["channel"].clone()); let mut m = message("0190eeee-0000-7000-8000-000000000001", "01a-vex", "", MS); m["channelId"] = json!(ROOM); m["embed"] = json!({ "type": "came" }); say(&mut a, "MESSAGE_CREATE", m); rest(&mut a);
        assert!(says(&mut a, "Vex เข้ามาแล้ว"), "{w}: {:?}", words(&mut a)); assert_eq!(a.title(to), "Vex"); assert!(a.whereabouts(to).contains("483 920") && a.whereabouts(to).contains("2 คน")); assert_eq!(a.house.unread(to), 0);
    }
}
#[test] fn whoever_types_the_number_is_in_without_pressing_anything() {
    for (w, h) in WINDOWS {
        let mut a = alone(w, h); let v = types(&mut a, "483 92"); assert!(calls(&v).iter().all(|c| !c.2.contains("/rooms/")), "{w}: not all there"); a.typed("483 920", false); let id = asked(&mut a, vec![], "PUT", "/api/rooms/483920/me"); a.typed("483 920", false); assert!(calls(&a.asks()).is_empty(), "{w}: once");
        // none there: it says so under the field, and trying the same again takes a press
        a.answer(id, 404, r#"{"error":{"code":"no_room","message":"x"}}"#); assert!(says(&mut a, "ไม่มีห้องเลขนี้"), "{w}: {:?}", words(&mut a)); a.typed("483 920", false); assert!(calls(&a.asks()).is_empty()); a.typed("48392", false); assert!(!says(&mut a, "ไม่มีห้องเลขนี้"), "{w}"); a.asks(); a.typed("483921", false); let id = asked(&mut a, vec![], "PUT", "/api/rooms/483921/me");
        a.answer(id, 200, &room(json!("483921"), &["Vex"]).to_string()); rest(&mut a); assert_eq!(a.chat, a.where_is(ROOM), "{w}"); assert!(a.text(FIELD).is_empty() && a.over.is_none());
    }
}
/// Nobody is signed in, and nobody looks around.
fn nobody(w: f32, h: f32) -> App { let mut a = mac(); a.around_in = false; a.is_typing(false); a.resize(w, h, 2.0, [0.0; 2]); rest(&mut a); a.frame(); a.asks(); a }
fn guest() -> String { let mut me = person("01a-me", "แขก 4821"); me["guest"] = json!(true); json!({ "me": me }).to_string() }
#[test] fn the_app_opens_with_a_room_to_talk_and_nobody_who_was_made_up() {
    for code in ["th", "en"] { for (w, h) in WINDOWS {
        let mut a = nobody(w, h); a.manner(code, false); rest(&mut a); a.frame(); let all = words(&mut a); let made = a.house.rooms.iter().skip(1).map(|r| r.name.clone()).filter(|n| !n.is_empty()).collect::<Vec<_>>(); assert!(!all.iter().any(|t| made.iter().any(|n| t.contains(n.as_str()))), "{code} {w}: {all:?}");
        let whole = |a: &App, act: Act| a.hits.iter().any(|k| k.act == act && k.c[0] - k.half[0] >= 0.0 && k.c[0] + k.half[0] <= w && k.c[1] - k.half[1] >= 0.0 && k.c[1] + k.half[1] <= h); for act in [Act::Number(Do::Open), Act::Number(Do::Enter), Act::Type(FIELD), Act::Desk(Deed::Open(Desk::In)), Act::Desk(Deed::Open(Desk::Up)), Act::Desk(Deed::Read("/terms")), Act::Desk(Deed::Read("/privacy"))] { assert!(whole(&a, act), "{code} {w}: {act:?}"); }
        for p in [Place::Swipe, Place::Crews, Place::Chats, Place::People] { assert!(spot(&a, Act::Tab(p)).is_none(), "{code} {w}: {p:?}"); }
        // a PC has the three buttons of the window at the right: the ways to an account are beside them
        if w > 700.0 { a.corner = [0.0, 138.0]; rest(&mut a); a.frame(); for act in [Act::Desk(Deed::Open(Desk::In)), Act::Desk(Deed::Open(Desk::Up))] { assert!(a.hits.iter().any(|k| k.act == act && k.c[0] + k.half[0] <= w - 138.0), "{code} {w}: {act:?}"); } a.corner = [0.0; 2]; rest(&mut a); a.frame(); }
        // the keys are up: the field and its key are over them
        a.act(Act::Type(FIELD)); a.is_typing(true); a.keyboard(h * 0.42); rest(&mut a); a.frame(); if w < 760.0 { for act in [Act::Type(FIELD), Act::Number(Do::Enter)] { assert!(a.hits.iter().any(|k| k.act == act && k.c[1] + k.half[1] <= h * 0.58), "{code} {w}: {act:?} over the keys"); } } a.is_typing(false); a.keyboard(0.0); rest(&mut a); a.frame();
        // whoever wants to look around first does, and has the five; signed out, one is outside again
        press(&mut a, Act::Number(Do::Around)); rest(&mut a); a.frame(); assert!(!a.out_here() && spot(&a, Act::Tab(Place::People)).is_some() && spot(&a, Act::Door).is_some(), "{code} {w}");
    } }
    let mut a = inside(); assert!(!a.out_here()); a.leave(); assert!(a.out_here());
}
#[test] fn from_outside_one_press_is_enough_and_nothing_is_asked() {
    for (w, h) in WINDOWS { for typed in [false, true] {
        let mut a = nobody(w, h); let v = if typed { types(&mut a, "483 920") } else { press(&mut a, Act::Number(Do::Open)) }; assert!(v.contains(&Ask::Human) && a.over.is_none(), "{w}: {v:?}"); a.act(Act::Number(Do::Open)); assert!(!a.asks().contains(&Ask::Human), "{w}: once");
        // the check did not work: it says so there, and can be pressed again
        a.human(""); assert!(says(&mut a, "ตรวจไม่ผ่าน"), "{w}: {:?}", words(&mut a)); a.is_typing(false); let v = press(&mut a, Act::Number(if typed { Do::Enter } else { Do::Open })); assert!(v.contains(&Ask::Human), "{w}"); assert!(!says(&mut a, "ตรวจไม่ผ่าน"), "{w}"); a.human("t"); let id = asked(&mut a, vec![], "POST", "/api/auth/guest"); a.answer(id, 0, ""); assert!(says(&mut a, "ต่อเน็ตไม่ได้"), "{w}");
        press(&mut a, Act::Number(if typed { Do::Enter } else { Do::Open })); a.human("t"); let id = asked(&mut a, vec![], "POST", "/api/auth/guest"); a.answer(id, 200, &guest()); let (method, path) = if typed { ("PUT", "/api/rooms/483920/me") } else { ("POST", "/api/rooms") }; let id = asked(&mut a, vec![], method, path); a.answer(id, 200, &room(json!("483920"), &[]).to_string()); rest(&mut a);
        assert!(a.over.is_none() && a.dress.to == 0.0 && a.notice.is_none(), "{w} {typed}: nothing is said of a page they have not looked at: {:?}", a.over); assert_eq!((a.place, a.chat), (Place::Chats, a.where_is(ROOM)), "{w} {typed}"); assert!(a.text(FIELD).is_empty());
    } }
}
#[test] fn a_link_to_a_room_fills_its_number_in_for_whoever_is_nobody_here_yet() {
    for (looks, way) in [(false, "/r/483920"), (true, "/r/483920"), (true, "/r/new")] {
        let mut a = nobody(390.0, 844.0); a.around_in = looks; if looks { a.act(Act::Tab(Place::People)); rest(&mut a); } a.go(way); rest(&mut a); a.frame(); assert!(a.out_here() && a.over.is_none(), "{way}"); assert_eq!(a.text(FIELD), if way == "/r/new" { "" } else { "483 920" }); assert!(!a.asks().contains(&Ask::Human), "{way}: a press goes in, a link does not");
    }
    // from the house one looks around in, a name can be said first
    let mut a = phone(); a.act(Act::Tab(Place::Chats)); a.chat = None; rest(&mut a); a.asks(); a.act(Act::Number(Do::Open)); assert!(matches!(a.over, Some(over::Over::Desk(Desk::Try)))); a.act(Act::Desk(Deed::Send)); assert!(a.asks().contains(&Ask::Human)); a.human("t"); let id = asked(&mut a, vec![], "POST", "/api/auth/guest");
    a.answer(id, 200, &guest()); let id = asked(&mut a, vec![], "POST", "/api/rooms"); a.answer(id, 200, &room(json!("483920"), &[]).to_string()); rest(&mut a); assert!(a.over.is_none()); assert_eq!(a.chat, a.where_is(ROOM));
}
#[test] fn two_in_a_room_are_not_told_each_time_who_speaks() {
    for (w, h) in WINDOWS {
        let mut a = opened(w, h); let Some(to @ To::Many(g)) = a.where_is(ROOM) else { panic!() }; say(&mut a, "CHANNEL_UPDATE", room(json!("483920"), &["Vex"])["channel"].clone()); let mut m = message("0190eeee-0000-7000-8000-000000000001", "01a-vex", "ถึงแล้ว", MS); m["channelId"] = json!(ROOM); say(&mut a, "MESSAGE_CREATE", m); rest(&mut a);
        // its number stands under the name whole, however narrow the window and wherever its three buttons are
        for corner in [0.0, 70.0] { a.corner = [corner, 0.0]; rest(&mut a); assert!(says(&mut a, "483 920"), "{w} {corner}: {:?}", words(&mut a)); } a.corner = [0.0; 2];
        assert!(a.only_one(to, "01a-vex"), "{w}"); say(&mut a, "CHANNEL_UPDATE", room(json!("483920"), &["Vex", "Mai"])["channel"].clone()); rest(&mut a); assert!(!a.only_one(to, "01a-vex"), "{w}: with a third it is said"); a.house.groups[g].who = vec!["01a-mai".into()]; assert!(!a.only_one(to, "01a-vex"), "{w}: and of whoever has left");
    }
}
#[test] fn a_link_that_leads_nowhere_says_so_where_another_number_can_be_typed() {
    let mut a = alone(390.0, 844.0); a.go("/r/483920"); let id = asked(&mut a, vec![], "PUT", "/api/rooms/483920/me"); a.answer(id, 404, r#"{"error":{"code":"no_room","message":"x"}}"#); rest(&mut a); assert!(matches!(a.over, Some(over::Over::Number))); assert!(says(&mut a, "ไม่มีห้องเลขนี้"));
    assert!(a.ours(&format!("{}/r/483920", play::HOME)).is_some(), "said in a chat it opens here");
}
#[test] fn the_dots_close_a_number_and_ask_for_another() {
    for (w, h) in WINDOWS {
        let mut a = opened(w, h); let Some(to @ To::Many(g)) = a.where_is(ROOM) else { panic!() }; let dots = Act::Desk(Deed::Open(Desk::More(About::Crowd(g)))); press(&mut a, dots); let v = press(&mut a, Act::Number(Do::End(g))); let id = asked(&mut a, v, "DELETE", &format!("/api/channels/{ROOM}/code")); a.answer(id, 200, &room(Value::Null, &[]).to_string()); rest(&mut a);
        assert!(a.over.is_none() && a.number_of(g).is_none(), "{w}"); assert!(!a.whereabouts(to).contains("483")); let v = press(&mut a, Act::Number(Do::Anew(g))); let id = asked(&mut a, v, "POST", &format!("/api/channels/{ROOM}/code")); a.answer(id, 200, &room(json!("555123"), &[]).to_string()); assert!(says(&mut a, "555 123"), "{w}");
        // a day later it is none, without anybody saying so
        a.clock(MS + 90_000_000, TZ); rest(&mut a); assert!(a.number_of(g).is_none()); assert!(says(&mut a, "เลขห้องหมดอายุแล้ว"), "{w}: {:?}", words(&mut a));
        // whoever only came in does not give out another
        a.house.groups[g].owner = "01a-vex".into(); a.house.groups[g].who = vec!["01a-vex".into()]; press(&mut a, dots); assert!(a.number_rows(About::Crowd(g)).is_empty(), "{w}");
    }
}
#[test] fn whoever_is_elsewhere_hears_that_somebody_came() {
    let mut a = opened(1440.0, 860.0); let to = a.where_is(ROOM).expect("there"); a.act(Act::Tab(Place::Feed)); rest(&mut a); a.asks(); say(&mut a, "CHANNEL_UPDATE", room(json!("483920"), &["Vex"])["channel"].clone()); let now = a.now(); let mut m = message("0190eeee-0000-7000-8000-000000000001", "01a-vex", "", now); m["channelId"] = json!(ROOM); m["embed"] = json!({ "type": "came" }); say(&mut a, "MESSAGE_CREATE", m);
    assert_eq!(a.toast.map(|t| t.0), Some(to)); assert!(a.asks().iter().any(|x| matches!(x, Ask::Ring { text, .. } if text == "Vex เข้ามาแล้ว")));
}
#[test] fn the_way_in_is_wherever_a_chat_is_begun_and_fits_every_window() {
    for code in ["th", "en"] { for (w, h) in WINDOWS {
        let mut a = alone(w, h); a.manner(code, false); rest(&mut a); let whole = |a: &App, act: Act| a.hits.iter().any(|k| k.act == act && k.c[0] - k.half[0] >= 0.0 && k.c[0] + k.half[0] <= w && k.c[1] + k.half[1] <= h); for act in [Act::Number(Do::Open), Act::Number(Do::Enter), Act::Type(FIELD), Act::Desk(Deed::Pass(0)), Act::Seek] { assert!(whole(&a, act), "{code} {w}: {act:?}"); }
        // the keys are up: the field is still over them
        a.act(Act::Type(FIELD)); a.is_typing(true); a.keyboard(h * 0.42); rest(&mut a); a.frame(); if w < 760.0 { assert!(a.hits.iter().any(|k| k.act == Act::Type(FIELD) && k.c[1] + k.half[1] <= h * 0.58), "{code} {w}: over the keys"); } a.is_typing(false); a.keyboard(0.0); rest(&mut a);
        // with friends it is one of the ways a chat begins
        a.house.rooms[1].bond = Bond::Friend; a.act(Act::NewChat); rest(&mut a); assert!(spot(&a, Act::Type("who")).is_some(), "{w}"); press(&mut a, Act::Number(Do::Sheet)); assert!(matches!(a.over, Some(over::Over::Number)), "{w}"); for act in [Act::Number(Do::Open), Act::Type(FIELD)] { assert!(whole(&a, act), "{code} {w}: on its sheet: {act:?}"); }
    } }
}
#[test] fn the_system_is_asked_about_notifications_only_when_somebody_presses_for_them() {
    use super::super::yours::Bell; let asks = |a: &mut App| a.asks().iter().any(|x| matches!(x, Ask::Notify));
    for (w, h) in [WINDOWS[0], WINDOWS[3]] {
        // whoever writes to somebody is not asked anything
        let mut a = inside(); a.resize(w, h, 2.0, [0.0; 2]); a.may_notify(Bell::Ask); let to = one(&a, "01a-vex"); press(&mut a, Act::Tab(Place::Chats)); a.act(Act::Open(to)); rest(&mut a); a.asks(); a.typed("ตื่นยัง", true); let c = calls(&a.asks()).into_iter().find(|c| c.1 == "POST" && c.2.ends_with("/messages")).expect("sent"); a.answer(c.0, 200, &json!({ "message": message("0190eeee-0000-7000-8000-000000000009", "01a-me", "ตื่นยัง", MS) }).to_string()); rest(&mut a); assert!(!asks(&mut a), "{w}");
        // it can be pressed for while one waits, where what happened stands, and in the settings; and once it is on it is offered no more
        let mut a = opened(w, h); assert!(spot(&a, Act::Bell).is_none(), "{w}: a device that has no such thing"); a.may_notify(Bell::Ask); rest(&mut a); let v = press(&mut a, Act::Bell); assert!(v.contains(&Ask::Notify), "{w}"); a.may_notify(Bell::Yes); rest(&mut a); assert!(spot(&a, Act::Bell).is_none());
        a.may_notify(Bell::Ask); a.show(Place::Notes); rest(&mut a); assert!(spot(&a, Act::Bell).is_some(), "{w}: under the bell"); a.settings_are(&json!({ "hush": [] })); a.show(Place::Settings(settings::Set::Bell)); rest(&mut a); assert!(spot(&a, Act::Bell).is_some(), "{w}: in the settings"); a.may_notify(Bell::No); rest(&mut a); assert!(press(&mut a, Act::Bell).contains(&Ask::Allow { what: "bell" }), "{w}: there it was refused, and there it is changed");
    }
}
#[test] fn whoever_came_in_without_a_name_is_told_what_others_see_and_can_choose_one_there() {
    for (w, h) in WINDOWS {
        for made in ["แขก 4821", "Guest 4821"] {
            let mut a = opened(w, h); assert!(spot(&a, Act::Number(Do::Me)).is_none(), "{w}: Me has a name"); a.mine.guest = true; a.house.rooms[0].name = made.into(); a.web.rev += 1; rest(&mut a); a.frame(); if h < 600.0 { continue; }
            // (what a friend will see is said before it is sent)
            assert!(says(&mut a, "เพื่อนจะเห็นคุณเป็น"), "{w}: {:?}", words(&mut a)); let y = |d: Do| spot(&a, Act::Number(d)).expect("there")[1]; assert!(y(Do::Me) < y(Do::Send(0)), "{w}");
            assert!(says(&mut a, "ใส่ชื่อ"), "{w}: {:?}", words(&mut a)); press(&mut a, Act::Number(Do::Me)); rest(&mut a); assert_eq!(a.text("a-name"), "", "{w}: the one that was made up is not one to go on from"); a.texts.insert("a-name", "เนย".into());
            let c = calls(&press(&mut a, Act::Desk(Deed::Send))).pop().expect("asked"); assert_eq!((c.1.as_str(), c.2.as_str(), &c.3["displayName"]), ("PATCH", "/api/me", &json!("เนย"))); let mut me = person("01a-me", "เนย"); me["guest"] = json!(true); a.answer(c.0, 200, &json!({ "me": me }).to_string()); rest(&mut a); a.frame();
            assert!(a.over.is_none() && spot(&a, Act::Number(Do::Me)).is_none(), "{w}: chosen, and nothing more is said of it"); let g = 0; a.act(Act::Desk(Deed::Open(Desk::More(About::Crowd(g))))); rest(&mut a); a.frame(); assert!(a.number_rows(About::Crowd(g)).iter().any(|r| r.3 == Do::Me && r.2 == "เนย"), "{w}: behind the three dots it can be another one");
        }
    }
}
/// On the narrowest phone, in the longer of the two languages: all of it is in the window, alone in the room and with somebody.
#[test] fn what_one_is_called_is_never_cut_at_the_side() {
    for w in [320.0, 360.0, 390.0, 1470.0] { for lang in ["th", "en"] { for who in [&[][..], &["Fern"][..]] {
        let mut a = alone(w, 760.0); a.manner(lang, true); let v = press(&mut a, Act::Number(Do::Open)); let id = asked(&mut a, v, "POST", "/api/rooms"); a.answer(id, 200, &room(json!("483920"), who).to_string()); a.mine.guest = true; a.house.rooms[0].name = "Guest 4821".into(); a.web.rev += 1; rest(&mut a); a.frame();
        let s = a.spoken().into_iter().find(|s| s.words.contains("Guest 4821") && s.words.contains(if lang == "en" { "Choose a name" } else { "ใส่ชื่อ" })).unwrap_or_else(|| panic!("{w} {lang} {who:?}"));
        // (their face stands 48 before it)
        assert!(s.at[0] >= 48.0 && s.at[0] + s.at[2] <= w, "{w} {lang} {who:?}: {:?}", s.at);
    } } }
}
