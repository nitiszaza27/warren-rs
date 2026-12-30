//! What one does in a talk besides talking: emoji that rise, what begins with "/", a look of one's own, ways of writing that are kept, and a group's
//! picture and people.
use super::*;
use super::super::{account::{About, Desk, Do as D, Last}, hands::Do as Hand, own::{self, HUES, Own}, slash::{deed, faced}};
use super::with_somebody::*;

const G: &str = "0190aaaa-0000-7000-8000-0000000000aa";
fn group(a: &mut App, owner: &str, more: Value) -> To { let mut v = json!({ "id": G, "type": "group_dm", "name": "us", "ownerId": owner, "members": [person("01a-vex", "Vex"), person("01a-mai", "Mai"), person("01a-me", "Me")], "lastMessageId": null }); for (k, x) in more.as_object().into_iter().flatten() { v[k] = x.clone(); } say(a, "CHANNEL_UPDATE", v); a.where_is(G).expect("a group") }
fn sheet(a: &mut App, d: Desk) { a.act(Act::Desk(D::Open(d))); shell(a); rest(a); }
fn sent<'a>(c: &'a [(u32, String, String, Value)], how: &str, path: &str) -> &'a (u32, String, String, Value) { c.iter().find(|c| c.1 == how && c.2 == path).unwrap_or_else(|| panic!("{how} {path}: {c:?}")) }

#[test] fn an_emoji_somebody_sent_rises_for_everybody() {
    for size in BOTH {
        let (mut a, to) = with_vex(size); say(&mut a, "MESSAGE_CREATE", json!({ "id": "0190aaaa-0000-7000-8000-000000000003", "channelId": "c-vex", "authorId": "01a-vex", "content": "🫶😭🫶", "createdAt": MS + 5 })); rest(&mut a); assert!(spot(&a, Act::Burst(to, 0)).is_none(), "words do not"); for _ in 0..60 { a.tick(0.05); } a.asks();
        let mut asks = vec![]; assert!(spot(&a, Act::Burst(to, 2)).is_some()); for _ in 0..3 { a.act(Act::Burst(to, 2)); asks.extend(a.asks()); } assert!(!a.rise.up.is_empty(), "{size:?}"); for _ in 0..30 { a.tick(0.05); asks.extend(a.asks()); } let c = calls(&asks); let c: Vec<_> = c.iter().filter(|c| c.2 == "/api/channels/c-vex/burst").collect(); assert!(c.len() <= 4, "gathered: {c:?}");
        assert_eq!(c.iter().filter(|c| c.3["emoji"] == "🫶").map(|c| c.3["n"].as_u64().unwrap()).sum::<u64>(), 3); assert_eq!(c.iter().filter(|c| c.3["emoji"] == "😭").map(|c| c.3["n"].as_u64().unwrap()).sum::<u64>(), 3); for _ in 0..90 { a.tick(0.05); } assert!(a.rise.up.is_empty(), "and then it is over");
        let up = |a: &mut App, d: Value| { say(a, "BURST", d); !a.rise.up.is_empty() }; assert!(!up(&mut a, json!({ "channelId": "c-vex", "userId": "01a-me", "emoji": "💀", "n": 3 })), "one's own is there already"); assert!(!up(&mut a, json!({ "channelId": "c-vex", "userId": "01a-vex", "emoji": "x", "n": 3 }))); assert!(up(&mut a, json!({ "channelId": "c-vex", "userId": "01a-vex", "emoji": "💀", "n": 9999 }))); a.frame();
        for _ in 0..90 { a.tick(0.05); } a.act(Act::Tab(Place::People)); a.chat = None; assert!(!up(&mut a, json!({ "channelId": "c-vex", "userId": "01a-vex", "emoji": "💀", "n": 3 })), "nobody looks");
    }
}
#[test] fn what_begins_with_a_stroke() {
    assert_eq!((deed("/me โบกมือ"), deed("/me"), deed("/me "), deed("/meme"), deed("/me a\nb"), deed("ว่า /me x")), (Some("โบกมือ"), None, None, None, None, None)); assert_eq!((faced("/shrug").map(|f| crate::words::plain(&f)), faced("/shrug ไม่รู้").map(|f| crate::words::plain(&f)), faced("/shrugs"), faced("/me x"), faced("shrug")), (Some("¯\\_(ツ)_/¯".into()), Some("ไม่รู้ ¯\\_(ツ)_/¯".into()), None, None, None));
    for size in BOTH {
        let (mut a, to) = with_vex(size); a.live = "talk"; a.is_typing(true); a.frame(); a.typed("/", false); a.tick(0.02); a.frame(); assert!(a.names_open()); for k in 0..4 { assert!(spot(&a, Act::Call(naming::Whom::Slash(k))).is_some(), "{k} {size:?}"); } a.key("down"); a.typed("/", true); assert_eq!(a.text("talk"), "/shrug ", "return takes the one that is lit"); a.asks(); a.typed("/shrug ไม่รู้", true);
        let c = calls(&a.asks()); assert_eq!(c.iter().find(|c| c.1 == "POST" && c.2.ends_with("/messages")).expect("sent").3["content"], "ไม่รู้ ¯\\\\\\_(ツ)\\_/¯"); assert_eq!(a.house.talk(to).last().unwrap().text, "ไม่รู้ ¯\\_(ツ)_/¯");
        a.typed("/me", true); assert_eq!(a.text("talk"), "/me ", "it wants to know what"); a.house.hands.insert("talk 01a-vex".into(), "[font=gothic]".into()); a.typed("/me โบกมือ", true); assert_eq!(a.last(to).0, format!("{} โบกมือ", a.name(0))); rest(&mut a); assert!(a.spoken().iter().any(|s| s.words.contains(&format!("{} โบกมือ", a.name(0)))));
        a.typed("/etc/hosts", false); a.tick(0.02); assert!(!a.names_open()); a.typed("/etc/hosts", true); assert_eq!(a.house.talk(to).last().unwrap().text, "/etc/hosts", "anything else is what it is");
    }
}
#[test] fn a_look_of_ones_own_is_a_theme_on_the_website_and_back() {
    let o = Own { hue: Some(0xff5fa2), pic: "/media/u/a.jpg".into() }; let look = o.look(); assert_eq!(look, "own ff5fa2 /media/u/a.jpg"); assert_eq!(own::own(&look), Some(o.clone())); for l in ["", "plain", "@me", "2007", "own"] { assert_eq!(own::own(l), None); }
    for size in BOTH {
        let (mut a, to) = with_vex(size); let To::One(i) = to else { panic!() }; a.act(Act::Looks); rest(&mut a); press(&mut a, Act::Own(own::Do::Open(to))); assert_eq!(a.look_of(to), "", "nothing was chosen yet"); let c = calls(&press(&mut a, Act::Own(own::Do::Hue(to, Some(0))))); let c = sent(&c, "PUT", "/api/channels/c-vex/theme"); assert_eq!((&c.3["theme"]["preset"], &c.3["theme"]["palette"]["mine"], &c.3["theme"]["wallpaper"]["image"]), (&json!("own"), &json!("#ff5fa2"), &Value::Null)); a.answer(c.0, 200, r#"{"ok":true}"#); assert_eq!(a.says_in(to), era::hex(HUES[0])); assert!(a.talk_suit(to).is_none());
        // a picture goes up first, and only then it is told
        let asks = press(&mut a, Act::Own(own::Do::Pick(to))); assert!(asks.iter().any(|x| matches!(x, Ask::Pick { most: 1, files: false, .. }))); a.photos_coming(1); a.add_photo("my-7"); let asks = a.asks(); let up = asks.iter().find_map(|x| if let Ask::Upload { id, kind, key, .. } = x { Some((*id, kind.clone(), key.clone())) } else { None }).expect("it goes up"); assert_eq!((up.1.as_str(), up.2.as_str()), ("bg", "my-7")); assert!(!calls(&asks).iter().any(|c| c.2.ends_with("/theme"))); assert!(a.laid.get(&to).is_none(), "it is no message");
        a.answer(up.0, 200, r#"{"upload":{"id":"u1","url":"/media/me/w.jpg"}}"#); let c = calls(&a.asks()); let c = sent(&c, "PUT", "/api/channels/c-vex/theme"); assert_eq!(c.3["theme"]["wallpaper"]["image"], "/media/me/w.jpg"); a.answer(c.0, 200, r#"{"ok":true}"#); assert_eq!(a.house.rooms[i].look, "own ff5fa2 /media/me/w.jpg"); rest(&mut a); assert!(!a.papered);
        // the same from the server, and what a website made
        let theme = c.3["theme"].clone(); assert_eq!(a.look_from(to, &theme).as_deref(), Some("own ff5fa2 /media/me/w.jpg")); assert_eq!(a.look_from(to, &json!({ "preset": "y2k", "palette": { "mine": "#00ff00" }, "wallpaper": { "image": null, "video": "/kit/scenes/nowhere.mp4", "fit": "tile" } })).as_deref(), Some("own 00ff00 ")); assert_eq!(a.look_from(to, &json!({ "preset": "x", "palette": { "mine": "#f5f5f5" }, "wallpaper": { "image": "/kit/bg/stars.gif", "fit": "tile" } })), None);
        let film = format!("scene/{}", WORLDS[1].id); assert_eq!(Own::of_theme(&Own { hue: None, pic: film.clone() }.theme(json!({ "palette": { "mine": "#f5f5f5" }, "wallpaper": {} }))), Own { hue: None, pic: film });
        press(&mut a, Act::Own(own::Do::Bare(to))); press(&mut a, Act::Own(own::Do::Hue(to, None))); assert_eq!(a.look_of(to), "plain"); press(&mut a, Act::Dye(to, 0)); assert!(own::own(a.look_of(to)).is_none());
    }
}
#[test] fn a_picture_that_does_not_go_up_changes_nothing() {
    let (mut a, to) = with_vex(BOTH[1]); a.act(Act::Looks); rest(&mut a); press(&mut a, Act::Own(own::Do::Open(to))); press(&mut a, Act::Own(own::Do::Pick(to))); a.photos_coming(1); a.add_photo("my-7"); let id = a.asks().iter().find_map(|x| if let Ask::Upload { id, .. } = x { Some(*id) } else { None }).expect("up"); assert!(a.look_of(to).contains("my-7")); a.answer(id, 413, "{}"); assert_eq!(a.look_of(to), ""); assert!(!a.house.talk(to).iter().any(|m| m.note));
    // whoever changes their mind in the picker has asked for nothing
    press(&mut a, Act::Own(own::Do::Pick(to))); a.photos_coming(0); a.act(Act::Looks); a.photos_coming(1); a.add_photo("my-8"); assert_eq!(a.look_of(to), ""); assert_eq!(a.laid[&to], ["my-8"]);
}
#[test] fn a_way_of_writing_is_kept_with_the_account() {
    for size in BOTH {
        let (mut a, to) = with_vex(size); let at = Some(to); press(&mut a, Act::Hand(Hand::Open(at))); press(&mut a, Act::Hand(Hand::Look(Some(0)))); assert!(spot(&a, Act::Hand(Hand::Keep)).is_none(), "that one is there anyway"); press(&mut a, Act::Hand(Hand::Look(None))); press(&mut a, Act::Hand(Hand::More)); press(&mut a, Act::Hand(Hand::Face(1))); press(&mut a, Act::Hand(Hand::Move(0))); a.asks(); let way = a.hand(at).to_string(); let c = calls(&press(&mut a, Act::Hand(Hand::Keep))); let c = sent(&c, "PATCH", "/api/me/settings"); let l = &c.3["appTheme"]["textStyle"]["looks"]; assert_eq!((l[0]["tags"][0]["effect"].clone(), l[0]["tags"][1].clone(), l[0]["name"].clone()), (json!("font"), json!({ "effect": "wave" }), json!("แบบที่ 1")), "{size:?}");
        a.answer(c.0, 200, &json!({ "settings": { "appTheme": { "textStyle": { "looks": l, "fonts": ["g:Mali"] } } } }).to_string()); assert_eq!(a.house.ways, [("แบบที่ 1".to_string(), way.clone())]); press(&mut a, Act::Hand(Hand::Look(None))); assert_eq!(a.hand(at), ""); press(&mut a, Act::Hand(Hand::Mine(0))); assert_eq!(a.hand(at), way); let c = calls(&press(&mut a, Act::Hand(Hand::Keep))); let c = sent(&c, "PATCH", "/api/me/settings"); assert_eq!((&c.3["appTheme"]["textStyle"]["looks"], &c.3["appTheme"]["textStyle"]["fonts"]), (&json!([]), &json!(["g:Mali"])), "what the app knows nothing of stays");
    }
}
#[test] fn a_group_has_a_picture() {
    for size in BOTH {
        let (mut a, _) = with_vex(size); let to = group(&mut a, "01a-vex", json!({ "iconUrl": "/media/v/i.png" })); let To::Many(g) = to else { panic!() }; assert_eq!(a.house.groups[g].face, "/media/v/i.png?w=320"); sheet(&mut a, Desk::Called(g)); press(&mut a, Act::Desk(D::Face)); a.photos_coming(1); a.add_photo("my-3#2.0000"); rest(&mut a); assert!(!a.asks().iter().any(|x| matches!(x, Ask::Upload { .. })), "{size:?}: which piece of it is chosen first"); let up = press(&mut a, Act::Desk(D::Use)).iter().find_map(|x| if let Ask::Upload { id, kind, cut, .. } = x { Some((*id, kind.clone(), *cut)) } else { None }).expect("up"); assert_eq!((up.1.as_str(), up.2), ("icon", Some([0.25, 0.0, 0.5, 1.0])));
        a.answer(up.0, 200, r#"{"upload":{"id":"u9","url":"/media/me/n.png"}}"#); let c = calls(&a.asks()); let c = sent(&c, "PATCH", &format!("/api/channels/{G}")); assert_eq!(c.3, json!({ "iconUploadId": "u9" })); a.answer(c.0, 200, &json!({ "channel": { "id": G, "type": "group_dm", "name": "us", "ownerId": "01a-vex", "iconUrl": "/media/me/n.png", "members": [person("01a-vex", "Vex"), person("01a-me", "Me")] } }).to_string()); assert!(a.house.groups[g].face.starts_with("/media/me/n.png")); rest(&mut a);
        let c = calls(&press(&mut a, Act::Desk(D::Bare(g)))); assert_eq!(sent(&c, "PATCH", &format!("/api/channels/{G}")).3, json!({ "iconUploadId": null }));
    }
}
#[test] fn whoever_owns_a_group_takes_somebody_out_of_it() {
    for size in BOTH {
        let (mut a, _) = with_vex(size); let (vex, mai) = (who(&a, "01a-vex"), who(&a, "01a-mai")); let To::Many(g) = group(&mut a, "01a-vex", json!({})) else { panic!() }; let kick = |i| Act::Desk(D::Open(Desk::Sure(Last::Kick(g, i)))); sheet(&mut a, Desk::Folk(g)); assert!(spot(&a, kick(mai)).is_none(), "it is not yours"); a.act(Act::Shut); group(&mut a, "01a-me", json!({}));
        a.act(Act::Desk(D::Open(Desk::More(About::Crowd(g))))); rest(&mut a); press(&mut a, Act::Desk(D::Open(Desk::Folk(g)))); assert!(spot(&a, kick(0)).is_none()); press(&mut a, kick(mai)); assert!(a.spoken().iter().any(|s| s.words.contains("เอา Mai ออก?")), "it is asked first"); let c = calls(&press(&mut a, Act::Desk(D::Send))); let c = sent(&c, "DELETE", &format!("/api/channels/{G}/members/01a-mai")); assert_eq!(a.house.groups[g].who, ["01a-vex"]); a.answer(c.0, 403, r#"{"error":{"code":"not_owner"}}"#); assert_eq!(a.house.groups[g].who.len(), 2, "they are still in it"); let _ = vex;
    }
}
#[test] fn the_arrow_up_changes_what_was_said_last() {
    let (mut a, to) = with_vex(BOTH[0]); a.live = "find"; assert!(!a.mend_last(), "somebody is looked for"); a.live = "talk"; a.is_typing(true); a.frame(); assert!(a.mend_last()); assert_eq!(a.text("talk"), "ไปกินกัน"); a.key("escape"); a.drafts.insert(to, "อะไร".into()); assert!(!a.mend_last(), "something is being written");
}
