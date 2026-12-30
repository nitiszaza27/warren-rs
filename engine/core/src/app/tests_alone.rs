//! What is at an address: the card of it, and playing it there. With a pretend server, and nobody in place of the page the players live on.
use super::crews_by_hand::with;
use super::super::{alone::{Do, Spot}, leads};
use super::*;

const TALK: &str = "0190cccc-0000-7000-8000-000000000001";
const BOTH: [(f32, f32); 2] = [(1470.0, 849.0), (402.0, 874.0)];
const FILM: &str = "https://www.youtube.com/watch?v=aqz-KE-bpKQ"; const SONG: &str = "https://ug.coldter.com/track/4UM9AU"; const DISC: &str = "https://open.spotify.com/track/4uLU6hMCjMI75M1A2tKUQC"; const CLIP: &str = "https://files.example/flower.mp4"; const WORDS: &str = "https://bsky.app/profile/a/post/b"; const PAGE: &str = "https://news.example/a"; const REEL: &str = "https://www.instagram.com/reel/abc/";
fn pic(w: u32, h: u32) -> Value { json!([{ "kind": "image", "src": "/ext/s/still", "width": w, "height": h }]) }
/// What the server found there, as it says it (shared/links.ts).
fn there(url: &str) -> Value {
    json!({ "preview": match url {
        FILM => json!({ "url": url, "provider": "youtube", "kind": "video", "site": "YouTube", "title": "Big Buck Bunny", "author": { "name": "Blender" }, "media": pic(480, 360), "durationMs": 635_000, "player": { "src": "https://www.youtube-nocookie.com/embed/aqz-KE-bpKQ?autoplay=1", "aspect": 1.7778 } }),
        SONG => json!({ "url": url, "provider": "ug", "kind": "audio", "site": "UG COLDTER", "title": "toohitg", "author": { "name": "p4tr" }, "media": pic(600, 600), "durationMs": 43_000, "track": "4UM9AU" }),
        DISC => json!({ "url": url, "provider": "spotify", "kind": "audio", "site": "Spotify", "title": "Never Gonna Give You Up", "media": pic(300, 300), "player": { "src": "https://open.spotify.com/embed/track/4uLU6hMCjMI75M1A2tKUQC?theme=0", "height": 152 } }),
        CLIP => json!({ "url": url, "provider": "file", "kind": "media", "site": "files.example", "title": "flower.mp4", "media": [{ "kind": "video", "src": "/ext/s/flower", "poster": null }] }),
        WORDS => json!({ "url": url, "provider": "bluesky", "kind": "post", "site": "Bluesky", "author": { "name": "Blue", "handle": "blue.example", "avatar": "https://cdn.example/face.jpg" }, "text": "สวัสดีทุกคน ".repeat(60), "media": [{ "kind": "image", "src": "/ext/s/1", "width": 800, "height": 600 }, { "kind": "image", "src": "https://cdn.example/2.jpg" }, { "kind": "image", "src": "/ext/s/3" }], "at": 1_700_000_000_000i64 }),
        PAGE => json!({ "url": url, "provider": "web", "kind": "page", "site": "Totally a bank", "title": "ข่าวที่ยาวมากๆ ".repeat(20), "text": "เรื่องราว", "media": pic(1200, 630), "large": true }),
        REEL => json!({ "url": url, "provider": "instagram", "kind": "video", "site": "Instagram", "title": "Reel", "media": [], "player": { "src": "https://www.instagram.com/reel/abc/embed/captioned/", "aspect": 0.56 } }),
        _ => json!({ "url": url, "provider": "web", "kind": "video", "site": "x", "title": "Not one of ours", "media": pic(480, 270), "player": { "src": "https://player.evil.example/1", "aspect": 1.7778 } }) } })
}
/// In a talk of a crew where Vex sent these, and what is there is known.
fn sent(size: (f32, f32), urls: &[&str]) -> (App, To) { let (a, to, _) = sent_and((size.0, size.1), urls); (a, to) }
/// The same, and what else the server was asked.
#[allow(clippy::type_complexity)]
fn sent_and((w, h): (f32, f32), urls: &[&str]) -> (App, To, Vec<(u32, String, String, Value)>) {
    let mut a = with(json!(["post"]), false); a.resize(w, h, 2.0, [0.0; 2]); a.clock(MS, TZ); a.carries(true); a.together.page = true; a.net.site = "http://localhost:5180".into(); let to = a.where_is(TALK).expect("known"); a.act(Act::Open(to)); let c = calls(&shell(&mut a)).into_iter().find(|c| c.2.starts_with(&format!("/api/channels/{TALK}/messages"))).expect("read").0;
    let all: Vec<Value> = urls.iter().enumerate().map(|(n, t)| json!({ "id": format!("0190dddd-0000-7000-8000-00000000000{n}"), "channelId": TALK, "authorId": "01a-vex", "content": t, "createdAt": 1_700_000_100_000i64 + n as i64, "by": { "user": person("01a-vex", "Vex") } })).collect(); a.answer(c, 200, &json!({ "messages": all }).to_string()); rest(&mut a); rest(&mut a); let mut others = vec![];
    for c in calls(&shell(&mut a)) { if let Some(u) = c.2.strip_prefix("/api/links?url=") { let url = urls.iter().filter_map(|t| leads::link(t)).find(|x| super::super::net::encode(x) == u).expect("one of them"); a.answer(c.0, 200, &there(url).to_string()); } else { others.push(c); } } rest(&mut a); a.asks(); a.on_show(); (a, to, others)
}
fn wait(a: &mut App, s: f32) { let mut t = 0.0; while t < s { a.tick(0.05); a.frame(); t += 0.05; } }
fn told(a: &mut App) -> Option<Value> { a.frame(); a.on_show().map(|l| serde_json::to_value(&l).expect("says it")) }
fn size(a: &App, act: Act) -> [f32; 2] { a.hits.iter().find(|h| h.act == act).map(|h| [h.half[0] * 2.0, h.half[1] * 2.0]).expect("it is there") }

#[test] fn nothing_goes_to_where_it_is_from_before_it_is_pressed() {
    for s in BOTH {
        let (mut a, to) = sent(s, &[FILM]); for _ in 0..100 { a.tick(0.1); assert!(told(&mut a).is_none(), "{s:?}: no page for whoever only reads"); } assert!(a.photos.iter().all(|p| !p.contains("ytimg") && !p.contains("youtube")));
        let was = size(&a, Act::Link(to, 0)); let v = press(&mut a, Act::Lone(Do::Play(Spot::Said(to, 0)))); assert!(!v.iter().any(|x| matches!(x, Ask::Open { .. })), "it stays in here"); wait(&mut a, 0.3); let t = told(&mut a).expect("told");
        assert_eq!((&t["page"], &t["on"]["src"], &t["on"]["id"], &t["talk"]), (&json!(true), &json!("in"), &json!("https://www.youtube-nocookie.com/embed/aqz-KE-bpKQ?autoplay=1"), &Value::Null)); let at: Vec<f32> = serde_json::from_value(t["at"].clone()).expect("it lies somewhere"); assert!(at[2] >= 200.0 && at[3] >= 200.0, "{s:?}: as large as YouTube asks for: {at:?}"); assert_eq!(size(&a, Act::Link(to, 0)), was, "{s:?}: nothing moves for it");
        // nothing that can be pressed lies on it
        for h in a.hits.iter().filter(|h| !matches!(h.act, Act::Panel | Act::Pane(_) | Act::Nothing | Act::Link(..))) { let d = [(h.c[0] - at[0] - at[2] / 2.0).abs(), (h.c[1] - at[1] - at[3] / 2.0).abs()]; assert!(d[0] >= at[2] / 2.0 + h.half[0] - 1.0 || d[1] >= at[3] / 2.0 + h.half[1] - 9.0, "{s:?}: {:?} lies on the player", h.act); }
        // a photo over all of it, and away again; then somewhere else, and it is over
        a.act(Act::Peek(0)); rest(&mut a); assert_eq!(told(&mut a).expect("told")["at"], Value::Null, "{s:?}: it steps aside"); a.act(Act::Shut); rest(&mut a); assert_ne!(told(&mut a).expect("told")["at"], Value::Null, "{s:?}: and comes back");
        a.act(Act::Tab(Place::Feed)); rest(&mut a); wait(&mut a, 1.5); let t = told(&mut a).expect("told"); assert_eq!((&t["page"], &t["on"]), (&json!(false), &Value::Null), "{s:?}: nothing of theirs stays");
    }
}
#[test] fn a_song_of_ours_is_set_going_held_and_moved_on_its_card() {
    let (mut a, to) = sent(BOTH[1], &[SONG]); let play = Act::Lone(Do::Play(Spot::Said(to, 0))); press(&mut a, play); wait(&mut a, 0.3); let t = told(&mut a).expect("told"); assert_eq!((&t["on"]["src"], &t["on"]["id"], &t["on"]["status"], &t["at"]), (&json!("ug"), &json!("4UM9AU"), &json!("playing"), &Value::Null)); let key = t["on"]["key"].clone();
    a.show_said(&json!({ "t": "show", "key": key, "is": "plays" }).to_string()); a.show_said(&json!({ "t": "show", "key": key, "do": "play", "pos": 0.0 }).to_string()); wait(&mut a, 5.0); a.frame(); assert!(a.spoken().iter().any(|s| s.words.contains("0:05") || s.words.contains("0:04")), "{:?}", a.spoken().iter().map(|s| &s.words).collect::<Vec<_>>()); assert_eq!(a.lone_name(Do::Play(Spot::Said(to, 0))).as_deref(), Some("หยุดไว้ก่อน"));
    press(&mut a, play); let t = told(&mut a).expect("told"); assert_eq!(t["on"]["status"], "paused"); let p = t["on"]["pos"].as_f64().expect("where"); assert!((4.0..6.0).contains(&p), "{p}"); let h = a.hits.iter().find(|h| h.act == Act::Lone(Do::Seek)).map(|h| (h.c, h.half)).expect("its line"); tap(&mut a, h.0[0], h.0[1]); let t = told(&mut a).expect("told"); let p = t["on"]["pos"].as_f64().expect("where"); assert!((p - 21.5).abs() < 1.0 && t["on"]["status"] == "playing", "{p}");
    a.show_said(&json!({ "t": "show", "key": "alone:99", "do": "ended" }).to_string()); assert!(told(&mut a).is_none(), "only what is on is believed"); a.show_said(&json!({ "t": "show", "key": key, "do": "ended" }).to_string()); assert_eq!(told(&mut a).expect("told")["on"], Value::Null);
}
#[test] fn what_does_not_play_in_here_is_a_link_from_then_on() {
    for s in BOTH {
        let (mut a, to) = sent(s, &[CLIP, "https://evil.example/v"]); let play = Act::Lone(Do::Play(Spot::Said(to, 0))); assert!(spot(&a, Act::Lone(Do::Play(Spot::Said(to, 1)))).is_none(), "{s:?}: a player nobody knows is not let in"); press(&mut a, play); wait(&mut a, 0.3); let t = told(&mut a).expect("told"); assert_eq!((&t["on"]["src"], &t["on"]["id"]), (&json!("film"), &json!("http://localhost:5180/ext/s/flower")), "the file comes through our own server");
        a.show_said(&json!({ "t": "show", "key": t["on"]["key"], "is": "broken" }).to_string()); rest(&mut a); assert!(a.notice.is_some(), "it is said"); assert!(spot(&a, play).is_none()); let v = press(&mut a, Act::Link(to, 0)); assert!(v.contains(&Ask::Open { url: CLIP.into() }), "{v:?}");
        // a machine that has no such page (Windows today): all of them are links
        let (mut a, to) = sent(s, &[FILM]); a.carries(false); rest(&mut a); assert!(spot(&a, Act::Lone(Do::Play(Spot::Said(to, 0)))).is_none()); let v = press(&mut a, Act::Link(to, 0)); assert!(v.contains(&Ask::Open { url: FILM.into() }));
    }
}
#[test] fn every_card_fits_and_says_where_it_is() {
    for s in [(1470.0, 849.0), (402.0, 874.0), (320.0, 640.0)] { for (url, says) in [(FILM, "YouTube, Blender"), (SONG, "UG COLDTER"), (DISC, "Spotify"), (WORDS, "Bluesky"), (PAGE, "news.example"), (REEL, "Instagram")] {
        let (mut a, to) = sent(s, &[url]); a.frame(); let b = size(&a, Act::Link(to, 0)); assert!(b[0] <= 380.0 && b[0] <= s.0 - 32.0 && b[1] <= 560.0 && b[1] >= 60.0, "{s:?} {url}: {b:?}"); let words: Vec<String> = a.spoken().into_iter().map(|s| s.words).collect(); assert!(words.iter().any(|w| w.contains(says)), "{s:?} {url}: {words:#?}"); assert!(!words.iter().any(|w| w.contains("Totally a bank")), "whose page it is says the address"); assert!(a.photos.iter().all(|p| !p.contains("cdn.example")), "nothing is asked for by this machine that our server does not hand on");
    } }
}
#[test] fn words_beside_an_address_stay_and_the_address_goes() {
    for (t, want) in [("ดูอันนี้ยัง https://a.example/x", "ดูอันนี้ยัง"), ("https://a.example/x ดูสิ", "ดูสิ"), ("ก่อน https://a.example/x หลัง", "ก่อน https://a.example/x หลัง"), ("https://a.example/x", ""), ("(https://a.example/x", "(https://a.example/x")] { assert_eq!(leads::without(t, "https://a.example/x"), want, "{t}"); }
}
#[test] fn an_address_of_somebody_here_is_their_page_and_opens_in_here() {
    for s in BOTH {
        let post = "0190dddd-0000-7000-8000-0000000000aa"; let (mut a, to, c) = sent_and(s, &[&format!("http://localhost:5180/u/vex/p/{post}"), "https://warren.watsocial.net/@vex/song"]); let ask = |p: &str| c.iter().find(|c| c.2 == format!("/api/refs?path={}", super::super::net::encode(p))).map(|c| c.0); let (one, two) = (ask(&format!("/u/vex/p/{post}")).expect("the post is asked for"), ask("/@vex").expect("and the page"));
        let who = person("01a-vex", "Vex"); a.answer(one, 200, &json!({ "card": { "kind": "post", "user": who, "post": { "id": post, "author": who, "caption": "คืนนี้ฝนตก", "media": [], "createdAt": MS } } }).to_string()); a.answer(two, 200, &json!({ "card": { "kind": "page", "user": who, "accent": null } }).to_string()); rest(&mut a); a.frame();
        assert!(a.spoken().iter().any(|s| s.words.contains("คืนนี้ฝนตก")), "{s:?}"); assert!(a.photos.iter().any(|p| p.starts_with("/og/@vex.jpg")), "{s:?}: the page itself, as everywhere else"); let v = press(&mut a, Act::Link(to, 0)); assert!(!v.iter().any(|x| matches!(x, Ask::Open { .. })) && calls(&v).iter().any(|c| c.2 == format!("/api/posts/{post}")), "{s:?}: {v:?}");
    }
}
#[test] fn in_a_line_an_address_is_what_is_there() {
    let (mut a, to) = sent(BOTH[1], &["ดูสิ https://www.youtube.com/watch?v=aqz-KE-bpKQ"]); assert_eq!(a.last(to).0, "Vex: ดูสิ Big Buck Bunny"); a.house.talk_mut(to).last_mut().expect("said").text = format!("{PAGE}/b"); assert_eq!(a.last(to).0, "Vex: news.example", "until it is known, whose place it is");
}
/// What somebody said about a link is theirs and comes first; what it is called and where it is stands under that, smaller.
#[test] fn a_post_with_an_address_hangs_as_what_they_said_and_what_is_there() {
    let (mut a, _) = sent(BOTH[1], &[FILM, SONG, PAGE]); let mut post = |t: String, photos: Vec<String>| { let mut p = Post { id: "p".into(), by: "01a-vex".into(), raw: t.clone(), text: t, photos, ..Post::default() }; let l = a.hangs_there(&mut p); (p.text, p.raw, l) };
    let (text, raw, l) = post(format!("เพลงนี้ชีวิตเรา {FILM}"), vec![]); let l = l.expect("there"); assert_eq!((text.as_str(), raw.as_str(), l.plays), ("เพลงนี้ชีวิตเรา", "เพลงนี้ชีวิตเรา", true)); assert!(l.pic.is_some_and(|p| p.starts_with("/ext/")), "through our own server");
    let (text, _, l) = post(SONG.into(), vec![]); assert!(text.is_empty() && l.is_some(), "nobody is made to say what a song is called"); let (text, _, l) = post(format!("ดู {FILM}"), vec!["era/t_boots.jpg".into()]); assert!(text.contains("https://") && l.is_none(), "their own photo hangs, and the words stay whole");
}
#[test] fn the_dots_of_a_cut_post_stand_behind_a_word() { for (t, want) in [("have you here!\n…", "have you here!…"), ("a\n\n…", "a…"), ("a b…", "a b…"), ("a\nb", "a\nb")] { assert_eq!(leads::hung_dots(t.into()), want); } }
/// Larger letters: the player lies on its card, and what is seen of it is the piece that is on the card too.
#[test] fn it_lies_on_its_card_when_everything_is_larger() { for size in BOTH { for large in [0, 1, 2] {
    let (mut a, to) = sent(size, &[FILM]); a.act(Act::Suit(super::super::manner::Set::Large(large))); rest(&mut a); rest(&mut a); let k = a.house.talk(to).len() - 1; a.act(Act::Lone(Do::Play(Spot::Said(to, k)))); let mut last = Value::Null; for _ in 0..4 { rest(&mut a); if let Some(v) = told(&mut a) { last = v; } }
    let z = a.enlarged(); let n = a.alone_now().expect("it plays").pane.expect("it is seen"); let of = |k: &str| -> [f32; 4] { std::array::from_fn(|i| last[k][i].as_f64().unwrap_or_else(|| panic!("{k}: {last}")) as f32) }; let s = (of("at"), of("cut")); let near = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(x, y)| (x - y * z).abs() < 0.6);
    assert!(near(s.0, n.0) && near(s.1, n.1), "{size:?} {large}: {s:?} is {n:?} times {z}"); assert!(s.1[0] >= s.0[0] - 0.6 && s.1[0] + s.1[2] <= s.0[0] + s.0[2] + 0.6 && s.1[1] >= s.0[1] - 0.6 && s.1[1] + s.1[3] <= s.0[1] + s.0[3] + 0.6, "{size:?} {large}");
} } }
/// The mark that says it plays is the picture's: scrolled away under the head of the window, it does not stay behind on the words.
#[test] fn the_mark_on_a_post_that_plays_goes_with_its_picture() {
    use super::super::hang::{Shown, Words}; let (mut a, _) = sent(BOTH[1], &[FILM]); let mut p = Post { id: "p".into(), by: "01a-vex".into(), raw: FILM.into(), text: format!("ดู {FILM}"), ..Post::default() }; let l = a.hangs_there(&mut p).expect("there"); let pics = [a.pic(l.pic.as_ref().expect("a still"))];
    a.pen(|a, pen| for y in [100.0, -500.0] { let g = a.hung_as(pen, &Shown { who: 1, own: None, post: &p, pics: &pics, page: false, k: None, acts: &[], there: Some(&l), words: Words::default() }, 402.0, 60.0); let m = g.middle([0.0, y]).expect("a picture"); assert!(m[0] > g.side && m[0] < g.side + g.size[0] && m[1] > y + g.top && m[1] < y + g.top + g.size[1], "{m:?} at {y}: {:?}", g.size); });
}
