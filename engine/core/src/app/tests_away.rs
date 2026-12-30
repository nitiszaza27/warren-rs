//! What somebody put away on their page in the app before this one, the question whether that page is to be in a year, and links from back then.
use super::{first_screen::long, *};
use super::super::{kept::Do, over::Over};

const SIZES: [(f32, f32); 3] = [(1470.0, 849.0), (402.0, 874.0), (360.0, 640.0)];
/// The first screen of somebody whose own page is `mine`, and Vex's is `theirs`; Vex is a friend, and on the page of both.
fn came(size: (f32, f32), mine: Value, theirs: Value) -> App {
    let mut a = mac(); a.resize(size.0, size.1, 2.0, [0.0; 2]); a.clock(MS, 420); a.asks(); a.move_in_as(&long(1)); let c = calls(&a.asks()).into_iter().find(|c| c.2 == "/api/home").expect("asked").0; let (me, vex, bo) = (person(&long(1), "Me"), person(&long(2), "Vex"), person(&long(3), "Bo"));
    let post = |n: usize, by: &Value, t: &str, ago: i64| json!({ "id": long(n), "author": by, "caption": t, "media": [], "likeCount": 0, "commentCount": 0, "likedByMe": false, "createdAt": MS - ago });
    let d = json!({ "me": me, "profile": mine, "settings": {}, "at": MS, "profiles": [{ "user": me, "profile": mine, "top8": [vex], "mutualFriends": [], "counts": { "friends": 2 } }, { "user": vex, "profile": theirs, "top8": [], "mutualFriends": [bo], "counts": { "friends": 2 } }],
        "relationships": [{ "type": "friend", "user": vex }, { "type": "friend", "user": bo }], "channels": [], "stories": [], "suggestions": [], "posts": [post(51, &me, "mine from before", 90_000), post(52, &me, "mine since", 10_000), post(53, &vex, "vex from before", 90_000), post(54, &vex, "vex since", 10_000)] });
    a.answer(c, 200, &d.to_string()); rest(&mut a); a.asks(); a
}
/// What is kept on this machine for whoever is signed in.
fn again(a: &App) -> House { let kept: House = serde_json::from_str(&a.saved()).expect("reads"); *kept.account.expect("signed in") }
fn said(a: &mut App, t: &str) -> bool { a.frame(); a.spoken().iter().any(|s| s.words.contains(t)) }
fn posts(a: &App, i: usize) -> Vec<String> { a.posts_of(i).into_iter().map(|k| a.house.posts[k].text.clone()).collect() }
fn page(away: Value, era: Value) -> Value { json!({ "bio": "by the sea", "songTitle": "old song", "songUrl": "/media/s.m4a", "away": away, "theme": { "era": era, "free": { "v": 1 } } }) }

#[test] fn what_was_put_away_is_on_nobodys_page_and_not_on_ones_own() {
    let shut = json!({ "about": true, "song": true, "top8": true, "posts": MS - 50_000 }); let y = json!({ "id": "2007" });
    for size in SIZES {
        let a = came(size, page(json!(null), y.clone()), page(json!(null), y.clone())); let (vex, bo) = (who(&a, &long(2)), who(&a, &long(3))); assert_eq!((a.house.rooms[0].bio.as_str(), a.song_of(0).is_some(), a.circle(0).contains(&vex), posts(&a, 0).len()), ("by the sea", true, true, 2), "as long as nothing is put away"); assert_eq!((a.circle(vex), posts(&a, vex).len()), (vec![bo], 2));
        let mut a = came(size, page(shut.clone(), y.clone()), page(shut.clone(), y.clone()));
        for i in [0, vex] { let r = &a.house.rooms[i]; assert_eq!((r.bio.as_str(), a.song_of(i).is_none(), a.circle(i).len(), posts(&a, i).len()), ("", true, 0, 1), "{size:?} {i}"); assert!(posts(&a, i)[0].ends_with("since")); assert!(!serde_json::to_string(&r.page).unwrap().contains("old song")); }
        assert!(a.chosen().is_none(), "and the tray says nobody is chosen"); go(&mut a, &long(1)); assert!(!said(&mut a, "by the sea") && !said(&mut a, "old song"));
        // it is kept on this machine too: opened again without a server it is the same
        let kept = again(&a); let i = kept.find(&long(2)).unwrap(); assert!(kept.rooms[0].away.top && kept.rooms[i].away.top);
        // whom one chooses now is there at once
        a.house.rooms[0].era.as_mut().unwrap().friends = Some(vec![long(2)]); assert_eq!((a.circle(0), a.chosen()), (vec![vex], Some(vec![vex])));
    }
}
#[test] fn an_album_that_was_put_away_stands_in_the_list_and_not_on_the_page_until_it_is_saved() {
    let mut a = came(SIZES[1], page(json!(null), json!({ "id": "2007" })), json!({})); let album = |away: bool| { let mut v = json!({ "id": "h1", "userId": long(1), "title": "ทะเล", "coverUrl": "/media/x.jpg", "stories": [{ "id": long(80), "userId": long(1), "kind": "text", "text": "hi", "createdAt": MS - 9_000_000_000i64, "expiresAt": MS - 8_000_000_000i64 }], "createdAt": 1 }); if away { v["away"] = json!(true); } json!({ "highlights": [v] }).to_string() };
    let ask = |a: &mut App| { a.kept.asked.clear(); a.albums_of(0); calls(&a.asks()).into_iter().find(|c| c.2.ends_with("/highlights")).expect("asked").0 }; go(&mut a, &long(1)); let c = ask(&mut a); a.answer(c, 200, &album(false)); rest(&mut a); assert!(a.albums_high(0) > 0.0); let c = ask(&mut a); a.answer(c, 200, &album(true)); rest(&mut a); assert_eq!(a.albums_high(0), 0.0, "not on the page");
    a.act(Act::Kept(Do::Past)); rest(&mut a); let c = calls(&a.asks()); for c in c { a.answer(c.0, 200, if c.2.ends_with("/highlights") { album(true) } else { json!({ "stories": [] }).to_string() }.as_str()); } rest(&mut a); press(&mut a, Act::Kept(Do::Named(0))); assert!(said(&mut a, "คุณซ่อนอัลบั้มนี้ไว้")); let c = calls(&press(&mut a, Act::Kept(Do::Call(0)))); let c = c.iter().find(|c| c.1 == "PATCH").expect("saved, with the name it had"); assert_eq!((c.2.as_str(), &c.3["title"]), ("/api/highlights/h1", &json!("ทะเล"))); assert!(a.albums_high(0) > 0.0);
}
#[test] fn whoever_never_chose_a_year_is_asked_once() {
    for size in SIZES {
        let mut a = came(size, page(json!(null), json!(null)), json!({})); assert!(spot(&a, Act::Later).is_none(), "not before they look at it"); go(&mut a, &long(1)); assert!(said(&mut a, "ลองใส่ปีให้ห้องคุณไหม") && said(&mut a, "แบบเดิมยังอยู่")); for (n, act) in [Act::Later, Act::Dress].into_iter().enumerate() { let p = spot(&a, act).unwrap_or_else(|| panic!("{size:?} {n}")); assert!(p[1] < a.top + a.h); }
        let b = serde_json::to_string(&a.house.rooms[0]).unwrap(); press(&mut a, Act::Later); a.notice = None; rest(&mut a); assert!(spot(&a, Act::Later).is_none()); assert_eq!(serde_json::to_string(&a.house.rooms[0]).unwrap(), b, "nothing is changed by it"); let kept = again(&a); assert!(kept.offered, "and not asked again tomorrow");
        // saying yes shows them the years, and nothing is worn yet
        let mut a = came(size, page(json!(null), json!(null)), json!({})); go(&mut a, &long(1)); let p = spot(&a, Act::Later).expect("asked"); let yes = a.hits.iter().rev().find(|h| h.act == Act::Dress && (h.c[1] - p[1]).abs() < 4.0).map(|h| h.c).expect("beside it"); tap(&mut a, yes[0], yes[1]); assert!(a.dressing() && a.house.offered && a.worn(0).is_none()); assert!(a.hits.iter().any(|h| matches!(h.act, Act::Era(_))));
        // what is on the page ends above the question, and has its room back when it is answered
        let mut a = came(size, page(json!(null), json!(null)), json!({})); go(&mut a, &long(1)); let (p, foot) = (spot(&a, Act::Later).expect("asked"), a.clear().foot + a.top); assert!(foot < p[1] - 60.0, "{size:?}: {foot} and the question at {p:?}"); tap(&mut a, p[0], p[1]); rest(&mut a); assert!(a.clear().foot + a.top > foot + 80.0, "{size:?}");
        // whoever has a year is not asked
        let mut a = came(size, page(json!(null), json!({ "id": "2011" })), json!({})); go(&mut a, &long(1)); assert!(spot(&a, Act::Later).is_none());
    }
}
#[test] fn an_old_link_to_an_album_opens_it() {
    let albums = |id: &str| json!({ "highlights": [{ "id": "other", "title": "x", "stories": [], "createdAt": 1 }, { "id": id, "title": "ทะเล", "coverUrl": null, "stories": [{ "id": long(80), "userId": long(9), "kind": "text", "text": "ถึงแล้ว", "createdAt": MS - 9_000_000_000i64, "expiresAt": MS - 8_000_000_000i64 }], "createdAt": 1 }] }).to_string();
    for path in ["/u/ploy/h/h77", "/app/@ploy/h/h77", "/app/u/Ploy/h/h77?x=1"] { for signed in [true, false] { for there in [true, false] {
        let mut a = if signed { came(SIZES[1], json!({}), json!({})) } else { let mut a = mac(); a.clock(MS, 420); a }; a.asks(); a.go(path); let c = calls(&a.asks()); assert_eq!(c[0].2, "/api/profiles/ploy"); a.answer(c[0].0, 200, &json!({ "user": person(&long(9), "Ploy"), "profile": { "theme": { "era": { "id": "2004" } } } }).to_string()); assert_eq!(a.place, Place::Page(who(&a, &long(9)))); let c: Vec<_> = calls(&a.asks()).into_iter().filter(|c| c.2.ends_with("/highlights")).collect(); assert_eq!(c.len(), 1, "{path} {signed}"); assert!(a.over.is_none());
        a.answer(c[0].0, 200, &albums(if there { "h77" } else { "gone" })); rest(&mut a); assert_eq!(matches!(a.over, Some(Over::Story(_))), there, "{path} {signed}"); assert!(there || a.notice.is_some(), "it is said"); assert!(a.kept.way.is_none());
        // the same once more, when it is all here already
        if there { a.act(Act::Shut); rest(&mut a); a.act(Act::Tab(Place::Feed)); rest(&mut a); a.go(path); if signed { rest(&mut a); assert!(matches!(a.over, Some(Over::Story(_))), "{path}: at once"); } }
    } } }
    // somebody who has gone on meanwhile is not pulled back
    let mut a = came(SIZES[0], json!({}), json!({})); a.go("/@ploy/h/h77"); let c = calls(&a.asks()); a.answer(c[0].0, 200, &json!({ "user": person(&long(9), "Ploy"), "profile": {} }).to_string()); let c = calls(&a.asks()).into_iter().find(|c| c.2.ends_with("/highlights")).unwrap().0; a.act(Act::Tab(Place::Chats)); a.answer(c, 200, &albums("h77")); rest(&mut a); assert!(a.over.is_none() && a.place == Place::Chats && a.kept.way.is_none());
}
#[test] fn an_old_link_to_a_look_has_it_at_hand() {
    for size in SIZES {
        let mut a = came(size, page(json!(null), json!({ "id": "2007" })), json!({})); a.go("/u/ploy/look"); let c = calls(&a.asks()); a.answer(c[0].0, 200, &json!({ "user": person(&long(9), "Ploy"), "profile": { "theme": { "era": { "id": "2004" } } } }).to_string()); rest(&mut a); let i = who(&a, &long(9)); assert_eq!(a.place, Place::Page(i)); assert!(spot(&a, Act::Wear(i)).is_some(), "{size:?}"); assert_eq!(spot(&a, Act::Later).is_some(), !a.wide(), "in a wide window the bar has it");
        if !a.wide() { let mut b = came(size, page(json!(null), json!({ "id": "2007" })), json!({})); b.go("/@ploy"); let c = calls(&b.asks()); b.answer(c[0].0, 200, &json!({ "user": person(&long(9), "Ploy"), "profile": { "theme": { "era": { "id": "2004" } } } }).to_string()); rest(&mut b); assert!(spot(&b, Act::Later).is_none(), "only for whoever came for it"); a.act(Act::Tab(Place::Feed)); rest(&mut a); go(&mut a, &long(9)); assert!(spot(&a, Act::Later).is_none(), "and once"); a.go("/u/ploy/look"); rest(&mut a); }
        press(&mut a, Act::Wear(i)); rest(&mut a); assert!(a.dressing() && a.house.rooms[0].era.as_ref().unwrap().id == "2004", "tried on");
    }
}
#[test] fn what_you_put_away_you_see_in_the_settings_and_bring_back_there() {
    use super::super::{account::Do as D, settings::Set}; let y = json!({ "id": "2007" }); let shut = json!({ "about": true, "song": true, "top8": true, "posts": MS - 50_000, "albums": MS - 50_000, "wall": true, "interests": true });
    let full = |away: Value| json!({ "user": person(&long(1), "Me"), "profile": page(away, y.clone()), "top8": [person(&long(2), "Vex")], "mutualFriends": [], "counts": { "friends": 2 } });
    for size in SIZES {
        // nothing is said to whoever put nothing away
        let mut a = came(size, page(json!(null), y.clone()), json!({})); a.act(Act::Set(Set::Seen)); rest(&mut a); a.settings_are(&json!({ "dmPrivacy": "friends", "postsFor": "everyone", "wallFor": "everyone" })); assert!(!said(&mut a, "ที่ปิดไว้ใน Warren เดิม"));
        let mut a = came(size, page(shut.clone(), y.clone()), json!({})); a.settings_are(&json!({ "dmPrivacy": "friends", "postsFor": "everyone", "wallFor": "everyone" })); a.act(Act::Set(Set::Seen)); rest(&mut a); assert!(said(&mut a, "ที่ปิดไว้ใน Warren เดิม"), "{size:?}"); for t in ["by the sea", "old song", "Vex", "ที่มีมาจนถึง"] { assert!(said(&mut a, t), "{size:?}: {t} is what it is"); }
        for k in 0..6 { assert!(a.hits.iter().any(|h| h.act == Act::Desk(D::Shown(k, true))) || size.1 < 900.0, "{k}"); }
        // what they had nothing in is not listed
        let mut b = came(size, json!({ "bio": null, "songTitle": null, "away": { "about": true, "song": true, "wall": true }, "theme": { "era": y } }), json!({})); b.settings_are(&json!({ "dmPrivacy": "friends", "postsFor": "everyone", "wallFor": "everyone" })); b.act(Act::Set(Set::Seen)); rest(&mut b); assert_eq!((0..6).filter(|k| b.hits.iter().any(|h| h.act == Act::Desk(D::Shown(*k, true)))).collect::<Vec<_>>(), [5], "{size:?}");
        // one comes back, and nothing else with it
        let c = calls(&press_or_act(&mut a, Act::Desk(D::Shown(0, true)))).into_iter().find(|c| c.2 == "/api/me/away").expect("sent"); assert_eq!((c.1.as_str(), &c.3), ("PATCH", &json!({ "about": false }))); assert_eq!(a.house.rooms[0].bio, "", "not before the server has it");
        let mut left = shut.clone(); left.as_object_mut().unwrap().remove("about"); a.answer(c.0, 200, &full(left.clone()).to_string()); rest(&mut a); assert_eq!((a.house.rooms[0].bio.as_str(), a.song_of(0).is_none(), a.circle(0).len(), posts(&a, 0).len()), ("by the sea", true, 0, 1)); assert!(a.mine.yours.is_back(0) && !a.mine.yours.is_back(1));
        // and can go away again; when that does not arrive it is said, and it stands as it is
        let c = calls(&press_or_act(&mut a, Act::Desk(D::Shown(0, false)))).into_iter().find(|c| c.2 == "/api/me/away").expect("sent"); assert_eq!(c.3, json!({ "about": true })); a.answer(c.0, 500, "{}"); assert!(a.notice.is_some() && a.mine.yours.is_back(0));
        // the friends, with nobody chosen since: those of before
        let c = calls(&press_or_act(&mut a, Act::Desk(D::Shown(2, true)))).into_iter().find(|c| c.2 == "/api/me/away").expect("sent"); left.as_object_mut().unwrap().remove("top8"); a.answer(c.0, 200, &full(left).to_string()); let vex = who(&a, &long(2)); assert_eq!(a.circle(0)[0], vex);
    }
}
/// What scrolled out of sight is done as if it had been pressed.
fn press_or_act(a: &mut App, act: Act) -> Vec<Ask> { a.asks(); a.act(act); a.asks() }
#[test] fn your_own_posts_are_on_your_shelf_paler_and_a_shut_guestbook_is_read_by_you_alone() {
    use super::super::{over::Over, shelf::Shelf}; let y = json!({ "id": "2007" }); let shut = json!({ "posts": MS - 50_000, "wall": true });
    let mut a = came(SIZES[1], page(shut.clone(), y.clone()), page(shut, y)); let vex = who(&a, &long(2)); for i in [0, vex] { a.house.rooms[i].book = vec![crate::data::Note { id: long(90), by: long(3), text: "hello there".into(), when: MS - 1000, ..Default::default() }]; }
    assert_eq!((a.book_there(0).count(), a.book(0).count()), (0, 1), "not on the page, as nobody else sees it"); assert!(a.may_sign(0) && !a.may_sign(vex));
    a.lift_up(Over::Shelf(0, Shelf::Words)); rest(&mut a); assert!(said(&mut a, "mine from before") && said(&mut a, "mine since") && said(&mut a, "โพสต์สีจาง")); a.lift_up(Over::Shelf(0, Shelf::Book)); rest(&mut a); assert!(said(&mut a, "hello there") && said(&mut a, "คุณปิดสมุดเยี่ยมไว้"));
    a.lift_up(Over::Shelf(vex, Shelf::Words)); rest(&mut a); assert!(!said(&mut a, "vex from before") && said(&mut a, "vex since") && !said(&mut a, "โพสต์สีจาง")); a.house.rooms[vex].book.clear(); a.lift_up(Over::Shelf(vex, Shelf::Book)); rest(&mut a); assert!(said(&mut a, "เขาปิดสมุดเยี่ยมไว้") && !said(&mut a, "เขียนคนแรกเลย")); assert!(a.hits.iter().all(|h| h.act != Act::Bar("sign")), "and there is no place to write");
}
/// Whoever made their page in the app before this one is seen in what they chose there, everywhere: their film, their letters, their colour.
#[test] fn an_old_page_keeps_its_film_its_letters_and_its_colours() {
    use crate::page::{What, WORLDS}; let mut a = inside(); let vex = who(&a, "01a-vex"); let wear = |a: &mut App, theme: Value| { a.dress_up(&json!({ "user": person("01a-vex", "ian"), "profile": { "bio": "hello", "theme": theme } })); a.house.rooms[vex].page.clone() }; let word = |p: &crate::page::Page| p.things.iter().find_map(|t| if let What::Word { font, .. } = &t.what { Some(font.clone()) } else { None }).expect("a name");
    let p = wear(&mut a, json!({ "accent": "#a8bab4", "link": "#e7efec", "headingFont": "pirata", "free": { "name": {} }, "bg": { "video": "/kit/scenes/pine-fog.mp4" } }));
    let old = p.old.expect("theirs"); assert_eq!((p.world.as_str(), word(&p).as_str()), ("pine-fog", "pirata")); assert!((old.ink[0] - 231.0 / 255.0).abs() < 0.01 && (old.own[1] - 186.0 / 255.0).abs() < 0.01); assert_eq!(a.own_colour(vex), old.own);
    // a drawn street of palms is one too, though nobody is given it; without a film it is the picture of ours that they put up
    let p = wear(&mut a, json!({ "accent": "#2a2a30", "link": "#ffffff", "headingFont": "arial", "bg": { "video": "/kit/scenes/palm-pink.mp4" } })); assert_eq!((p.world.as_str(), word(&p).as_str()), ("palm-pink", "inter-700"));
    let p = wear(&mut a, json!({ "accent": "#ffe600", "link": "#ffe600", "headingFont": "anton", "free": { "v": 1 }, "bg": { "color": "#000000" }, "blocks": [{ "id": "off", "hidden": true, "images": [{ "url": "/kit/scenes/candles.jpg" }] }, { "id": "shot", "images": [{ "url": "/kit/scenes/tokyo-rain.jpg" }] }] })); assert_eq!((p.world.as_str(), word(&p).as_str()), ("tokyo-rain", "anton"));
    // it can be looked at, and their name in a list is in the same
    for w in [390.0, 1440.0] { a.resize(w, 844.0, 2.0, [0.0; 2]); a.show(Place::Page(vex)); rest(&mut a); assert!(!a.frame().is_empty()); a.act(Act::Tab(Place::People)); rest(&mut a); assert!(!a.frame().is_empty()); }
    // whoever chose nothing gets nobody's taste: no film, plain letters, and a colour of their own to be told apart by
    let p = wear(&mut a, json!({ "accent": "#ff2638", "free": null, "bg": { "color": "#000000", "image": null, "video": null } })); assert_eq!((p.world.as_str(), word(&p).as_str()), ("plain", "inter-700")); assert!(crate::page::OWN.contains(&a.own_colour(vex))); for w in [390.0, 1440.0] { a.resize(w, 844.0, 2.0, [0.0; 2]); a.show(Place::Page(vex)); rest(&mut a); assert!(a.frame().iter().all(|s| s.film as usize >= WORLDS.len()) && !a.wants().iter().any(|w| w.1.starts_with("scene/plain")), "no footage, and none is asked for"); }
}
