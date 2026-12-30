//! A face without a photo: what there is to choose from, that it is worn at once and by everybody after that, and that nothing one typed is lost over it.
use super::*;
use super::super::{account::{Desk, Do as Deed}, faces::{self, Do, Kind, all}, net::media, number::Do as Num};

const WINDOWS: [(f32, f32); 4] = [(1440.0, 860.0), (820.0, 700.0), (390.0, 844.0), (320.0, 568.0)];
fn me(w: f32, h: f32, face: &str) -> App { let mut a = inside(); a.is_typing(false); a.resize(w, h, 2.0, [0.0; 2]); a.house.rooms[0].face = media(face, 320, None); rest(&mut a); a.asks(); a }
fn sent(v: &[Ask]) -> Vec<(u32, Value)> { calls(v).into_iter().filter(|c| c.1 == "PATCH" && c.2 == "/api/me/profile").map(|c| (c.0, c.3)).collect() }
fn put(a: &mut App, id: u32, url: &str) { a.answer(id, 200, &json!({ "profile": { "avatarUrl": url } }).to_string()); rest(a); }

#[test] fn every_one_of_them_has_an_address_the_server_knows() {
    let l = all(); assert!(l.looks.len() >= 20 && l.sets.len() >= 7);
    let ok = |f: &str| { let v: Vec<&str> = f.strip_prefix("/face/").expect("an address").split('-').collect(); assert_eq!(v.len(), 3, "{f}"); let has = |l: &[faces::One], id: &str| l.iter().any(|x| x.id == id); assert!(has(&l.sets, v[0]) && v[1].len() == 6 && v[1].bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()) && has(&l.papers, v[2]) || has(&l.looks, v[0]) && has(&l.art, v[1]) && has(&l.inks, v[2]), "{f}"); };
    let mut a = me(390.0, 844.0, "/face/ink-3f9a1c-sky"); a.act(Act::Faces(Do::Open)); for pics in [false, true] { a.act(Act::Faces(Do::Kind(if pics { Kind::Pics } else { Kind::Drawn }))); for k in 0..if pics { l.looks.len() + 1 } else { l.sets.len() } { a.act(Act::Faces(if pics { Do::Look(k) } else { Do::Set(k) })); for n in 0..60 { a.act(Act::Faces(Do::One(n))); ok(a.chosen_face().expect("one")); } } for _ in 0..200 { a.act(Act::Faces(Do::Shuffle)); ok(a.chosen_face().expect("one")); } }
}
#[test] fn it_is_asked_for_in_the_size_it_is_seen_in() {
    for (w, q) in [(96, 160), (160, 160), (320, 320), (640, 480)] { assert_eq!(media("/face/dots-tube-ink", w, None), format!("/face/dots-tube-ink?w={q}")); } assert_eq!(media("/face/dots-tube-ink?w=160", 320, None), "/face/dots-tube-ink?w=160");
}
#[test] fn chosen_worn_and_kept() {
    for (w, h) in WINDOWS {
        let mut a = me(w, h, "/face/ink-3f9a1c-sky"); a.act(Act::Desk(Deed::Open(Desk::Me))); rest(&mut a); a.frame(); a.texts.insert("a-line", "ง่วง".into());
        press(&mut a, Act::Faces(Do::Open)); rest(&mut a); a.frame(); assert!(spot(&a, Act::Faces(Do::Use)).is_none(), "{w}: nothing is chosen yet");
        press(&mut a, Act::Faces(Do::Kind(Kind::Pics))); rest(&mut a); a.frame(); press(&mut a, Act::Faces(Do::One(1))); rest(&mut a); a.frame(); let f = a.chosen_face().expect("one").to_string(); assert_eq!(a.house.rooms[0].face, "/face/ink-3f9a1c-sky?w=320", "{w}: not before it is used");
        let v = press(&mut a, Act::Faces(Do::Use)); let s = sent(&v); assert_eq!(s.len(), 1, "{w}"); assert_eq!(s[0].1["avatarKit"], f); assert_eq!(a.house.rooms[0].face, format!("{f}?w=320"));
        assert!(matches!(a.over, Some(over::Over::Desk(Desk::Me))), "{w}: back where one came from"); assert_eq!(a.text("a-line"), "ง่วง", "{w}: what was typed is there"); put(&mut a, s[0].0, &f); assert_eq!(a.house.rooms[0].face, format!("{f}?w=320"));
    }
}
#[test] fn a_look_and_a_colour_change_the_one_that_is_chosen() {
    let mut a = me(390.0, 844.0, "/face/brush-0a0b0c-sky"); a.act(Act::Faces(Do::Open)); a.act(Act::Faces(Do::Paper(3))); assert_eq!(a.chosen_face(), Some(format!("/face/brush-0a0b0c-{}", all().papers[3].id).as_str()));
    a.act(Act::Faces(Do::Kind(Kind::Pics))); a.act(Act::Faces(Do::One(0))); let l = all(); a.act(Act::Faces(Do::Look(1))); a.act(Act::Faces(Do::Ink(2))); assert_eq!(a.chosen_face(), Some(format!("/face/{}-{}-{}", l.looks[0].id, l.art[0].id, l.inks[2].id).as_str()));
}
#[test] fn pressed_quickly_only_the_last_one_goes() {
    let mut a = me(390.0, 844.0, "/face/ink-3f9a1c-sky"); a.act(Act::Faces(Do::Quick)); let first = sent(&a.asks()); assert_eq!(first.len(), 1); for _ in 0..5 { a.act(Act::Faces(Do::Quick)); } assert!(sent(&a.asks()).is_empty(), "one at a time"); let last = a.house.rooms[0].face.clone();
    put(&mut a, first[0].0, first[0].1["avatarKit"].as_str().unwrap()); assert_eq!(a.house.rooms[0].face, last, "what comes back does not undo what was pressed since"); let next = sent(&a.asks()); assert_eq!(next.len(), 1); assert_eq!(format!("{}?w=320", next[0].1["avatarKit"].as_str().unwrap()), last); put(&mut a, next[0].0, next[0].1["avatarKit"].as_str().unwrap()); assert!(sent(&a.asks()).is_empty());
}
#[test] fn without_a_line_to_the_server_it_is_the_one_before_again() {
    let mut a = me(390.0, 844.0, "/face/ink-3f9a1c-sky"); a.act(Act::Faces(Do::Quick)); let s = sent(&a.asks()); a.answer(s[0].0, 0, ""); assert_eq!(a.house.rooms[0].face, "/face/ink-3f9a1c-sky?w=320"); assert!(a.notice.as_ref().is_some_and(|n| n.0 == "ต่อเน็ตไม่ได้ ลองอีกครั้ง"));
}
#[test] fn it_all_fits_and_can_be_pressed() {
    for (w, h) in WINDOWS { for english in [false, true] { for pics in [false, true] {
        let mut a = me(w, h, "/face/ink-3f9a1c-sky"); if english { a.lang = crate::say::Lang::English; } a.act(Act::Faces(Do::Open)); a.act(Act::Faces(Do::Kind(if pics { Kind::Pics } else { Kind::Drawn }))); if pics { a.act(Act::Faces(Do::Look(1))); } rest(&mut a); a.frame();
        let mut must = vec![Act::Faces(Do::Kind(Kind::Pics)), Act::Faces(Do::Kind(Kind::Drawn)), Act::Faces(Do::One(0)), Act::Faces(if pics { Do::Ink(0) } else { Do::Paper(0) }), Act::Shut]; if h > 480.0 { must.extend([Act::Faces(Do::Shuffle), Act::Desk(Deed::Face), Act::Desk(Deed::Open(Desk::Set(super::super::settings::Set::Ais)))]); }
        for act in must { let k = a.hits.iter().rfind(|k| k.act == act).unwrap_or_else(|| panic!("{w} {english} {pics}: {act:?}")); assert!(k.c[0] - k.half[0] >= -0.5 && k.c[0] + k.half[0] <= w + 0.5 && k.c[1] + k.half[1] <= h + 0.5, "{w} {english}: {act:?} {:?} {:?}", k.c, k.half); }
    } } }
}
#[test] fn whoever_came_in_with_a_number_has_one_beside_the_name() {
    for (w, h) in WINDOWS {
        let mut a = me(w, h, "/face/doodle-aa11bb-rose"); a.mine.guest = true; a.house.rooms[0].name = "แขก 4821".into(); for r in a.house.rooms.iter_mut().skip(1) { (r.bond, r.chat, r.last) = (Bond::None, None, 0); r.talk.clear(); } a.house.groups.clear(); a.chat = None; a.act(Act::Tab(Place::Chats)); a.chat = None; rest(&mut a); a.asks(); let mut v = press(&mut a, Act::Number(Num::Open)); v.extend(a.asks());
        let id = calls(&v).iter().find(|c| c.2 == "/api/rooms").expect("a room").0; a.answer(id, 200, &json!({ "channel": { "id": "0190dddd-0000-7000-8000-000000000001", "type": "group_dm", "ownerId": "01a-me", "members": [person("01a-me", "แขก 4821")], "lastMessageId": null, "lastReadMessageId": null, "code": "483920", "codeUntil": MS + 80_000_000 } }).to_string()); rest(&mut a); a.frame(); a.asks();
        if spot(&a, Act::Number(Num::Me)).is_none() { assert!(h < 600.0, "{w}"); continue; } let was = a.house.rooms[0].face.clone(); let v = press(&mut a, Act::Faces(Do::Quick)); assert_eq!(sent(&v).len(), 1, "{w}"); assert_ne!(a.house.rooms[0].face, was);
        // a photo of one's own is not thrown away by that: the sheet opens
        a.house.rooms[0].face = "/media/u/01a-me/p1.jpg".into(); a.frame(); assert!(spot(&a, Act::Faces(Do::Quick)).is_none(), "{w}"); let v = press(&mut a, Act::Faces(Do::Open)); assert!(sent(&v).is_empty() && a.house.rooms[0].face == "/media/u/01a-me/p1.jpg", "{w}");
    }
}
#[test] fn a_photo_of_ones_own_can_be_worn_in_every_look() {
    for (w, h) in WINDOWS {
        let mut a = me(w, h, "/media/u/01a-me/p1.jpg"); a.act(Act::Faces(Do::Open)); rest(&mut a); a.frame(); assert!(spot(&a, Act::Faces(Do::Kind(Kind::Own))).is_some() && spot(&a, Act::Faces(Do::One(0))).is_some(), "{w}: one's photo is what one begins with");
        press(&mut a, Act::Faces(Do::One(1))); let l = all(); assert_eq!(a.chosen_face(), Some(format!("/face/{}-ink/u/01a-me/p1.jpg", l.looks[0].id).as_str())); a.act(Act::Faces(Do::Ink(2))); assert_eq!(a.chosen_face(), Some(format!("/face/{}-{}/u/01a-me/p1.jpg", l.looks[0].id, l.inks[2].id).as_str()), "{w}: the colour goes with it");
        a.act(Act::Faces(Do::Use)); let s = sent(&a.asks()); assert_eq!(s.len(), 1); assert_eq!((s[0].1["avatarUploadId"].as_str(), s[0].1["avatarLook"].as_str()), (Some("p1"), Some(format!("{}-{}", l.looks[0].id, l.inks[2].id).as_str()))); assert!(s[0].1["avatarKit"].is_null());
        put(&mut a, s[0].0, "/media/u/01a-me/done-worn.webp"); assert!(a.house.rooms[0].face.starts_with("/media/u/01a-me/done-worn.webp"), "{w}: what the server made of it");
        // and it is the photo that is looked at the next time, not what was made of it
        a.act(Act::Faces(Do::Open)); rest(&mut a); a.frame(); a.act(Act::Faces(Do::One(0))); assert_eq!(a.chosen_face(), Some("/media/u/01a-me/p1.jpg")); a.act(Act::Faces(Do::Use)); let s = sent(&a.asks()); assert_eq!(s[0].1["avatarUploadId"], "p1"); assert!(s[0].1["avatarLook"].is_null());
    }
}
#[test] fn what_has_a_look_already_is_not_given_another() {
    for f in ["/media/u/01a-me/done-worn.webp", "/media/u/01a-me/moves.gif"] { let mut a = me(390., 780., f); a.act(Act::Faces(Do::Open)); rest(&mut a); a.frame(); assert!(spot(&a, Act::Faces(Do::Kind(Kind::Own))).is_none() && spot(&a, Act::Faces(Do::Kind(Kind::Pics))).is_some(), "{f}"); }
}
#[test] fn a_page_nobody_dressed_shows_the_new_one_too() {
    let on = |a: &App, i: usize| -> Vec<String> { a.house.rooms[i].page.things.iter().filter_map(|t| match &t.what { crate::page::What::Photo { key, .. } => Some(key.clone()), _ => None }).collect() };
    let p = |f: &str| json!({ "displayName": "Me", "avatarUrl": f, "theme": {} });
    let mut a = me(390.0, 844.0, "/face/ink-3f9a1c-sky"); a.plain_page(0, &p("/face/ink-3f9a1c-sky")); assert_eq!(on(&a, 0), ["/face/ink-3f9a1c-sky?w=480"]);
    // chosen here
    a.act(Act::Faces(Do::Quick)); let s = sent(&a.asks()); let f = s[0].1["avatarKit"].as_str().expect("one").to_string(); assert_eq!(on(&a, 0), [format!("{f}?w=480")]); a.answer(s[0].0, 200, &json!({ "profile": p(&f) }).to_string()); assert_eq!(on(&a, 0), [format!("{f}?w=480")]);
    // changed on another machine of theirs
    let mut u = person("01a-me", "Me"); u["avatarUrl"] = json!("/face/screen-moon-ink"); a.socket(true); say(&mut a, "USER_UPDATE", u); assert_eq!(on(&a, 0), ["/face/screen-moon-ink?w=480"]);
    // the first one somebody ever has
    let mut a = me(390.0, 844.0, ""); a.plain_page(0, &p("")); assert!(on(&a, 0).is_empty()); a.act(Act::Faces(Do::Quick)); let s = sent(&a.asks()); let f = s[0].1["avatarKit"].as_str().expect("one").to_string(); a.answer(s[0].0, 200, &json!({ "profile": p(&f) }).to_string()); assert_eq!(on(&a, 0), [format!("{f}?w=480")]);
}
