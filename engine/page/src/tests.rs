use super::*;
use serde_json::to_value;

fn doc() -> Page { serde_json::from_value(json!({ "id": "2007", "words": { "title": "hello" }, "photos": {}, "hue": 0.0 })).expect("reads") }
fn ops(p: &Page, v: Value) -> Edited { edit_json(&p.json(), &v.to_string()) }
fn all_done(p: &Page, v: Value) -> Page { let e = ops(p, v); assert_eq!(e.wrong, [], "nothing refused"); e.doc }

#[test] fn an_old_page_comes_back_as_it_was_sent() {
    for t in [r#"{"id":"2007","words":{"title":"สวัสดี","bye":"x"},"photos":{"me":"/media/u/a.jpg","big":"era/bffs.jpg","pet":"fringe"},"hue":0.4000000059604645,"from":"kittie"}"#, r#"{"id":"1998"}"#, r#"{ "id": "2014", "words": {}, "photos": {}, "hue": 0, "someday": [1, {"a": null}] }"#] { let (o, w) = check(t, ""); assert_eq!((o.as_str(), w), (t, vec![])); }
    let p = Page::read(&json!({ "id": "2007", "later": 5, "things": [{ "id": "t1", "kind": "sticker", "of": "bow", "x": 1, "y": 2, "w": 90, "glow": true }] }), false).0; let v = to_value(&p).expect("writes"); assert_eq!((&v["later"], &v["things"][0]["glow"]), (&json!(5), &json!(true)), "what is not known is kept"); assert_eq!(serde_json::from_value::<Page>(v).expect("reads"), p);
}
#[test] fn what_is_wrong_is_mended_and_told() {
    let bad = json!({ "id": "2006", "hue": 99, "words": { "title": 5, "about": "a\u{202e}b\u{0}" }, "photos": { "me": "https://evil.example/x.png", "big": "/media/../x", "pet": "my-1" }, "moved": { "photo": { "s": 100, "x": "left" } }, "links": [{ "title": "x", "url": "javascript:alert(1)" }, { "url": "https://ok.example" }],
        "things": [{ "kind": "sticker", "of": "bow" }, { "kind": "sticker", "of": "nothing" }, { "kind": "photo" }, { "kind": "words", "text": " " }, { "kind": "link", "url": "ftp://x.y" }, { "kind": "words", "text": "hey", "ink": "red", "face": "arial", "of": "gold" }, 7], "song": { "title": "x", "url": "file:///etc/passwd" } });
    let (o, w) = check(&bad.to_string(), ""); let p: Page = serde_json::from_str(&o).expect("a page"); assert_eq!((p.id.as_str(), p.shown().id.as_str()), ("2006", "2007"), "a year that is not known stays, and the nearest is shown"); assert_eq!(p.words["about"], "ab"); assert!(p.photos.is_empty()); assert_eq!(p.moved["photo"].s, 4.0); assert_eq!(p.links.len(), 1); assert_eq!((p.things.len(), p.shown().things.len()), (3, 2)); assert_ne!(p.things[0].id, p.things[1].id); assert_eq!(p.song.as_ref().map(|s| s.url.as_str()), Some(""));
    for at in ["id", "hue", "words.title", "words.about", "photos.me", "photos.big", "photos.pet", "moved.photo.s", "moved.photo.x", "links.0", "things.0.id", "things.1.of", "things.2", "things.3", "things.4.url", "things.4", "things.5.ink", "things.5.face", "things.5.of", "things.6", "song.url"] { assert!(w.iter().any(|x| x.at == at), "{at} is told: {w:?}"); }
    let how = |at: &str| w.iter().find(|w| w.at == at).map(|w| w.how); assert_eq!((how("id"), how("things.1.of"), how("hue"), how("words.about"), how("photos.me"), how("things.2")), (Some(How::Unknown), Some(How::Unknown), Some(How::Mended), Some(How::Mended), Some(How::Dropped), Some(How::Dropped)));
    let (again, w) = check(&o, ""); assert_eq!(again, o, "mended once is enough"); assert!(w.iter().all(|w| w.how == How::Unknown), "{w:?}");
}
#[test] fn addresses() {
    for u in ["https://tiktok.com/@a", "http://a.b?x=1", "HTTPS://A.B/ก", "http://localhost:5170/x"] { assert!(web(u), "{u}"); }
    for u in ["", "tiktok.com", "javascript:alert(1)", "https://", "https:///x", "https://a", "https://a b.c", "https://good.com@evil.com/", "https://a.b/\"onload", "//a.b", "data:text/html,x", "ht", "ก"] { assert!(!web(u), "{u}"); }
    for u in ["/media/u/a.jpg?w=960#1.3", "era/bow.png", "fringe"] { assert!(picture(u, false), "{u}"); } for u in ["/media/", "/media/a/../b", "/media//x.y/z", "https://a.b/c.png", "era/../x", "etc/passwd", "", "my-1"] { assert!(!picture(u, false), "{u}"); } assert!(picture("my-1", true));
}
#[test] fn words_photos_and_years() {
    let p = all_done(&doc(), json!([{ "do": "say", "slot": "title", "text": "xX bua Xx" }, { "do": "hang", "slot": "me", "photo": "/media/a/b.jpg" }, { "do": "tint", "hue": 1.2 }, { "do": "move", "part": "photo", "x": 30 }]));
    assert_eq!((p.words["title"].as_str(), p.photos["me"].as_str(), p.hue, p.v, p.moved["photo"].x), ("xX bua Xx", "/media/a/b.jpg", 1.2, 2, 30.0));
    let q = all_done(&p, json!([{ "do": "wear", "id": "1998", "from": "raven" }])); assert_eq!((q.id.as_str(), q.from.as_str(), q.words["title"].as_str()), ("1998", "raven", "xX bua Xx")); assert!(q.moved.is_empty(), "another year is laid out another way"); assert_eq!(all_done(&q, json!([{ "do": "wear", "id": "2007" }])).moved, p.moved, "and this one is as it was left");
    let p = all_done(&p, json!([{ "do": "say", "slot": "title" }, { "do": "hang", "slot": "me", "photo": null }, { "do": "move", "part": "photo", "x": 0 }])); assert!(p.words.is_empty() && p.photos.is_empty() && p.moved.is_empty());
    let e = ops(&doc(), json!([{ "do": "say", "slot": "headline", "text": "x" }, { "do": "say", "slot": "@name", "text": "x" }, { "do": "say", "slot": "poem", "text": "for later" }, { "do": "hang", "slot": "me", "photo": "https://a.b/c.jpg" }, { "do": "wear", "id": "1987" }, { "do": "fly" }, 3, { "do": "say", "slot": "title", "text": "ก".repeat(601) }, { "do": "say", "slot": "mood", "text": "much too long for the little place beside Mood, and longer still, as long as somebody has a lot to say about how the day went and how the night will go" }]));
    assert_eq!(e.wrong.iter().map(|w| w.op).collect::<Vec<_>>(), [0, 1, 3, 4, 5, 6, 7]); assert!(e.wrong[0].why.contains("title, quote"), "{}", e.wrong[0].why); assert!(e.done[1].did.contains("cut off"), "{:?}", e.done);
    assert!(ops(&Page::default(), json!({ "do": "say", "slot": "title", "text": "x" })).wrong[0].why.contains("wears no year"));
}
#[test] fn things_are_added_changed_and_taken_away() {
    let e = ops(&doc(), json!([{ "do": "add", "thing": { "kind": "sticker", "of": "bow", "on": "photo" } }, { "do": "add", "kind": "sticker", "of": "rose", "on": "photo" }, { "do": "add", "thing": { "kind": "words", "text": "BFF", "face": "marker", "of": "glitter", "x": 1100, "y": 300 } }, { "do": "add", "thing": { "kind": "link", "text": "tiktok", "url": "https://tiktok.com/@a" } }, { "do": "add", "thing": { "kind": "sticker", "of": "dragon" } }, { "do": "add", "thing": { "kind": "sticker", "of": "bow", "on": "poem" } }]));
    assert_eq!(e.done.iter().filter_map(|d| d.thing.clone()).collect::<Vec<_>>(), ["t1", "t2", "t3", "t4"]); assert_eq!(e.wrong.len(), 2); let p = e.doc; assert_eq!(p.links, [Link { title: "tiktok".into(), url: "https://tiktok.com/@a".into(), ..Link::default() }]);
    let (a, b) = (p.thing("t1").expect("bow"), p.thing("t2").expect("rose")); assert!((a.x, a.y) != (b.x, b.y) && a.x.abs() > 40.0, "each its own corner: {a:?} {b:?}"); assert_eq!(p.thing("t3").map(|t| t.on.as_str()), Some(""));
    let p = all_done(&p, json!([{ "do": "move", "thing": "t1", "x": 5, "s": 2, "r": 0.1 }, { "do": "front", "thing": "t1" }, { "do": "behind", "thing": "t2" }, { "do": "change", "thing": "t3", "text": "BFFz", "of": null }, { "do": "change", "thing": "t4", "url": "https://tiktok.com/@b" }])); let a = p.thing("t1").expect("bow"); assert_eq!((a.x, a.w, a.r), (5.0, 220.0, 0.1)); assert!(a.z > 0 && p.thing("t2").is_some_and(|t| t.z < 0)); assert_eq!(p.thing("t3").map(|t| (t.text.as_str(), t.of.as_str())), Some(("BFFz", ""))); assert_eq!(p.links[0].url, "https://tiktok.com/@b");
    let p = all_done(&p, json!([{ "do": "remove", "thing": "t4" }])); assert!(p.links.is_empty() && p.things.len() == 3); let e = ops(&p, json!([{ "do": "change", "thing": "t3", "ink": "pink" }, { "do": "remove", "thing": "t9" }])); assert_eq!((e.wrong.len(), &e.doc), (2, &p), "refused, it is as it was");
}
#[test] fn links_have_an_order_and_a_song_has_a_name() {
    let p = all_done(&doc(), json!([{ "do": "link", "title": "a", "url": "https://a.com" }, { "do": "link", "url": "https://www.b.com/x" }, { "do": "link", "title": "c", "url": "https://c.com" }, { "do": "order", "links": ["c", 1] }])); assert_eq!(p.links.iter().map(|l| l.title.as_str()).collect::<Vec<_>>(), ["c", "b.com", "a"]);
    let p = all_done(&p, json!([{ "do": "unlink", "url": "https://c.com" }, { "do": "song", "title": "คืนนี้", "by": "me", "url": "/media/a.m4a" }])); assert_eq!((p.links.len(), p.song.as_ref().map(|s| s.title.as_str())), (2, Some("คืนนี้"))); assert!(all_done(&p, json!([{ "do": "song", "song": null }])).song.is_none()); assert_eq!(ops(&p, json!([{ "do": "song", "title": "x", "url": "file:///x" }])).wrong.len(), 1);
}
#[test] fn limits_hold() {
    let mut p = doc(); for _ in 0..THINGS { p = all_done(&p, json!([{ "do": "add", "thing": { "kind": "sticker", "of": "bow" } }])); } assert!(ops(&p, json!([{ "do": "add", "thing": { "kind": "sticker", "of": "bow" } }])).wrong[0].why.contains("60")); let ids: std::collections::HashSet<_> = p.things.iter().map(|t| &t.id).collect(); assert_eq!(ids.len(), THINGS);
    let long = "ก".repeat(LETTERS); let mut words = Map::new(); for n in 0..60 { words.insert(format!("s{n}"), json!(long)); } let (o, w) = check(&json!({ "id": "2007", "words": words }).to_string(), ""); assert!(o.len() <= BYTES && !w.is_empty()); let full: Page = serde_json::from_str(&o).expect("reads"); assert!(ops(&full, json!([{ "do": "say", "slot": "about", "text": long }])).wrong[0].why.contains("64 KB")); assert_eq!(ops(&full, json!([{ "do": "say", "slot": "s1" }, { "do": "tint", "hue": 0 }])).done.len(), 1);
}
#[test] fn a_path_is_what_it_says() {
    for u in ["/media/u/a.jpg", "/media/u/01a-b/x_1.png", "/media/u/a.b/..c.jpg", "/media/u/a.jpg?w=960", "/media/u/a.gif?w=960&still=1", "/media/u/a.jpg?w=960#1.3333", "/media/u/a.jpg#0.75"] { assert!(media(u), "{u}"); }
    for u in ["/media/%2e%2e/x", "/media/%2E%2E%2Fx", "/media/a%2fb", "/media/a%", "/media/..\\x", "/media/a\\b", "/media/", "/media//x", "/media/a//b", "/media/a/", "/media/./x", "/media/../x", "/media/a/..", "/media/a/...", "/media/a?w=", "/media/a?w=9x", "/media/a?x=1", "/media/a?w=9&x=1", "/media/a?w=1/../../x", "/media/a#x", "/media/a#1.5#2", "/media/a?w=1?w=2", "/media/a#nan", "/media/a#", "/media/ก", "/media", "/Media/a", "//media/a"] { assert!(!media(u), "{u}"); assert!(!picture(u, true), "{u}"); assert_eq!(ops(&doc(), json!([{ "do": "hang", "slot": "me", "photo": u }])).done.len(), 0, "{u}"); }
}
#[test] fn no_page_is_lost_for_being_large() {
    // three bytes a letter, filled until not even ten more fit
    let mut p = doc(); p.words.insert("title".into(), "บัว".into()); let mut n = 0; while p.json().len() + 1860 < BYTES { p.words.insert(format!("s{n}"), "ก".repeat(LETTERS)); n += 1; } let left = (BYTES - 60 - p.json().len()) / 3; p.words.insert("zz".into(), "ก".repeat(left)); assert!((BYTES - 80..=BYTES).contains(&p.json().len()), "{}", p.json().len());
    assert_eq!(check(&p.json(), ""), (p.json(), vec![])); let long = "ข".repeat(300);
    for big in [json!({ "do": "say", "slot": "about", "text": long }), json!({ "do": "add", "thing": { "kind": "words", "text": long } }), json!({ "do": "link", "title": "ข".repeat(80), "url": "https://a.com" }), json!({ "do": "song", "title": "ข".repeat(100) })] {
        let e = ops(&p, json!([big])); assert_eq!((e.done.len(), e.wrong.len()), (0, 1)); assert!(e.wrong[0].why.contains("64 KB"), "{}", e.wrong[0].why); assert_eq!(e.doc, p, "it is as it was"); let t: Value = serde_json::from_str(&edit_text(&p.json(), &json!([big]).to_string())).expect("reads"); assert_eq!(t["doc"], to_value(&p).expect("a page"));
        // the others still count, and what comes out is a page that `check` takes as it is
        let e = ops(&p, json!([{ "do": "say", "slot": "title", "text": "บี" }, big, { "do": "tint", "hue": 1 }])); assert_eq!((e.done.iter().map(|d| d.op).collect::<Vec<_>>(), e.wrong[0].op), (vec![0, 2], 1)); assert_eq!((e.doc.words["title"].as_str(), e.doc.words["s0"].chars().count(), e.doc.hue), ("บี", LETTERS, 1.0)); assert_eq!(check(&e.doc.json(), ""), (e.doc.json(), vec![]));
    }
    // one that is too large already is mended, never emptied: the year's own words are the last to go
    for (many, letters) in [(40, 600), (190, 600), (300, 600), (60, 40_000)] {
        let mut w = Map::new(); w.insert("title".into(), json!("บัว")); w.insert("about".into(), json!("เรื่องของเรา")); for n in 0..many { w.insert(format!("s{n}"), json!("ก".repeat(letters))); } let t = json!({ "id": "2007", "words": w, "photos": { "me": "/media/a.jpg" }, "things": [{ "id": "t1", "kind": "words", "text": "อยู่", "x": 1, "y": 1, "w": 50 }] }).to_string();
        let (o, wrong) = check(&t, ""); assert!(t.len() > BYTES && o.len() <= BYTES && o.len() > BYTES - 2000 && !wrong.is_empty() && wrong.iter().all(|w| !w.at.is_empty()), "{} to {}", t.len(), o.len()); let p: Page = serde_json::from_str(&o).expect("reads"); assert_eq!((p.words["title"].as_str(), p.words["about"].as_str(), p.photos.len(), p.things.len()), ("บัว", "เรื่องของเรา", 1, 1));
        let e = edit_json(&t, r#"[{"do":"tint","hue":1}]"#); assert_eq!((e.doc.words["title"].as_str(), e.doc.things.len(), e.done.len()), ("บัว", 1, 1));
    }
    // what is no page is said to be none, and nothing is done to it
    for t in ["{", "[]", "5", "\"x\""] { assert_eq!(check(t, "").1[0].at, ""); let e = edit_json(t, r#"[{"do":"wear","id":"1998"}]"#); assert_eq!((e.done.len(), e.wrong.len()), (0, 1), "{t}"); } for t in ["", "null"] { assert_eq!(edit_json(t, r#"[{"do":"wear","id":"1998"}]"#).doc.id, "1998"); }
    let odd = r#"{ "id":"2007" , "words": {"title":"a"},"photos":{},"hue":0,"later":1 }"#; assert!(edit_text(odd, r#"[{"do":"dance"}]"#).starts_with(&format!("{{\"doc\":{odd},")));
}
#[test] fn an_operation_reads_as_it_is_written() {
    let w = |t: &str| Which::Thing(t.into()); for op in [Op::Wear { id: "2007".into(), from: Some("k".into()) }, Op::Say { slot: "a".into(), text: None }, Op::Say { slot: "a".into(), text: Some(String::new()) }, Op::Hang { slot: "a".into(), photo: Some("fringe".into()) }, Op::Move { what: Which::Part("photo".into()), x: Some(1.5), y: None, s: Some(2.0), r: None, w: None, on: None }, Op::Move { what: w("t1"), x: None, y: Some(-3.0), s: None, r: Some(0.25), w: Some(80.0), on: Some("photo".into()) }, Op::Hide { part: "a".into() }, Op::Show { part: "a".into() }, Op::Front { what: w("t1") }, Op::Behind { what: Which::Part("a".into()) }, Op::Remove { thing: "t1".into() }, Op::Link { title: "a".into(), url: "b".into() }, Op::Unlink { url: "b".into() }, Op::Order { links: vec![json!(1)] }, Op::Song { song: None }, Op::Song { song: Some(Song { title: "a".into(), ..Song::default() }) }, Op::Tint { hue: 0.5 }, Op::Change { thing: "t1".into(), to: json!({ "text": "x" }).as_object().cloned().expect("an object") }, Op::add(&Thing { kind: Kind::Words, text: "x".into(), ..Thing::default() })] { assert_eq!(Op::read(&op.json()), Ok(op.clone()), "{}", op.json()); }
}
#[test] fn a_thing_keeps_its_corner_wherever_the_part_is() {
    let y = year("2007").expect("a year"); let wide = y.part("photo").expect("photo").at; let small = [20.0, 300.0, 84.0, 84.0]; let t = Thing { kind: Kind::Sticker, of: "bow".into(), on: "photo".into(), x: wide[2] / 2.0, y: -wide[3] / 2.0, w: 100.0, ..Thing::default() }; let (_, from, _) = home("2007", &t).expect("a home");
    let still = Way::of(&Moved::default(), wide, small); assert!(still.at([5.0, 5.0]) == [5.0, 5.0]); assert_eq!(place(&t, from, wide, small, &still, 390.0).0, [104.0, 300.0], "the same corner on a phone");
    for (m, here) in [(Moved { x: 40.0, y: -20.0, s: 1.5, r: 0.3, ..Moved::default() }, wide), (Moved { x: 40.0, y: -20.0, s: 0.7, r: -2.0, ..Moved::default() }, small)] { let way = Way::of(&m, wide, here); let (at, w, r) = place(&t, from, wide, here, &way, 9999.0); let (b, bw, br) = unplace(at, w, r, wide, here, &way); assert!((b[0] - from[0]).abs() < 0.01 && (b[1] - from[1]).abs() < 0.01 && (bw - t.w).abs() < 0.01 && br.abs() < 0.0001, "there and back: {b:?} {bw} {br}"); }
    let a = Way::of(&Moved { x: 10.0, s: 2.0, r: 0.5, ..Moved::default() }, wide, wide); let b = Way::of(&Moved { y: 7.0, s: 0.5, r: 1.0, ..Moved::default() }, small, small); let p = [33.0, 44.0]; let (one, two) = (b.at(a.at(p)), a.then(&b).at(p)); assert!((one[0] - two[0]).abs() < 0.001 && (one[1] - two[1]).abs() < 0.001);
    assert_eq!(home("1998", &Thing { on: "glitter".into(), x: 900.0, ..t.clone() }).map(|h| h.0), Some("photo"), "a year without that part"); assert_eq!(home("2007", &Thing { on: String::new(), x: wide[0] + 3.0, y: wide[1] + 3.0, ..t }).map(|h| (h.0, h.2)), Some(("photo", false)));
}
#[test] fn every_year_can_be_dressed_by_somebody_who_never_saw_it() {
    for y in years() { for p in ["headline", "photo", "about", "song", "friends", "guestbook"] { assert!(y.part(p).is_some() || (matches!(y.id, "2009" | "2011") && p == "song"), "{} has {p}", y.id); } assert!(y.words.iter().all(|w| w.what.len() > 3 && w.fits > 0 && y.part(w.part).is_some())); assert!(y.photo("me").is_some());
        let mut p = Page { id: y.id.into(), ..Page::default() }; for w in &y.words { p = all_done(&p, json!([{ "do": "say", "slot": w.id, "text": "hi" }])); } for q in &y.parts { p = all_done(&p, json!([{ "do": "move", "part": q.id, "r": 0.1 }, { "do": "hide", "part": q.id }, { "do": "show", "part": q.id }])); } let t = tell(&p); assert!(t.contains(y.name) && t.contains("turned 6 degrees") && !t.contains("not written yet"), "{t}"); }
    for s in stickers() { assert!(s.w > 10.0 && s.h > 10.0 && s.what.len() > 3); assert!(ops(&doc(), json!([{ "do": "add", "thing": { "kind": "sticker", "of": s.id } }])).wrong.is_empty()); } assert_eq!(years_json("2007")["years"].as_array().map(Vec::len), Some(1)); assert_eq!(years_json("")["years"].as_array().map(Vec::len), Some(years().len()));
}

/// Pages and operations with pieces torn out, swapped and repeated: something always comes back, it is always a page, and it is always right the second time.
#[test] fn nothing_that_is_sent_breaks_it() {
    let mut seed = 7u64; let mut roll = move |n: usize| { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; (seed % n.max(1) as u64) as usize };
    let good = json!({ "v": 2, "id": "2007", "hue": 0.4, "words": { "title": "ก็ <b>" }, "photos": { "me": "/media/a.jpg" }, "moved": { "photo": { "x": 12, "y": -40, "s": 1.2, "r": 0.05, "off": false } }, "things": [{ "id": "t1", "kind": "sticker", "of": "bow", "on": "photo", "x": 3, "y": 4, "w": 100 }, { "id": "t2", "kind": "words", "text": "ab", "x": 1, "y": 1, "w": 50 }], "links": [{ "title": "a", "url": "https://a.com" }], "song": { "title": "s", "url": "/media/s.m4a" } });
    let list = json!([{ "do": "say", "slot": "title", "text": "x" }, { "do": "move", "part": "photo", "x": 3 }, { "do": "move", "thing": "t1", "s": 2 }, { "do": "add", "thing": { "kind": "words", "text": "x" } }, { "do": "change", "thing": "t2", "w": 90 }, { "do": "order", "links": [0] }, { "do": "wear", "id": "1998" }, { "do": "song", "title": "z" }, { "do": "remove", "thing": "t1" }, { "do": "front", "part": "about" }]);
    fn spoil(v: &mut Value, roll: &mut impl FnMut(usize) -> usize) {
        let odd = |roll: &mut dyn FnMut(usize) -> usize| match roll(14) { 0 => Value::Null, 1 => json!(1e308), 2 => json!(-1e39), 3 => json!("\u{0}\u{202e}"), 4 => json!([]), 5 => json!({}), 6 => json!(true), 7 => json!("ก".repeat(700)), 8 => json!(-0.0), 9 => json!(u64::MAX), 10 => json!("photo"), 11 => json!({ "x": { "x": [] } }), 12 => json!("t1"), _ => json!("") };
        match v { Value::Object(m) if !m.is_empty() && roll(4) > 0 => { let k = m.keys().nth(roll(m.len())).cloned().unwrap_or_default(); if roll(8) == 0 { m.remove(&k); } else if roll(8) == 0 { let x = odd(roll); m.insert("ก".repeat(roll(60)), x); } else if let Some(x) = m.get_mut(&k) { spoil(x, roll); } } Value::Array(l) if !l.is_empty() && roll(4) > 0 => { let n = roll(l.len()); if roll(8) == 0 { let x = l[n].clone(); for _ in 0..roll(90) { l.push(x.clone()); } } else { spoil(&mut l[n], roll); } } _ => *v = odd(roll) }
    }
    for n in 0..4000 {
        let (mut d, mut o) = (good.clone(), list.clone()); for _ in 0..roll(4) { spoil(&mut d, &mut roll); } for _ in 0..roll(5) { spoil(&mut o, &mut roll); }
        let (mut a, mut b) = (d.to_string(), o.to_string()); if n % 5 == 0 { let cut = |t: &mut String, at: usize| { let at = (0..=at.min(t.len())).rev().find(|i| t.is_char_boundary(*i)).unwrap_or(0); t.truncate(at); }; let (i, j) = (roll(a.len()), roll(b.len())); cut(&mut a, i); cut(&mut b, j); } if n % 3 == 0 { a = a.replacen("<b>", "\\ud83d", 1); b = b.replacen("\"x\"", "\"\\udc00x\"", 1); }
        let (mended, _) = check(&a, ""); let (again, wrong) = check(&mended, ""); assert_eq!(again, mended, "{a}"); assert!(wrong.iter().all(|w| w.how == How::Unknown), "{wrong:?}"); let p: Page = serde_json::from_str(&mended).expect("a page"); let s = p.shown(); assert!(s.id.is_empty() || year(&s.id).is_some()); assert!(s.things.len() <= THINGS && s.things.iter().all(|t| t.kind != Kind::Newer && t.w <= WIDTH.1 && t.x.abs() <= FAR.1)); assert!(s.moved.values().all(|m| m.s <= SCALE.1)); let e = edit_json(&a, &b); assert!(e.done.len() + e.wrong.len() <= 300); let out = e.doc.json(); assert!(out.len() <= BYTES || out.len() <= a.len() + 200, "{} from {}", out.len(), a.len()); let _ = tell(&e.doc); let _: Page = serde_json::from_str(&out).expect("a page");
    }
}

// ---- pages from newer apps, names, and half letters: what an outside reader broke on 23 December
/// A page as a newer app may write it, with something on every level that is not known here.
fn newer() -> Value { json!({
    "v": 3, "id": "2007", "words": { "title": "t" }, "photos": {}, "hue": 0.4, "mood3d": { "a": [1, 2] }, "moved": { "photo": { "x": 5, "y": 6, "flip": true } },
    "things": [{ "id": "t1", "kind": "words", "text": "hi", "x": 1, "y": 2, "w": 100, "glow": "blue", "on": "photo" }, { "id": "t2", "kind": "video", "video": "/media/u/v.mp4", "x": 1, "y": 1, "w": 9000, "loop": { "n": 3 } }, { "id": "t3", "kind": "sticker", "of": "disco-ball", "x": 1, "y": 1, "w": 90 }, { "id": "t4", "kind": "words", "face": "wingdings-3d", "text": "x", "x": 1, "y": 1, "w": 90 }],
    "links": [{ "title": "tiktok", "url": "https://tiktok.com/@me", "icon": "heart", "pinned": true }], "song": { "title": "s", "by": "b", "url": "https://example.com/a.mp3", "start": 42, "lyrics": "la la" }, "before": { "2001": { "photo": { "x": 1, "flip": true } }, "2031": { "robot": { "y": 9 } } }
}) }
/// 0.4 is not the same number after it was an f32.
fn near(a: &Value, b: &Value) -> bool { match (a, b) { (Value::Number(a), Value::Number(b)) => (a.as_f64().unwrap_or(0.0) - b.as_f64().unwrap_or(1.0)).abs() < 1e-3, (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| near(a, b)), (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| near(v, w))), _ => a == b } }
fn at_the_server(doc: &Value, list: Value) -> (Value, Vec<Refused>) { let e: Value = serde_json::from_str(&edit_text(&doc.to_string(), &list.to_string())).expect("an answer"); (e["doc"].clone(), edit_json(&doc.to_string(), &list.to_string()).wrong) }

#[test] fn a_page_from_a_newer_app_keeps_what_it_has() {
    let was = newer(); let (o, w) = check(&was.to_string(), ""); assert_eq!(serde_json::from_str::<Value>(&o).expect("reads"), was, "as it was sent"); assert!(w.iter().all(|w| w.how == How::Unknown) && ["things.1.kind", "things.2.of", "things.3.face"].iter().all(|at| w.iter().any(|w| w.at == *at)), "{w:?}");
    // one small change, and nothing else is another way
    let (now, wrong) = at_the_server(&was, json!([{ "do": "tint", "hue": 1 }])); assert_eq!(wrong, []); let mut want = was.clone(); want["hue"] = json!(1); assert!(near(&now, &want), "{now}\n{want}");
    // every kind of change leaves what is not known beside it
    let (now, wrong) = at_the_server(&was, json!([{ "do": "move", "part": "photo", "x": 0, "y": 0 }, { "do": "move", "thing": "t1", "x": 9 }, { "do": "move", "thing": "t2", "x": 7 }, { "do": "front", "thing": "t2" }, { "do": "move", "thing": "t3", "r": 1 }, { "do": "link", "title": "me", "url": "https://tiktok.com/@me" }, { "do": "link", "url": "https://b.com" }, { "do": "order", "links": [1, 0] }, { "do": "song", "title": "S", "url": "https://example.com/a.mp3" }, { "do": "wear", "id": "2001" }]));
    assert_eq!(wrong, []); assert_eq!((&now["v"], &now["before"]["2007"]["photo"], &now["moved"]["photo"]["flip"], &now["before"]["2031"]["robot"]["y"]), (&json!(3), &json!({ "flip": true }), &json!(true), &json!(9.0))); assert_eq!((&now["things"][0]["glow"], &now["things"][1]["kind"], &now["things"][1]["loop"]["n"], &now["things"][1]["x"], &now["things"][1]["w"]), (&json!("blue"), &json!("video"), &json!(3), &json!(7.0), &json!(9000.0))); assert_eq!((&now["links"][1]["icon"], &now["links"][1]["title"], &now["song"]["start"], &now["song"]["title"]), (&json!("heart"), &json!("me"), &json!(42), &json!("S")));
    // what this version cannot do it says, and does the rest
    let (_, wrong) = at_the_server(&was, json!([{ "do": "sparkle", "part": "photo" }, { "do": "wear", "id": "2031" }, { "do": "change", "thing": "t2", "loop": 1 }, { "do": "add", "thing": { "kind": "video" } }, { "do": "add", "thing": { "kind": "sticker", "of": "disco-ball" } }, { "do": "change", "thing": "t1", "face": "nope" }, { "do": "tint", "hue": 2 }])); assert_eq!(wrong.iter().map(|w| (w.op, w.how)).collect::<Vec<_>>(), (0..6).map(|n| (n, How::Refused)).collect::<Vec<_>>());
    // it is not shown, and nothing of it is outside what can be drawn
    let p: Page = serde_json::from_value(was).expect("a page"); let s = p.shown(); assert_eq!(s.things.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["t1", "t4"]); assert_eq!(s.things[1].face, ""); assert_eq!(p.things.len(), 4); assert!(tell(&p).contains("newer version"));
}
#[test] fn a_year_that_is_not_known_here_stays() {
    let was = json!({ "v": 3, "id": "2031", "words": { "title": "t", "hologram": "h" }, "photos": {}, "hue": 0, "moved": { "robot": { "x": 1 } } }); let (now, wrong) = at_the_server(&was, json!([{ "do": "tint", "hue": 1 }, { "do": "say", "slot": "title", "text": "x" }])); assert_eq!((&now["id"], &now["moved"]["robot"]["x"], wrong.len(), wrong[0].op), (&json!("2031"), &json!(1.0), 1, 1)); assert!(wrong[0].why.contains("2031") && wrong[0].why.contains("does not know"), "{}", wrong[0].why);
    let (now, _) = at_the_server(&was, json!([{ "do": "wear", "id": "2014" }])); assert_eq!((&now["id"], &now["before"]["2031"]["robot"]["x"]), (&json!("2014"), &json!(1.0))); let p: Page = serde_json::from_value(was).expect("a page"); assert_eq!(Some(p.shown().id.as_str()), years().iter().map(|y| y.id).max(), "the nearest there is"); assert!(tell(&p).contains("2031"));
}
#[test] fn limits_of_today_do_not_cut_a_newer_page() {
    let mut was = newer(); was["words"]["title"] = json!("ก".repeat(LETTERS + 50)); was["things"] = (1..=THINGS + 9).map(|n| json!({ "id": format!("t{n}"), "kind": "sticker", "of": "bow", "x": 9000, "y": 1, "w": 90 })).collect(); let (now, _) = at_the_server(&was, json!([{ "do": "tint", "hue": 1 }])); assert_eq!((now["things"].as_array().map(Vec::len), &now["things"][0]["x"], now["words"]["title"].as_str().map(|t| t.chars().count())), (Some(THINGS + 9), &json!(9000.0), Some(LETTERS + 50))); let p: Page = serde_json::from_value(now).expect("a page"); let s = p.shown(); assert_eq!((s.things.len(), s.things[0].x), (THINGS, FAR.1));
    // an address that is not allowed does not get in by calling itself newer
    was["photos"] = json!({ "me": "https://evil.example/x.png" }); was["links"][0]["url"] = json!("javascript:alert(1)"); let (o, w) = check(&was.to_string(), ""); assert!(!o.contains("evil") && !o.contains("javascript")); assert_eq!(w.iter().filter(|w| w.how == How::Dropped).count(), 2);
}
#[test] fn a_name_never_comes_back() {
    let add = |t: &str| json!({ "do": "add", "thing": { "kind": "words", "text": t } }); let named = |e: &Edited| e.done.iter().filter_map(|d| d.thing.clone()).collect::<Vec<_>>();
    let e = ops(&doc(), json!([add("old note")])); assert_eq!(named(&e), ["t1"]); let there = e.doc; let e = ops(&there, json!([{ "do": "remove", "thing": "t1" }, add("letter to grandma")])); assert_eq!(named(&e), ["t2"]); let late = ops(&e.doc, json!([{ "do": "remove", "thing": "t1" }])); assert_eq!((late.done.len(), late.doc.things.len()), (0, 1), "the letter is still there");
    // a page from before names were counted
    let mut old: Value = to_value(&e.doc).expect("writes"); old.as_object_mut().expect("a page").remove("named"); let e = ops(&serde_json::from_value(old).expect("reads"), json!([{ "do": "remove", "thing": "t2" }, add("x")])); assert_eq!(named(&e), ["t3"]);
    // a step back brings an older page, but not its count
    let (o, w) = check(&there.json(), &e.doc.json()); let p: Page = serde_json::from_str(&o).expect("reads"); assert!(w.is_empty()); assert_eq!((p.things[0].id.as_str(), named(&ops(&p, json!([add("y")])))), ("t1", vec!["t4".to_string()]));
    // links go with their button, and their number too
    let e = ops(&doc(), json!([{ "do": "add", "thing": { "kind": "link", "url": "https://a.com" } }, { "do": "unlink", "url": "https://a.com" }, add("z")])); assert_eq!(named(&e), ["t1", "t2"]);
}
#[test] fn whoever_names_something_goes_on_calling_it_that() {
    let words = |id: &str, t: &str| json!({ "do": "add", "thing": { "id": id, "kind": "words", "text": t, "x": 1, "y": 1 } }); let there = all_done(&doc(), json!([words("t1", "theirs")])); assert_eq!(there.things[0].id, "t1", "the next number may be given by whoever adds it");
    // another machine called its own t1 as well, before it knew: what it does next is meant for its own
    let e = ops(&there, json!([words("t1", "ours"), { "do": "move", "thing": "t1", "x": 50 }, { "do": "change", "thing": "t1", "text": "ours too" }, words("hat", "by its own name"), { "do": "front", "thing": "hat" }])); assert!(e.wrong.is_empty()); assert_eq!(e.doc.things.iter().map(|t| (t.id.as_str(), t.text.as_str(), t.x)).collect::<Vec<_>>(), [("t1", "theirs", 1.0), ("t2", "ours too", 50.0), ("t3", "by its own name", 1.0)]);
    let far = ops(&there, json!([words("t999999999", "x")])); assert_eq!(far.doc.things[1].id, "t2"); let mut full = there.clone(); full.named = u32::MAX; let p: Page = serde_json::from_str(&full.json()).expect("reads"); let p = all_done(&p, json!([words("", "a"), words("", "b")])); assert_eq!(p.things.iter().map(|t| &t.id).collect::<std::collections::HashSet<_>>().len(), 3);
}
#[test] fn half_an_emoji_costs_half_an_emoji() {
    let doc = r#"{"id":"2007","words":{"title":"hi \ud83d","about":"\ud83d\ude00 whole","who":"\\ud83d is text"},"photos":{},"hue":0,"later":["\udc00x"],"things":[{"id":"t1","kind":"words","text":"a\ud83db","x":1,"y":2,"w":90}]}"#; assert!(serde_json::from_str::<Value>(doc).is_err());
    let e = edit_json(doc, r#"[{"do":"tint","hue":1},{"do":"say","slot":"mood","text":"ok \ud83d"}]"#); assert_eq!(e.done.len(), 2); let p = &e.doc; assert_eq!((p.words["title"].as_str(), p.words["about"].as_str(), p.words["who"].as_str(), p.words["mood"].as_str(), p.things[0].text.as_str(), &p.rest["later"][0]), ("hi ", "😀 whole", "\\ud83d is text", "ok ", "ab", &json!("x")));
    assert!(e.wrong.iter().all(|w| w.how == How::Mended)); let at: Vec<_> = e.wrong.iter().map(|w| (w.op, w.at.as_str())).collect(); assert_eq!(at, [(-1, "later.0"), (-1, "things.0.text"), (-1, "words.title"), (1, "text")]);
    let (o, w) = check(doc, ""); assert!(serde_json::from_str::<Value>(&o).is_ok()); assert_eq!(w.iter().map(|w| (w.at.as_str(), w.how)).collect::<Vec<_>>(), [("later.0", How::Mended), ("things.0.text", How::Mended), ("words.title", How::Mended)]); assert!(tell_text(doc).contains("hi "));
    let no = edit_text(doc, "[]"); assert!(no.contains(doc), "nothing done, nothing touched"); for t in ["\"\\ud83d\"", "[\"\\udc00", "{\"\\ud83d\":1}", "\\ud83d", "{\"id\":\"2007\",\"words\":{\"\\ud83d\":\"x\"}}"] { check(t, t); edit_text(t, t); tell_text(t); }
}
#[test] fn too_much_can_be_told_from_a_small_mistake() {
    let how = |d: Value| { let mut h: Vec<_> = check(&d.to_string(), "").1.into_iter().map(|w| w.how).collect(); h.dedup(); h }; let things = |n: usize, t: &str| (0..n).map(|i| json!({ "id": format!("t{}", i + 1), "kind": "words", "text": format!("{t}{i}"), "x": 1, "y": 1, "w": 100 })).collect::<Vec<_>>();
    assert_eq!(how(json!({ "v": 2, "id": "2007", "things": things(60, &"ก".repeat(450)) })), [How::Cut], "80 KB"); assert_eq!(how(json!({ "v": 2, "id": "2007", "things": things(61, "x") })), [How::Cut]); assert_eq!(how(json!({ "v": 2, "id": "2007", "words": { "title": "x".repeat(601) } })), [How::Cut]); assert_eq!(how(json!({ "v": 2, "id": "1887" })), [How::Unknown]); assert_eq!(how(json!([])), [How::Cut]);
    assert_eq!(how(json!({ "v": 2, "id": "2007", "links": [{ "title": "x", "url": "javascript:alert(1)" }] })), [How::Dropped]); assert_eq!(how(json!({ "v": 2, "id": "2007", "hue": 40 })), [How::Mended]);
}
#[test] fn words_are_told_as_they_are_written() {
    let text = "น้ำผึ้ง 🍯 \"หวาน\" ที่สุด\nกิ๊ก\\"; let p = all_done(&doc(), json!([{ "do": "say", "slot": "title", "text": text }, { "do": "add", "thing": { "kind": "words", "text": "ผู้ใหญ่" } }, { "do": "add", "thing": { "kind": "link", "text": "ร้านน้ำ", "url": "https://a.com" } }, { "do": "song", "title": "ก๋วยเตี๋ยว" }])); let t = tell(&p);
    for want in [r#""น้ำผึ้ง 🍯 \"หวาน\" ที่สุด\nกิ๊ก\\""#, "the words \"ผู้ใหญ่\"", "a button \"ร้านน้ำ\"", "Song: \"ก๋วยเตี๋ยว\""] { assert!(t.contains(want), "{want}\n{t}"); } for y in years() { assert!(!tell(&Page { id: y.id.into(), ..Page::default() }).contains("\\u{"), "{}", y.id); }
    let e = ops(&p, json!([{ "do": "say", "slot": "ที่นี่", "text": "x" }, { "do": "remove", "thing": "น้ำ" }, { "do": "change", "thing": "t1", "text": "น้ำ" }])); assert!(!serde_json::to_string(&(e.done, e.wrong)).expect("writes").contains("u{"));
}

// ---- what was put away, in another year
fn away_in(p: &Page) -> Vec<String> { let y = year(&p.id).expect("a year"); let gone = |part: &str| { let mut q = y.part(part); while let Some(r) = q { if p.moved.get(r.id).is_some_and(|m| m.off) { return true; } q = r.up.and_then(|o| y.part(o)); } false }; y.words.iter().filter(|w| p.words.contains_key(w.id) && gone(w.part)).map(|w| w.id.to_string()).collect() }
fn holds(y: &str, slot: &str) -> &'static str { year(y).and_then(|y| y.slot(slot)).map(|s| s.part).expect("a place") }
#[test] fn what_was_put_away_is_away_in_the_next_year_too_and_that_is_said() {
    let mut p = all_done(&doc(), json!([{ "do": "say", "slot": "about", "text": "my ex" }, { "do": "hide", "part": holds("2007", "about") }]));
    for y in ["2014", "1998", "2001", "2009", "2007"] { let e = ops(&p, json!([{ "do": "wear", "id": y }])); assert!(away_in(&e.doc).contains(&"about".to_string()), "{y}"); let part = holds(y, "about"); assert!(e.done[0].away.contains(&part.to_string()), "{y} {:?}", e.done); assert!(e.done[0].did.contains(&format!("Still put away, so nobody else sees it: {part}")), "{}", e.done[0].did); p = e.doc; }
    // nothing of theirs in it: the year's own part is there
    let e = ops(&all_done(&doc(), json!([{ "do": "hide", "part": holds("2007", "about") }])), json!([{ "do": "wear", "id": "2014" }])); assert_eq!((e.doc.moved.len(), e.done[0].away.len(), e.done[0].did.as_str()), (0, 0, format!("the page wears {} now", year("2014").unwrap().name).as_str()));
    // a part that lies on another goes with it, and is named: whoever is told has to hear where the words are
    let p = all_done(&Page { id: "2009".into(), v: V, ..Page::default() }, json!([{ "do": "say", "slot": "cap1", "text": "us" }, { "do": "hide", "part": "about" }, { "do": "wear", "id": "2014" }])); assert_eq!(year("2009").unwrap().part("picture").unwrap().up, Some("about")); assert_eq!(ops(&p, json!([{ "do": "wear", "id": "2009" }])).done[0].away, ["picture"]);
}
#[test] fn what_was_done_last_with_the_words_counts() {
    let (a7, a14) = (holds("2007", "about"), holds("2014", "about")); let open = all_done(&doc(), json!([{ "do": "say", "slot": "about", "text": "x" }, { "do": "wear", "id": "2014" }, { "do": "move", "part": a14, "x": 5 }]));
    // open in 2014, put away in 2007, back to 2014
    let p = all_done(&open, json!([{ "do": "wear", "id": "2007" }, { "do": "hide", "part": a7 }, { "do": "wear", "id": "2014" }])); assert_eq!((p.moved[a14].off, p.moved[a14].x), (true, 5.0));
    // brought back in 2014: it is back in 2007 as well
    let p = all_done(&p, json!([{ "do": "show", "part": a14 }, { "do": "wear", "id": "2007" }])); assert_eq!(away_in(&p), Vec::<String>::new());
    // put away before this was so, and open in the year that is worn: each stays as it was, however often one goes there and back
    let old = Page::read(&json!({ "v": 2, "id": "2014", "words": { "about": "x" }, "photos": {}, "hue": 0, "before": { "2007": { a7: { "off": true } } } }), false).0;
    let there = all_done(&old, json!([{ "do": "wear", "id": "2007" }])); assert!(there.moved[a7].off && !there.moved[a7].too); let back = all_done(&there, json!([{ "do": "wear", "id": "2014" }])); assert_eq!((back.json(), away_in(&back).len()), (Page { back: vec!["words.about".into()], ..old }.json(), 0));
    // ... unless it was put away in between
    let p = all_done(&there, json!([{ "do": "hide", "part": a7 }, { "do": "wear", "id": "2014" }])); assert!(p.moved[a14].off && p.moved[a14].too && p.back.is_empty());
}
/// Everything anybody can do with it, in every order: a word whose last word was "put away" is never to be seen, and there and back is the same page.
#[test] fn put_away_holds_whatever_is_done_and_there_and_back_is_the_same() {
    let mut seed = 7u64; let mut roll = move |n: usize| { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 33) as usize % n }; let ids: Vec<&str> = years().iter().map(|y| y.id).collect(); let (mut carried, mut same) = (0, 0); let (mut put_there, mut edge) = (0, 0);
    for _ in 0..400 {
        let mut p = Page { id: ids[roll(ids.len())].into(), v: V, ..Page::default() }; let mut shut: std::collections::BTreeSet<&'static str> = Default::default();
        for k in 0..30 {
            let y = year(&p.id).expect("a year"); let was = p.clone();
            match roll(10) {
                0 | 1 => { let w = &y.words[roll(y.words.len())]; p = all_done(&p, json!([{ "do": "say", "slot": w.id, "text": if k % 7 == 6 { " " } else { "x" } }])); if !away_in(&p).contains(&w.id.to_string()) { shut.remove(w.id); } }
                2 => { let q = &y.words[roll(y.words.len())].part; p = all_done(&p, json!([{ "do": "hide", "part": q }])); for w in &y.words { let mut r = y.part(w.part); while let Some(x) = r { if x.id == *q { shut.insert(w.id); } r = x.up.and_then(|o| y.part(o)); } } }
                3 => { let q = &y.words[roll(y.words.len())].part; p = all_done(&p, json!([{ "do": "show", "part": q }])); let gone = away_in(&p); for w in &y.words { let mut r = y.part(w.part); while let Some(x) = r { if x.id == *q && !gone.contains(&w.id.to_string()) { shut.remove(w.id); } r = x.up.and_then(|o| y.part(o)); } } }
                5 => { let w = &y.words[roll(y.words.len())]; p = all_done(&p, json!([{ "do": "say", "slot": w.id, "text": null }])); }
                7 => { let q = &y.parts[roll(y.parts.len())]; p = if p.things.len() < 4 { all_done(&p, json!([{ "do": "add", "thing": { "kind": "words", "text": "x", "on": q.id, "x": roll(50), "y": 1 } }])) } else { all_done(&p, json!([{ "do": "move", "thing": p.things[roll(4)].id, "on": q.id, "x": roll(50) }])) }; }
                8 if !p.things.is_empty() => { let q = &y.parts[roll(y.parts.len())]; p = all_done(&p, json!([{ "do": "move", "thing": p.things[roll(p.things.len())].id, "size": "phone", "on": q.id, "x": roll(50), "y": roll(50) }])); }
                9 => { let q = &y.parts[roll(y.parts.len())]; p = all_done(&p, json!([{ "do": "move", "part": q.id, "size": "phone", "x": roll(50), "y": roll(50) }])); }
                4 => { let q = &y.parts[roll(y.parts.len())]; p = all_done(&p, json!([{ "do": "move", "part": q.id, "x": roll(50) }])); }
                _ => {
                    let z = ids[roll(ids.len())]; if z == p.id { continue; } let e = ops(&p, json!([{ "do": "wear", "id": z }])); p = e.doc; carried += e.done[0].away.len().min(1);
                    let back = all_done(&p, json!([{ "do": "wear", "id": was.id }])); assert_eq!(back.json(), was.json(), "{} there and back", z); same += 1;
                }
            }
            assert_eq!(check(&p.json(), ""), (p.json(), vec![]));
            // every thing is somewhere, on both sizes, on a part that is there, and those a hand put there are where it put them
            for phone in [false, true].into_iter().filter(|_| k % 4 == 0) {
                let all = settle::on_page(&p, phone); let away = |id: &str| { let y = year(&p.id).unwrap(); let mut at = id; loop { if p.moved.get(at).is_some_and(|m| m.off) { break true; } match y.part(at).and_then(|q| q.up) { Some(o) => at = o, None => break false } } };
                // (what stands on a part that was put away is not there; a link always is)
                let there: Vec<&Thing> = p.things.iter().filter(|t| all.iter().any(|q| q.id == t.id)).collect(); assert_eq!(all.iter().map(|q| &q.id).collect::<Vec<_>>(), there.iter().map(|t| &t.id).collect::<Vec<_>>()); for t in &p.things { if !there.iter().any(|o| o.id == t.id) { assert!(t.kind != Kind::Link && p.moved.values().any(|m| m.off), "{t:?}"); } } for q in &all { assert!(!away(&q.on) || p.thing(&q.id).is_some_and(|t| t.kind == Kind::Link), "{q:?}"); } assert_eq!(all, settle::on_page(&p, phone));
                for (q, t) in all.iter().zip(there) { let put = if phone { t.on_phone(&p.id).cloned() } else { (!t.loose).then(|| Put { on: t.on.clone(), x: t.x, y: t.y, w: t.w, ..Put::default() }) }; assert!(q.x.is_finite() && q.y.is_finite() && q.w > 0.0 && if phone { settle::small(&p.id, &q.on).is_some() } else { year(&p.id).unwrap().part(&q.on).is_some() }, "{q:?}"); if let Some(a) = put.filter(|a| year(&p.id).unwrap().part(&a.on).is_some() && !away(&a.on)) { /* (at the edge of the page further in, so that it is seen) */ assert!(q.on == a.on && { let far = (q.x - a.x).hypot(q.y - a.y); put_there += 1; edge += (far > 0.15) as i32; far < 50.0 + q.w } && (q.w - a.w).abs() < 0.1, "{phone} {q:?} {a:?}"); } }
            } let y = year(&p.id).expect("a year");
            // and nothing is away without a reason, nor twice
            for (k, _) in p.moved.iter().filter(|m| m.1.too) {
                let on = |part: &str| { let (mut q, mut n) = (y.part(part), 0); while let Some(r) = q { if r.id == k { return Some(n); } n += 1; q = r.up.and_then(|o| y.part(o)); } None };
                assert!(y.words.iter().any(|w| shut.contains(w.id) && on(w.part).is_some() && p.words.get(w.id).is_some_and(|t| !t.trim().is_empty())), "{k} is away for nothing in {}: {} {shut:?}", p.id, p.json());
                // (what is on it and was put away by a hand stays so: it is still away when the rest of it comes back)
                assert!(!p.moved.iter().any(|(j, m)| m.too && on(j).is_some_and(|n| n > 0)), "{k} and what is on it: {}", p.json());
            }
            let gone = away_in(&p); for s in &shut { if y.slot(s).is_some() && p.words.get(*s).is_some_and(|t| t != " ") { assert!(gone.contains(&s.to_string()), "{s} was put away, and is to be seen in {}: {}", p.id, p.json()); } }
        }
    }
    assert!(carried > 100 && same > 800, "{carried} {same}");
    println!("put by hand: {put_there}, further in because of the edge: {edge}"); assert!(put_there > 1000 && edge * 10 < put_there, "{edge} of {put_there}");
}
#[test] fn what_is_lost_is_told_however_much_else_there_is() {
    let things: Vec<Value> = (1..=80).map(|n| json!({ "id": format!("t{n}"), "kind": "words", "text": "memory", "x": 1, "y": 1, "w": 90 })).collect(); let far: Map<String, Value> = (0..79).map(|n| (format!("p{n}"), json!({ "x": 9e4, "y": 9e4, "s": 99 }))).collect();
    let (_, w) = check(&json!({ "v": 2, "id": "2007", "moved": far, "things": things, "photos": { "me": "https://x.y/z.png" }, "links": (0..30).map(|n| json!({ "title": "l", "url": format!("https://a.com/{n}") })).collect::<Vec<_>>() }).to_string(), "");
    assert_eq!(w.iter().take(4).map(|w| (w.at.as_str(), w.how)).collect::<Vec<_>>(), [("things", How::Cut), ("links", How::Cut), ("photos.me", How::Dropped), ("moved.p0.x", How::Mended)]); assert_eq!((w.len(), w[103].why.as_str()), (104, "and 137 more, of which nothing is lost"));
    let many: Map<String, Value> = (0..190).map(|n| (format!("w{n}"), json!(5))).collect(); assert_eq!(check(&json!({ "v": 2, "id": "2007", "words": many }).to_string(), "").1.iter().filter(|w| w.how == How::Dropped).count(), 190);
}

// ---- two sizes, and other years
fn put(p: &Page, t: &str, k: &str) -> Option<(String, f32, f32, f32)> { p.thing(t).and_then(|t| t.at.get(k)).map(|a| (a.on.clone(), a.x, a.y, a.w)) }
#[test] fn what_is_moved_on_the_phone_moves_nowhere_else() {
    let p = all_done(&doc(), json!([{ "do": "add", "thing": { "kind": "words", "text": "hi", "on": "about", "x": 5, "y": 6, "w": 90 } }, { "do": "move", "part": "photo", "x": 12 }])); let wide = (p.things[0].clone(), p.moved.clone());
    let q = all_done(&p, json!([{ "do": "move", "thing": "t1", "size": "phone", "x": 1, "y": 2 }, { "do": "move", "part": "photo", "size": "phone", "x": 3, "y": 4, "s": 1.5 }, { "do": "move", "part": "about", "size": "phone", "x": 0, "y": 0 }]));
    assert_eq!((put(&q, "t1", "2007.phone"), q.phone["photo"].x, q.phone["photo"].s, q.phone["about"].clone()), (Some(("about".into(), 1.0, 2.0, 117.0)), 3.0, 1.5, Moved::default())); assert_eq!((Thing { at: Default::default(), ..q.things[0].clone() }, q.moved.clone()), wide);
    // the rest stays when only one of them is said, and a wide move leaves the phone alone
    let q = all_done(&q, json!([{ "do": "move", "thing": "t1", "size": "phone", "s": 2 }, { "do": "move", "thing": "t1", "x": 50, "on": "photo" }])); assert_eq!((put(&q, "t1", "2007.phone"), q.things[0].x, q.things[0].on.as_str()), (Some(("about".into(), 1.0, 2.0, 234.0)), 50.0, "photo"));
    // the first time the rest is as it was seen there until then
    let seen = settle::on_page(&p, true)[0].clone(); let q = all_done(&p, json!([{ "do": "move", "thing": "t1", "size": "phone", "x": 7 }, { "do": "move", "part": "photo", "size": "phone", "y": 2 }])); let k = ratio(year("2007").unwrap().part("photo").unwrap().at, settle::small("2007", "photo").unwrap());
    assert_eq!((put(&q, "t1", "2007.phone"), q.phone["photo"].x, q.phone["photo"].y), (Some((seen.on, 7.0, round(seen.y, 10.0), round(seen.w, 10.0))), round(12.0 * k[0], 10.0), 2.0));
    // nothing out of bounds, and on nothing that only one of the sizes has
    assert!(settle::small("2007", "menu").is_some() && year("2007").unwrap().part("menu").is_none()); let e = ops(&p, json!([{ "do": "move", "thing": "t1", "size": "phone", "x": 1, "on": "menu" }, { "do": "move", "part": "menu", "size": "phone", "x": 2 }, { "do": "move", "thing": "t1", "size": "phone", "x": 9e4, "y": 0 }, { "do": "move", "thing": "t1", "size": "phone", "x": 1, "y": 1, "on": "nope" }, { "do": "move", "thing": "t1", "size": "small", "x": 1 }, { "do": "move", "thing": "t9", "size": "phone", "x": 1, "y": 1 }])); assert_eq!((e.done.len(), e.wrong.iter().filter(|w| w.how == How::Refused && !w.why.is_empty()).count(), e.doc.json()), (0, 6, p.json()));
    let one = Op::read(&json!({ "do": "move", "thing": "t1", "x": 1.0, "y": 2.0, "size": "phone" })).unwrap(); assert_eq!((Op::read(&one.json()), one.json()["size"].as_str()), (Ok(one.clone()), Some("phone")));
}
#[test] fn a_thing_can_be_added_on_both_sizes_at_once() {
    let p = all_done(&doc(), json!([{ "do": "add", "thing": { "kind": "words", "text": "hi", "w": 90, "at": { "2007": { "on": "photo", "x": 7, "y": 8, "w": 100 }, "2007.phone": { "on": "about", "x": 1, "y": 2 } } } }]));
    assert_eq!((p.things[0].on.as_str(), p.things[0].x, p.things[0].w, p.things[0].loose, put(&p, "t1", "2007.phone"), p.things[0].at.len()), ("photo", 7.0, 100.0, false, Some(("about".into(), 1.0, 2.0, 100.0)), 1));
    let e = ops(&doc(), json!([{ "do": "add", "thing": { "kind": "words", "text": "hi", "at": { "1850": { "x": 1 } } } }])); assert_eq!((e.done.len(), e.wrong[0].how), (0, How::Refused));
}
#[test] fn a_thing_has_its_own_place_in_every_year() {
    let p = all_done(&doc(), json!([{ "do": "add", "thing": { "kind": "words", "text": "hi", "on": "about", "x": 5, "y": 6, "w": 90 } }, { "do": "move", "thing": "t1", "size": "phone", "x": 1, "y": 2 }, { "do": "move", "part": "photo", "size": "phone", "x": 3, "y": 4 }]));
    let q = all_done(&p, json!([{ "do": "wear", "id": "2014" }])); assert!(q.things[0].loose && q.phone.is_empty()); assert_eq!((q.things[0].x, put(&q, "t1", "2007"), q.before["2007.phone"]["photo"].x), (5.0, Some(("about".into(), 5.0, 6.0, 90.0)), 3.0)); assert_eq!(all_done(&q, json!([{ "do": "wear", "id": "2007" }])).json(), p.json());
    // put somewhere here: both years keep theirs
    let q = all_done(&q, json!([{ "do": "move", "thing": "t1", "x": 70, "on": "photo" }])); assert!(!q.things[0].loose); let back = all_done(&q, json!([{ "do": "wear", "id": "2007" }])); assert_eq!((back.things[0].x, back.things[0].on.as_str(), put(&back, "t1", "2014").unwrap().1), (5.0, "about", 70.0)); assert_eq!(all_done(&back, json!([{ "do": "wear", "id": "2014" }])).json(), q.json());
    // and in a third one it says where it was put in the year nearest to that
    let q = all_done(&back, json!([{ "do": "wear", "id": "1998" }])); assert_eq!((q.things[0].x, q.things[0].loose), (5.0, true)); assert!(ops(&q, json!([{ "do": "change", "thing": "t1", "text": "ho" }])).doc.things[0].loose);
}
#[test] fn a_thing_that_came_along_before_this_was_so_is_nowhere_else() {
    let old = Page::read(&json!({ "v": 2, "id": "2014", "words": {}, "photos": {}, "hue": 0, "things": [{ "id": "t1", "kind": "words", "text": "x", "on": "glitter", "x": 1, "y": 2, "w": 90 }] }), false).0; assert!(year("2014").unwrap().part("glitter").is_none());
    let q = all_done(&old, json!([{ "do": "wear", "id": "2007" }])); assert_eq!((q.things[0].clone(), check(&q.json(), "").1), (old.things[0].clone(), vec![])); assert_eq!(all_done(&q, json!([{ "do": "wear", "id": "2014" }])).things, [Thing { loose: true, at: [("2007".to_string(), Put { on: "glitter".into(), x: 1.0, y: 2.0, w: 90.0, ..Put::default() })].into(), ..old.things[0].clone() }]);
}
#[test] fn a_loose_thing_taken_in_hand_starts_where_it_is_seen() {
    let q = all_done(&doc(), json!([{ "do": "add", "thing": { "kind": "words", "text": "right on the words", "on": "about", "x": -90, "y": -87, "w": 190 } }, { "do": "wear", "id": "2009" }])); let seen = settle::on_page(&q, false)[0].clone(); assert!(seen.x != -90.0 || seen.on != "about", "it lies on nothing here: {seen:?}");
    let t = &all_done(&q, json!([{ "do": "move", "thing": "t1", "s": 0.5 }])).things[0]; assert_eq!((t.on.as_str(), t.x, t.y, t.w, t.loose), (seen.on.as_str(), round(seen.x, 10.0), round(seen.y, 10.0), round(round(seen.w, 10.0) * 0.5, 10.0), false));
}
#[test] fn both_sizes_of_every_year_are_known() {
    let y = years_json(""); for y in y["years"].as_array().unwrap() { let id = y["id"].as_str().unwrap(); assert!(y["from"].as_f64().unwrap() > 800.0); let s = settle::sizes(id).unwrap(); for p in &year(id).unwrap().parts { let b = s.wide.parts.iter().find(|q| q.id == p.id).unwrap_or_else(|| panic!("{id} {}", p.id)).at; assert!(b.iter().zip(p.at).all(|(a, b)| (a - b).abs() < 1.5), "{id} {} {b:?} {:?}", p.id, p.at); } assert!(y["parts"].as_array().unwrap().iter().filter(|p| p["phone"].is_array()).count() > 5); }
}
#[test] fn a_page_without_any_of_it_is_written_letter_for_letter_as_before() {
    let mut p = all_done(&doc(), json!([{ "do": "say", "slot": "title", "text": "xX" }, { "do": "move", "part": "photo", "x": 12, "y": -4 }, { "do": "add", "thing": { "kind": "words", "text": "hi", "on": "about", "x": 5, "y": 6, "w": 90 } }]));
    assert_eq!(p.json(), r#"{"v":2,"id":"2007","words":{"title":"xX"},"photos":{},"hue":0.0,"moved":{"photo":{"x":12.0,"y":-4.0}},"things":[{"id":"t1","kind":"words","on":"about","x":5.0,"y":6.0,"w":90.0,"text":"hi"}],"named":1}"#);
    p = all_done(&p, json!([{ "do": "remove", "thing": "t1" }, { "do": "wear", "id": "2014" }])); assert_eq!(p.json(), r#"{"v":2,"id":"2014","words":{"title":"xX"},"photos":{},"hue":0.0,"before":{"2007":{"photo":{"x":12.0,"y":-4.0}}},"named":1}"#);
}
#[test] fn nothing_is_put_away_on_one_size_only() {
    let (p, w) = check(&json!({ "v": 2, "id": "2007", "phone": { "about": { "x": 5, "off": true, "z": 3 } }, "before": { "2014.phone": { "about": { "off": true } } } }).to_string(), ""); let p: Page = serde_json::from_str(&p).unwrap();
    assert_eq!((p.phone["about"].off, p.phone["about"].x, w.iter().map(|w| (w.at.as_str(), w.how)).collect::<Vec<_>>()), (false, 5.0, vec![("phone.about.off", How::Dropped), ("phone.about.z", How::Dropped), ("before.2014.phone.about.off", How::Dropped)]));
}
#[test] fn places_of_years_there_are_and_no_others() {
    let t = |at: Value| json!({ "v": 2, "id": "2007", "things": [{ "id": "t1", "kind": "words", "text": "x", "x": 1, "y": 1, "w": 90, "at": at }] }).to_string(); let says = |at: Value| check(&t(at), "").1.into_iter().map(|w| (w.at, w.how)).collect::<Vec<_>>();
    assert_eq!(says(json!({ "2014": { "x": 1, "y": 1, "w": 50 }, "2014.phone": { "on": "about", "x": 1, "y": 1, "w": 50 }, "2007.phone": { "on": "about", "x": 1, "y": 1, "w": 50 } })), []);
    for (k, v, at, how) in [("1850", json!({}), "", How::Dropped), ("2014.tablet", json!({}), "", How::Dropped), ("2007", json!({ "x": 1 }), "", How::Dropped), ("2014", json!(5), "", How::Dropped), ("2014.phone", json!({ "x": 1 }), "", How::Dropped), ("2014.phone", json!({ "on": "nope", "x": 1 }), ".on", How::Dropped), ("2014", json!({ "x": 9e4 }), ".x", How::Mended), ("2014", json!({ "w": 1 }), ".w", How::Mended)] { assert_eq!(says(json!({ k: v })), [(format!("things.0.at.{k}{at}"), how)], "{k}"); }
    // from a newer app it stays
    let newer = t(json!({ "2020": { "x": 1.0, "y": 1.0, "w": 50.0 } })).replace("\"v\":2", "\"v\":3"); assert!(check(&newer, "").0.contains("2020"));
}

// ---- what lies on what
#[test] fn whoever_puts_something_somewhere_is_told_what_it_lies_on() {
    let word = |id: &str, on: &str, x: f32, y: f32| json!({ "do": "add", "thing": { "id": id, "kind": "words", "text": "bff 4eva", "on": on, "x": x, "y": y, "w": 150 } }); let c = |e: &Edited| e.done.iter().map(|d| d.covers.clone()).collect::<Vec<_>>();
    // on the words of the diary; on nothing; on the one before it, which it names, and the other way round when it comes to lie on that
    let e = ops(&all_done(&doc(), json!([{ "do": "wear", "id": "2009" }])), json!([word("a", "about", -90.0, -87.0), word("b", "friends", 420.0, 0.0), word("c", "friends", 430.0, 5.0), { "do": "say", "slot": "title", "text": "x" }, { "do": "front", "thing": "b" }])); assert_eq!(c(&e), [vec!["about"], vec!["t3"], vec!["t2"], vec![], vec!["t3"]]);
    // told as it is at the end: the last word is where it is
    let e = ops(&e.doc, json!([{ "do": "move", "thing": "t1", "on": "friends", "x": 420, "y": 200 }, { "do": "move", "thing": "t3", "x": 430, "y": -200 }])); assert_eq!(c(&e), [Vec::<String>::new(), vec![]]);
    // the phone speaks of the phone, and a part of the parts it was put over
    let e = ops(&e.doc, json!([{ "do": "move", "thing": "t1", "size": "phone", "on": "headline", "x": 0, "y": 0 }, { "do": "move", "part": "photo", "x": 260, "y": 330 }, { "do": "move", "part": "rose", "x": 0, "y": 0 }])); assert!(e.done[0].covers.contains(&"headline".into()), "{:?}", e.done); assert!(e.done[1].covers.contains(&"about".into()), "{:?}", e.done); assert_eq!(e.done[2].covers, Vec::<String>::new());
    // what was put away is not there to be covered
    let e = ops(&e.doc, json!([{ "do": "hide", "part": "about" }, { "do": "move", "thing": "t1", "on": "about", "x": -90, "y": -87 }, { "do": "move", "part": "photo", "x": 0, "y": 0 }])); assert!(!e.done[1].covers.contains(&"about".into()), "{:?}", e.done);
}
#[test] fn what_stands_on_a_part_goes_away_with_it_and_comes_back() {
    for y in years() { for q in y.parts.iter().filter(|q| settle::small(y.id, q.id).is_some()) {
        let p = all_done(&doc(), json!([{ "do": "wear", "id": y.id }, { "do": "add", "thing": { "kind": "sticker", "of": "bow", "on": q.id, "x": 5, "y": 5 } }, { "do": "add", "thing": { "kind": "link", "text": "my shop", "url": "https://example.com/s", "on": q.id, "x": 0, "y": 0 } }, { "do": "link", "title": "my insta", "url": "https://example.com/i" }])); let away = all_done(&p, json!([{ "do": "hide", "part": q.id }]));
        for phone in [false, true] { let (was, now) = (settle::on_page(&p, phone), settle::on_page(&away, phone)); let find = |v: &[settle::Place], id: &str| v.iter().find(|p| p.id == id).cloned(); let (bow, shop) = (&p.things[p.things.len() - 2].id, &p.things[p.things.len() - 1].id);
            assert!(find(&was, bow).is_some() && find(&now, bow).is_none(), "{} {} {phone}: the bow", y.id, q.id); let listed = &settle::whole(&p).things.last().unwrap().id.clone(); assert!([shop, listed].iter().all(|i| find(&was, i).is_some() && find(&now, i).is_some()), "{} {} {phone}: every link is there", y.id, q.id);
            let on = find(&now, shop).unwrap(); assert_ne!(on.on, q.id, "{} {phone}", y.id); assert!(!away.moved.get(&on.on).is_some_and(|m| m.off)); let moved = all_done(&away, json!([{ "do": "move", "thing": bow, "size": "phone", "x": 9, "y": 9 }])); assert!(moved.thing(bow).unwrap().on_phone(y.id).unwrap().w > 20.0, "{} {}: moved while it is away", y.id, q.id);
            assert_eq!(settle::on_page(&all_done(&away, json!([{ "do": "show", "part": q.id }])), phone), was, "{} {} {phone}: as it was", y.id, q.id); }
    } }
}
#[test] fn whatever_is_put_out_of_sight_is_in_sight() {
    for y in years() { for (x, up) in [(1000, 0), (-1000, 0), (0, -2900), (1400, 1400), (3000, 30)] { for size in ["wide", "phone"] {
        let mut m = json!({ "do": "move", "thing": "t1", "x": x, "y": up }); if size == "phone" { m["size"] = json!("phone"); } let e = ops(&all_done(&doc(), json!([{ "do": "wear", "id": y.id }, { "do": "add", "thing": { "kind": "link", "text": "my insta", "url": "https://example.com/i", "on": "photo" } }])), json!([m])); if !e.wrong.is_empty() { continue; }
        for phone in [false, true] { let s = settle::sizes(y.id).unwrap(); let s = if phone { &s.phone } else { &s.wide }; let q = settle::on_page(&e.doc, phone).pop().unwrap(); let b = s.parts.iter().find(|b| b.id == q.on).unwrap().at; let (c, h) = ([b[0] + b[2] / 2.0 + q.x, b[1] + b[3] / 2.0 + q.y], settle::reach(q.w, settle::tall("link", "my insta", 0.0, q.w), q.r)); let a = s.sheet.all;
            for i in [0, 1] { let seen = (c[i] + h[i]).min(a[i + 2]) - (c[i] - h[i]).max(a[i]); assert!(seen >= h[i] * 2.0 * 0.66, "{} {size} {x} {up}, phone {phone}: {seen} of {}", y.id, h[i] * 2.0); } }
    } } }
}
#[test] fn a_part_is_not_moved_out_of_sight() {
    let mut n = 0; for y in years() { for q in &y.parts { for x in [1000, -1000] { for size in ["wide", "phone"] {
        let mut m = json!({ "do": "move", "part": q.id, "x": x }); if size == "phone" { m["size"] = json!("phone"); } let e = ops(&all_done(&doc(), json!([{ "do": "wear", "id": y.id }])), json!([m])); if !e.wrong.is_empty() { continue; } let s = settle::sizes(y.id).unwrap(); let s2 = if size == "phone" { &s.phone } else { &s.wide };
        let Some(k) = s2.parts.iter().position(|b| b.id == q.id) else { continue }; let b = s2.parts[k].at; let w = s2.way(&e.doc, &s.wide, k, 0).0; let (c, h) = (w.at([b[0] + b[2] / 2.0, b[1] + b[3] / 2.0])[0], b[2] / 2.0); let seen = |c: f32| (c + h).min(s2.sheet.all[2]) - (c - h).max(0.0); let first = seen(b[0] + h).min(h * 2.0 * 0.66); n += 1; assert!(seen(c) >= first - 0.5, "{} {} {size} {x}: {} of {}", y.id, q.id, seen(c), h * 2.0);
    } } } } assert!(n > 150, "{n}");
}
#[test] fn what_moves_in_from_another_year_finds_room() {
    let mut n = 0; let mut lies = vec![]; for from in ["2007", "1998"] { let p = all_done(&doc(), json!([{ "do": "wear", "id": from }, { "do": "add", "thing": { "kind": "photo", "photo": "/media/u/00000000-0000-7000-8000-000000000000/x.jpg", "on": "about", "x": 60, "y": -70, "w": 150 } }, { "do": "add", "thing": { "kind": "words", "text": "cats rule", "on": "headline", "x": 60, "y": -12, "w": 200 } }, { "do": "add", "thing": { "kind": "sticker", "of": "butterfly", "on": "photo", "x": -80, "y": -60, "w": 90 } }, { "do": "add", "thing": { "kind": "sticker", "of": "bow", "on": "photo", "x": 90, "y": 60, "w": 90 } }, { "do": "link", "title": "instagram", "url": "https://example.com/i" }]));
        for y in years().iter().filter(|y| y.id != from) { let q = all_done(&p, json!([{ "do": "wear", "id": y.id }])); for phone in [false, true] { let whole = settle::whole(&q); let s = settle::sizes(y.id).unwrap(); let s = if phone { &s.phone } else { &s.wide }; for p in settle::on_page(&q, phone) { n += 1; let t = whole.thing(&p.id).unwrap(); let b = s.parts.iter().find(|b| b.id == p.on).unwrap().at; let l = settle::loose(t, ([b[0] + b[2] / 2.0 + p.x, b[1] + b[3] / 2.0 + p.y], p.w, p.r), true); let on: Vec<_> = settle::covers(&s.sheet, l.c, l.half).into_iter().filter(|o| o.1 > 0.17).collect(); if !on.is_empty() { lies.push(format!("{from} to {} {}: {} ({}) on {on:?}", y.id, if phone { "phone" } else { "desk" }, t.id, t.kind.name())); } } } }
    } println!("{} of {n} lie on something: {lies:#?}", lies.len()); assert!(lies.len() * 20 < n, "{lies:#?}"); assert!(!lies.iter().any(|l| l.contains("2014 desk")), "{lies:#?}");
}
#[test] fn a_free_place_is_free() {
    let mut there = (0, 0, 0); for y in years() {
        for of in std::iter::once(None).chain(y.parts.iter().map(|q| Some(q.id))) { let mut p = all_done(&doc(), json!([{ "do": "wear", "id": y.id }])); for n in 0..6 {
            let mut t = json!({ "kind": "sticker", "of": stickers()[n].id }); if let Some(q) = of { t["on"] = json!(q); } let e = ops(&p, json!([{ "do": "add", "thing": t }])); p = e.doc; let t = &p.things[n];
            // on the part that was asked for, and not far from it, or where nothing is free there somewhere else that is; where nothing was asked for there is always room
            if let Some(q) = of { let b = y.part(q).unwrap().at; let near = t.on == q && t.x.abs() <= b[2] / 2.0 + t.w * 0.6 && t.y.abs() <= b[3] / 2.0 + t.w * 0.9; assert!(near || e.done[0].covers.is_empty(), "{} {q}: {t:?} on {:?}", y.id, e.done[0].covers); /* (a box that stands still beside the page is full of words) */ if !y.part(q).unwrap().fixed { there.0 += 1; there.1 += e.done[0].covers.is_empty() as i32; } } else { there.2 += !(y.part(&t.on).unwrap().fixed || e.done[0].covers.is_empty()) as i32; }
        } }
    }
    eprintln!("free where it was asked for: {} of {}", there.1, there.0); assert!(there.1 * 10 > there.0 * 9 && there.2 == 0, "{there:?}");
}
#[test] fn sixty_things_are_soon_told() {
    let p = all_done(&doc(), Value::Array((0..60).map(|n| json!({ "do": "add", "thing": { "kind": "words", "text": "memory", "on": "about", "x": n, "y": n, "w": 190 } })).collect())); let t = std::time::Instant::now(); let e = ops(&p, Value::Array((0..60).map(|n| json!({ "do": "move", "thing": format!("t{}", n + 1), "size": "phone", "s": 0.5 })).collect())); eprintln!("sixty first moves on the phone, half told: {:?}", t.elapsed()); assert_eq!(e.done.len(), 60);
    let t = std::time::Instant::now(); let e = ops(&doc(), Value::Array((0..60).map(|_| json!({ "do": "add", "thing": { "kind": "words", "text": "memory" } })).collect())); eprintln!("sixty without a place: {:?}", t.elapsed()); assert_eq!(e.done.len(), 60);
}

// ---- what is put right is told
fn told_of(e: &Edited) -> Vec<(i32, How, &str)> { e.wrong.iter().map(|w| (w.op, w.how, w.at.as_str())).collect() }
#[test] fn an_operation_that_was_done_says_what_was_put_right_in_it() {
    let mut p = doc(); p.words.insert("song".into(), "mine".into());
    let e = ops(&p, json!([{ "do": "say", "slot": "title", "text": "a\tb\rc\u{202e}d" }, { "do": "link", "title": "l".repeat(81), "url": "https://a.com/" }, { "do": "song", "title": "one\ttwo", "url": "https://a.com/s" }, { "do": "add", "thing": { "kind": "words", "text": "x\u{7}y" } }, { "do": "change", "thing": "t1", "text": "z\tz" }, { "do": "say", "slot": "about", "text": "line\r\nline" }]));
    assert_eq!(told_of(&e), [(0, How::Mended, "text"), (1, How::Mended, "title"), (2, How::Mended, "song.title"), (2, How::Dropped, "words.song"), (3, How::Mended, "text"), (4, How::Mended, "text"), (5, How::Mended, "text")]);
    assert_eq!((e.done.len(), e.doc.words["title"].as_str(), e.doc.links[0].title.len(), e.doc.song.as_ref().unwrap().title.as_str(), e.doc.things[0].text.as_str(), e.doc.words["about"].as_str()), (6, "a b\ncd", 80, "one two", "z z", "line\nline"));
    // nothing to put right, nothing said
    assert_eq!(told_of(&ops(&doc(), json!([{ "do": "say", "slot": "title", "text": "a\nb 👩‍👩‍👧" }, { "do": "link", "title": " tiktok ", "url": "https://a.com/" }, { "do": "song", "title": "x" }]))), []);
}
#[test] fn every_operation_past_the_most_is_named() {
    let many = |n: usize| ops(&doc(), Value::Array((0..n).map(|n| json!({ "do": "tint", "hue": n as f32 / 1000.0 })).collect())); let e = many(250);
    assert_eq!((e.done.len(), e.wrong.iter().map(|w| w.op).collect::<Vec<_>>()), (200, (200..250).collect())); let e = many(2001); assert_eq!((e.done.len(), e.wrong.len(), e.wrong[0].why.as_str()), (0, 1, "too much in one go"));
}
#[test] fn one_field_that_went_and_the_whole_thing_are_told_apart_and_what_stays_is_not_said_to_be_gone() {
    let things = json!([{ "id": "t1", "kind": "photo", "photo": "", "x": 1, "y": 1 }, { "id": "t2", "kind": "sticker", "of": stickers()[0].id, "photo": "https://a.com/x.png", "x": 1, "y": 1 }, { "id": "t3", "kind": "words", "text": " " }, { "id": "t4", "kind": "link", "url": "no" }]);
    let page = |v: u32| check(&json!({ "v": v, "id": "2007", "things": things }).to_string(), ""); let at = |w: &[Wrong], h: How| w.iter().filter(|w| w.how == h).map(|w| w.at.clone()).collect::<Vec<_>>();
    let (p, w) = page(2); assert_eq!((at(&w, How::Dropped), serde_json::from_str::<Value>(&p).unwrap()["things"].as_array().unwrap().len()), (vec!["things.0".into(), "things.1.photo".into(), "things.2".into(), "things.3.url".into(), "things.3".into()], 1));
    let (p, w) = page(3); assert_eq!((at(&w, How::Dropped), at(&w, How::Unknown)), (vec!["things.1.photo".into(), "things.3.url".into()], vec!["things.0".to_string(), "things.2".into(), "things.3".into()])); assert_eq!(serde_json::from_str::<Value>(&p).unwrap()["things"].as_array().unwrap().len(), 4);
    assert_eq!(check(&json!({ "v": 2, "id": "2007", "moved": { "about": { "off": "true" } } }).to_string(), "").1[0].at, "moved.about.off");
    // changing a thing so that nothing of it is left is not done
    let p = all_done(&doc(), json!([{ "do": "add", "thing": { "kind": "words", "text": "x" } }])); let e = ops(&p, json!([{ "do": "change", "thing": "t1", "text": "" }])); assert_eq!((e.done.len(), e.wrong[0].how, e.wrong[0].why.starts_with("text: words need something written")), (0, How::Refused, true));
}

// ---- rules that nothing held, found by breaking each of them once
#[test] fn an_empty_part_that_is_put_away_is_nobodys_business() {
    // coming back to it nothing is named: there is nothing of theirs in it
    let (about, empty) = (holds("2007", "about"), holds("2014", "title")); let p = all_done(&doc(), json!([{ "do": "say", "slot": "title", "text": null }, { "do": "hide", "part": about }, { "do": "wear", "id": "2014" }])); let e = ops(&p, json!([{ "do": "wear", "id": "2007" }])); assert!(e.doc.moved[about].off && e.done[0].away.is_empty() && !e.done[0].did.contains("put away"), "{:?}", e.done);
    // and it stays away when something else is brought back in another year
    let p = all_done(&p, json!([{ "do": "hide", "part": empty }, { "do": "wear", "id": "2007" }, { "do": "say", "slot": "about", "text": "x" }, { "do": "show", "part": about }])); assert!(p.before["2014"][empty].off && !p.moved.contains_key(about), "{}", p.json());
}
#[test] fn a_part_is_away_as_long_as_what_was_put_away_is_in_it() {
    // in 2001 "wants" stands in the same part. It is out of sight with the other one, and nobody put it away
    let p = all_done(&doc(), json!([{ "do": "say", "slot": "about", "text": "x" }, { "do": "hide", "part": holds("2007", "about") }, { "do": "wear", "id": "2001" }, { "do": "say", "slot": "wants", "text": "y" }])); let part = holds("2001", "wants"); assert_eq!(part, holds("2001", "about")); assert!(p.moved[part].off && p.moved[part].too);
    let p = all_done(&p, json!([{ "do": "say", "slot": "about", "text": null }])); assert_eq!((away_in(&p), p.moved.len()), (vec![], 0));
}
#[test] fn what_lies_on_a_part_that_is_away_is_not_put_away_by_itself() {
    // in 2009 the picture lies on "about": brought back, all of it is
    let p = all_done(&doc(), json!([{ "do": "say", "slot": "about", "text": "x" }, { "do": "hang", "slot": "big", "photo": "era/bffs.jpg" }, { "do": "hide", "part": holds("2007", "about") }, { "do": "hide", "part": "picture" }, { "do": "wear", "id": "2009" }])); assert_eq!(p.moved.keys().collect::<Vec<_>>(), ["about"]);
    assert!(all_done(&p, json!([{ "do": "show", "part": "about" }])).moved.is_empty());
}
#[test] fn a_thing_comes_from_the_nearest_year() {
    let p = all_done(&doc(), json!([{ "do": "add", "thing": { "kind": "words", "text": "x", "on": "about", "x": 10, "y": 5 } }, { "do": "wear", "id": "2009" }, { "do": "move", "thing": "t1", "on": "about", "x": 70, "y": 5 }])); let at = |id: &str| { let t = all_done(&p, json!([{ "do": "wear", "id": id }])).things[0].clone(); (t.x, t.loose) };
    assert_eq!([at("2014"), at("2007"), at("2001"), at("1998")], [(70.0, true), (10.0, false), (10.0, true), (10.0, true)]);
}
#[test] fn on_the_phone_there_are_only_the_parts_it_has() {
    let mut some = 0;
    for y in years() {
        let p = all_done(&Page { id: y.id.into(), v: V, ..Page::default() }, json!([{ "do": "add", "thing": { "kind": "words", "text": "x", "x": 1, "y": 1 } }]));
        for part in y.parts.iter().map(|q| q.id).filter(|q| settle::small(y.id, q).is_none()).chain(["nowhere"]) { some += 1; for op in [json!({ "do": "move", "thing": "t1", "size": "phone", "on": part, "x": 5, "y": 5 }), json!({ "do": "move", "part": part, "size": "phone", "x": 5 })] { let e = ops(&p, json!([op])); assert_eq!((e.done.len(), e.wrong.len(), e.wrong[0].how, e.doc.json()), (0, 1, How::Refused, p.json()), "{} {part}", y.id); assert!(e.wrong[0].why.contains(part), "{}", e.wrong[0].why); } }
    }
    assert!(some >= 5);
}
#[test] fn a_part_moved_on_the_phone_keeps_the_size_and_the_turn_it_has() {
    let p = all_done(&doc(), json!([{ "do": "move", "part": "about", "s": 1.3, "r": 0.2 }])); let m = p.moved["about"].clone(); assert!(m.s > 1.2 && m.r > 0.1, "{m:?}"); let q = all_done(&p, json!([{ "do": "move", "part": "about", "size": "phone", "x": 9 }])).phone["about"].clone(); assert_eq!((q.x, q.s, q.r), (9.0, m.s, m.r));
}
#[test] fn of_an_operation_that_was_not_done_only_that_is_said() {
    let e = ops(&doc(), json!([{ "do": "say", "slot": "title", "text": format!("\t{}", "x".repeat(LETTERS + 1)) }, { "do": "link", "title": "a\tb", "url": "nowhere" }, { "do": "song", "title": "a\tb", "url": "nowhere" }])); assert_eq!((told_of(&e), e.done.len()), (vec![(0, How::Refused, ""), (1, How::Refused, ""), (2, How::Refused, "")], 0));
}
/// A stamp of the card is the sticker of its month with the month written on it; anything else on a sticker is not one.
#[test] fn a_stamp_is_the_sticker_of_its_month() {
    let t = |of: &str, text: &str| Thing { kind: Kind::Sticker, of: of.into(), text: text.into(), ..Thing::default() }; assert_eq!(t("moon", "2026-12").stamped(), Some((2026, 12)));
    for (of, text) in [("moon", ""), ("moon", "2026-11"), ("bow", "2026-12"), ("moon", "2026-13"), ("moon", "2026-00"), ("moon", "+026-12"), ("moon", "26-12"), ("moon", "2026-+1"), ("moon", "ธ.ค. 69")] { assert_eq!(t(of, text).stamped(), None, "{of} {text}"); }
    assert_eq!(Thing { photo: "/media/x".into(), ..t("moon", "2026-12") }.stamped(), None); assert_eq!(Thing { kind: Kind::Words, ..t("moon", "2026-12") }.stamped(), None); let mut of: Vec<_> = (1..=12).map(|m| stamp(m).expect("each month has one").id).collect(); of.sort(); of.dedup(); assert_eq!(of.len(), 12); assert!(stamp(0).is_none());
}
#[test] fn something_falls_over_a_page_that_can_fall() {
    let e = ops(&Page { id: "2007".into(), ..Page::default() }, json!([{ "do": "fall", "of": "rose" }])); assert!(e.wrong.is_empty()); assert_eq!(e.doc.fall, "rose"); assert_eq!(Page::read(&serde_json::from_str(&e.doc.json()).expect("json"), false).0, e.doc); assert!(tell(&e.doc).contains("a pink rose"));
    for of in ["lace", "candle", "nothing"] { let e = ops(&e.doc, json!([{ "do": "fall", "of": of }])); assert_eq!(e.wrong.len(), 1, "{of}"); assert!(e.wrong[0].why.contains("butterfly")); assert_eq!(e.doc.fall, "rose"); }
    assert_eq!(ops(&e.doc, json!([{ "do": "fall" }])).doc.fall, ""); assert!(!Page::default().json().contains("fall"));
}
