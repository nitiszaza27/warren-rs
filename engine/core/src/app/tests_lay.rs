//! What lies on a story, by hand and over the line.
use super::*;
use super::super::{over::Over, pick::{For, Picked, Tab}, tale_lay::{lays_in, placed, sticker_at, wash, within, Cut, Do, DOOR, DOTS, HOLD, OFFERED}};
use crate::{data::{Lay, Story}, words};

fn begin(w: f32, h: f32) -> App { let mut a = inside(); a.resize(w, h, 2.0, [0.0; 2]); a.act(Act::NewStory); rest(&mut a); a }
fn lays(a: &App) -> Vec<Lay> { let Some(Over::Make(m)) = &a.over else { panic!("no window") }; a.lays_now(m) }
/// A place on the story, 0 to 1 of it.
fn at(a: &App, x: f32, y: f32) -> [f32; 2] { let q = a.easel_at().0; [q[0] + q[2] * x, q[1] + q[3] * y] }
fn put_out(a: &mut App) -> Value { a.asks(); let n = a.house.stories.len(); a.act(Act::Publish); assert_eq!(a.house.stories.len(), n + 1, "{:?}", a.notice); loop { let asks = a.asks(); if let Some(c) = calls(&asks).into_iter().find(|c| c.2 == "/api/stories" && c.1 == "POST") { return c.3; } let up: Vec<u32> = asks.iter().filter_map(|k| if let Ask::Upload { id, .. } = k { Some(*id) } else { None }).collect(); assert_eq!(up.len(), 1, "one after the other: {asks:?}"); a.answer(up[0], 200, &format!(r#"{{"upload":{{"id":"up-{}"}}}}"#, up[0])); } }

#[test] fn words_are_carried_turned_and_made_larger_and_lie_there_for_everybody() {
    for (w, h) in [(1440.0, 860.0), (402.0, 874.0), (320.0, 568.0)] {
        let mut a = begin(w, h); a.typed("ไปทะเลกัน", false); a.is_typing(false); a.live = ""; rest(&mut a); let mid = a.easel_at().1[0]; let q = a.easel_at().0; assert!((q[2] / q[3] - 9.0 / 16.0).abs() < 0.02, "{w}: {q:?}"); assert!((mid[0] - q[0] - q[2] / 2.0).abs() < 1.0);
        let to = at(&a, 0.3, 0.2); drag(&mut a, mid, to); let l = lays(&a)[0].clone(); assert!((l.x - 0.3).abs() < 0.03 && (l.y - 0.2).abs() < 0.03, "{w}: {l:?}"); assert_eq!(l.text, "ไปทะเลกัน"); assert_eq!(a.lay_chosen(Do::Take(0)), true);
        // the corner: twice as far from its middle, and a quarter round
        let (c, p) = (a.easel_at().1[0], spot(&a, Act::Lay(Do::Turn)).expect("its corner")); let d = [p[0] - c[0], p[1] - c[1]]; drag(&mut a, p, [c[0] - d[1] * 1.6, c[1] + d[0] * 1.6]); let t = lays(&a)[0].clone(); assert!((t.r - 90.0).abs() < 1.0 && (t.s / l.s - 1.6).abs() < 0.12, "{w}: {t:?}");
        // the middle holds on to it
        let c = a.easel_at().1[0]; let to = at(&a, 0.506, 0.502); drag(&mut a, c, to); let m = lays(&a)[0].clone(); assert_eq!((m.x, m.y), (0.5, 0.5));
        let b = put_out(&mut a); let o = &b["overlay"]["layers"][0]; assert_eq!((o["type"].as_str(), o["x"].as_f64(), o["y"].as_f64(), o["text"].as_str(), &o["bg"]), (Some("text"), Some(0.5), Some(0.5), Some("ไปทะเลกัน"), &Value::Null)); assert!((o["rotation"].as_f64().expect("turned") - 90.0).abs() < 1.0);
        // it comes back the same
        let back = lays_in(&b["overlay"]); assert_eq!(back.len(), 1); assert!((back[0].s - m.s).abs() < 0.001 && back[0].plate == "none");
    }
}
#[test] fn beside_the_words_new_ones_begin_and_each_has_the_field_when_it_is_pressed() {
    let mut a = begin(1440.0, 860.0); a.typed("หนึ่ง", false); rest(&mut a); let p = at(&a, 0.3, 0.2); tap(&mut a, p[0], p[1]); assert_eq!(a.text("story"), ""); a.typed("สอง", false); rest(&mut a); let v = lays(&a); assert_eq!(v.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["หนึ่ง", "สอง"]); assert!((v[1].x - 0.3).abs() < 0.02 && (v[1].y - 0.2).abs() < 0.02);
    let one = a.easel_at().1[0]; tap(&mut a, one[0], one[1]); assert_eq!(a.text("story"), "หนึ่ง"); a.act(Act::Hand(hands::Do::Look(Some(0)))); rest(&mut a); a.typed("หนึ่งใหม่", false); let two = a.easel_at().1[1]; tap(&mut a, two[0], two[1]); assert_eq!(a.text("story"), "สอง"); let v = lays(&a); assert!(v[0].text.starts_with('[') && words::plain(&v[0].text) == "หนึ่งใหม่", "{v:?}"); assert_eq!(v[1].text, "สอง", "the way one is written is not the way of the other");
    // closed and opened again, all of it is there; and nothing that was begun and left empty is
    let p = at(&a, 0.8, 0.9); tap(&mut a, p[0], p[1]); tap(&mut a, p[0], p[1]); let n = lays(&a).len(); assert_eq!(n, 3); a.act(Act::Shut); rest(&mut a); a.act(Act::NewStory); rest(&mut a); let v = lays(&a); assert_eq!(v.iter().filter(|l| l.there()).count(), 2); let b = put_out(&mut a); assert_eq!(b["overlay"]["layers"].as_array().map(Vec::len), Some(2)); let s = a.house.stories.last().expect("up").clone(); assert_eq!(s.text, "หนึ่งใหม่\nสอง");
}
#[test] fn stickers_emoji_and_gifs_lie_on_it_and_what_was_taken_off_comes_back() {
    for (w, h) in [(1440.0, 860.0), (402.0, 874.0)] {
        let mut a = begin(w, h); a.add_photo("my-1#0.5625"); rest(&mut a); a.is_typing(false); press(&mut a, Act::Pick(super::super::pick::Do::Open(For::Tale, Tab::Things))); let k = warren_page::stickers().iter().position(|s| s.id == "moon").expect("there is one"); press(&mut a, Act::Lay(Do::Stick(k))); a.picked_for_tale(Picked::Emoji("😭".into())); a.picked_for_tale(Picked::Gif(crate::data::Gif { id: "x".into(), title: String::new(), url: "https://media.giphy.com/media/x/giphy.mp4".into(), still: "https://media.giphy.com/media/x/giphy_s.gif".into(), w: 480, h: 270 })); rest(&mut a);
        let v = lays(&a); assert_eq!(v.iter().filter(|l| l.there()).count(), 3); let here: Vec<[f32; 2]> = a.easel_at().1; for (x, l) in here.iter().zip(&v).filter(|p| p.1.there()) { assert!(within(a.easel_at().0, *x), "{w}: {l:?}"); }
        assert!(a.flicks().iter().any(|c| c.url.ends_with("giphy.mp4") && !c.loud), "{w}: it goes round: {:?}", a.flicks());
        let gif = v.iter().position(|l| !l.gif.is_empty() && l.gif.starts_with("https")).expect("it"); assert!(a.lay_chosen(Do::Take(gif)), "what was put on it last is what is in hand"); press(&mut a, Act::Lay(Do::Under)); assert!(lays(&a)[0].gif.starts_with("https"), "{w}: behind the others"); press(&mut a, Act::Lay(Do::Off)); assert_eq!(lays(&a).iter().filter(|l| l.there()).count(), 2); a.act(Act::Desk(super::super::account::Do::Undo)); rest(&mut a); assert!(lays(&a)[0].gif.starts_with("https"));
        let b = put_out(&mut a); let l = b["overlay"]["layers"].as_array().expect("some").clone(); assert_eq!(l.iter().map(|l| l["type"].as_str().unwrap_or("")).collect::<Vec<_>>(), ["gif", "gif", "emoji"]); assert_eq!((l[1]["gifUrl"].as_str(), l[1]["gifPoster"].as_str()), (Some("/door/moon.webp"), None)); assert!((l[0]["gifWidth"].as_f64().unwrap_or(0.0) / l[0]["gifHeight"].as_f64().unwrap_or(1.0) - 480.0 / 270.0).abs() < 0.02);
        // whoever goes away and comes back has them too
        let s = a.house.stories.last().expect("up").clone(); let again: Story = serde_json::from_str(&serde_json::to_string(&s).expect("said")).expect("read"); assert_eq!(again.lays, s.lays);
    }
}
#[test] fn two_fingers_turn_and_grow_what_is_between_them() {
    let mut a = begin(402.0, 874.0); a.touch.on = true; a.typed("ฮัลโหล", false); a.is_typing(false); a.live = ""; rest(&mut a); let c = a.easel_at().1[0]; let was = lays(&a)[0].clone(); a.down(c[0] - 30.0, c[1]); assert!(a.pinch([c[0] - 30.0, c[1]], [c[0] + 30.0, c[1]])); for i in 0..=10 { let k = 30.0 + 3.0 * i as f32; assert!(a.pinch([c[0] - k, c[1] + 20.0], [c[0] + k, c[1] + 20.0])); a.tick(0.016); a.frame(); } a.up(); rest(&mut a); let l = lays(&a)[0].clone(); let s = placed(&was, false).s; assert!((l.s / s - 2.0).abs() < 0.05, "{l:?}"); assert!(l.y > 0.5 && l.x == 0.5); assert_eq!(a.text("story"), "ฮัลโหล");
}
#[test] fn a_film_goes_out_with_its_still_and_time_waits_for_it() {
    let mut a = begin(402.0, 874.0); a.add_clip("my-1", 0.5625, 8.0, "my-1.mp4", false); rest(&mut a); a.asks(); a.act(Act::Publish); let mut keys = vec![]; let b = loop { let asks = a.asks(); if let Some(c) = calls(&asks).into_iter().find(|c| c.2 == "/api/stories" && c.1 == "POST") { a.answer(c.0, 201, &json!({ "story": { "id": long(900) } }).to_string()); break c.3; } for k in &asks { if let Ask::Upload { id, key, kind, .. } = k { assert_eq!(kind, "story"); keys.push(key.clone()); let id = *id; a.answer(id, 200, &format!(r#"{{"upload":{{"id":"up-{id}"}}}}"#)); } } }; assert_eq!(keys, ["my-1.mp4", "my-1"], "the film, and then its picture"); assert_eq!(b["kind"], "video"); assert!(b["still"].is_string() && b["uploadId"].is_string() && b["still"] != b["uploadId"]);
    // it is opened: time goes by with the film and not without it
    let k = a.house.stories.len() - 1; a.over = None; a.is_typing(false); a.act(Act::Story(0)); rest(&mut a); assert_eq!(a.showing(), Some(k)); let t = |a: &App| if let Some(Over::Story(r)) = &a.over { r.t } else { 9.0 }; assert_eq!(t(&a), 0.0, "it has not begun yet"); let id = a.clip().expect("it is played").id; assert_eq!(a.clip().and_then(|c| c.at), Some(0.0)); for _ in 0..120 { a.clip_goes(id); a.tick(1.0 / 60.0); a.frame(); } assert!((t(&a) - 0.25).abs() < 0.03, "two seconds of eight: {}", t(&a));
}
#[test] fn what_the_old_website_makes_is_the_same_thing_here() {
    let v = lays_in(&json!({ "layers": [{ "id": "a", "type": "text", "x": 0.2, "y": 0.9, "scale": 2, "rotation": -12, "text": "hi [blink]you[/blink]", "font": "gothic", "color": "#FF2A6D", "bg": null, "align": "left" }, { "id": "b", "type": "text", "x": 0.5, "y": 0.5, "scale": 1, "rotation": 0, "text": "plain", "color": "#ffffff", "bg": "#FFE600", "font": "system" }, { "id": "c", "type": "gif", "x": 0.1, "y": 0.1, "scale": 1, "rotation": 0, "gifUrl": "/door/fly1.webp" }, { "id": "d", "type": "what", "x": 0, "y": 0 }] }));
    assert_eq!(v.len(), 3); assert_eq!(words::plain(&v[0].text), "hi you"); assert!(v[0].text.contains("[font=gothic]") && v[0].text.contains("[color=#ff2a6d]") && v[0].text.contains("[blink]"), "{}", v[0].text); assert_eq!((v[0].side.as_str(), v[0].plate.as_str(), v[1].plate.as_str(), v[1].text.as_str()), ("left", "none", "#ffe600", "plain")); assert_eq!(sticker_at(&v[2].gif).map(|s| s.id), Some("butterfly")); assert!((v[2].shape - 1.0).abs() > 0.001, "a sticker knows its own shape");
    let (d, c) = wash("linear-gradient(160deg, #ff2a6d 0%, #0b0b0d 60%, #05d9e8)").expect("three colours"); assert_eq!(c.len(), 3); assert!(d[1] > 0.9 && d[0] > 0.3); assert_eq!(wash("#111").map(|w| w.1.len()), Some(1)); assert!(wash("").is_none());
    // every sticker the app has is one the website finds
    // what is offered is something the website finds
    for o in OFFERED { assert!(DOOR.iter().any(|d| d.0 == o.0) && warren_page::sticker(o.0).is_some(), "{}", o.0); }
}
#[test] fn a_very_narrow_or_wide_photo_is_all_there_while_it_is_made() {
    for (k, whole) in [(0.25f32, true), (4.0, true), (0.5625, false), (0.75, false)] {
        let mut a = begin(402.0, 874.0); a.add_photo("my-7"); rest(&mut a); let p = a.pic("my-7"); a.got(p, 1000.0 * k, 1000.0); rest(&mut a); let of: Vec<f32> = a.frame().iter().flat_map(|s| s.items.iter()).filter(|i| i.pic == p).map(|i| i.quad.b[0] / i.quad.b[1]).collect(); assert_eq!(of.len(), if whole { 2 } else { 1 }, "{k}: {of:?}"); assert!((of[0] - 0.5625).abs() < 0.004, "it is as high as it will be: {of:?}"); if whole { assert!((of[1] / k - 1.0).abs() < 0.02, "{k}: {of:?}"); }
    }
}
/// How wide and high the picture in this file is.
fn dots(id: &str) -> [u32; 2] { let art = warren_page::sticker(id).expect("a sticker").art; let f = std::fs::read(format!("{}/../eras/art/{}", env!("CARGO_MANIFEST_DIR"), art.strip_prefix("era/").unwrap_or(art))).expect("its picture"); let n = |k: usize| u32::from_be_bytes([f[k], f[k + 1], f[k + 2], f[k + 3]]); assert_eq!(&f[1..4], b"PNG", "{id}"); [n(16), n(20)] }
#[test] fn a_sticker_is_put_down_no_larger_than_it_stays_sharp() {
    for (id, wide, cut) in OFFERED {
        assert_eq!(dots(id)[0] as f32, wide, "{id}: what is written down about it is not so");
        let mut a = begin(402.0, 874.0); a.add_photo("my-1#0.5625"); rest(&mut a); a.is_typing(false); let k = warren_page::stickers().iter().position(|s| s.id == id).expect("there"); a.act(Act::Lay(Do::Stick(k))); a.frame(); let l = lays(&a).into_iter().find(|l| !l.gif.is_empty()).expect("on it"); let w = 0.36 * l.s; assert!(w * DOTS <= wide * HOLD + 0.5, "{id}: {w} of the story, from {wide} dots"); assert!(w > 0.15, "{id}: so small that nobody sees what it is, {w}"); let half = w / l.shape / 2.0 * 9.0 / 16.0;
        match cut { Cut::Foot => assert!((l.y + half - 1.0).abs() < 0.001, "{id}"), Cut::Top => assert!((l.y - half).abs() < 0.001, "{id}"), Cut::No => assert!(l.y - half >= 0.0 && l.y + half <= 1.0, "{id}") }
    }
    // and nobody is offered another one
    let mut a = begin(1440.0, 860.0); press(&mut a, Act::Pick(super::super::pick::Do::Open(For::Tale, Tab::Things))); for (k, s) in warren_page::stickers().iter().enumerate() { if !OFFERED.iter().any(|o| o.0 == s.id) { assert!(!a.hits.iter().any(|h| h.act == Act::Lay(Do::Stick(k))), "{}", s.id); } }
}
