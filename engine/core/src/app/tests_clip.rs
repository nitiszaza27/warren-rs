//! Clips and GIFs: one plays at a time, the one that is looked at.
use super::*;

const FILM: &str = "/media/b.mp4";
fn film(id: &str, who: &str, ago: i64) -> Post { Post { id: id.into(), by: who.into(), text: "ดู".into(), photos: vec![format!("/media/{id}.jpg?w=960#0.5625~12.4~/media/{id}.mp4")], when: 1_700_000_000_000 - ago, ..Post::default() } }
fn feed(w: f32, h: f32) -> App { let mut s = sample(); s.stories.clear(); s.posts = vec![film("b", "kittie", 1000), film("c", "raven", 90_000_000)]; let mut a = open(s, w, h); a.clock(1_700_000_000_000, 420); a.front(true); a.act(Act::Tab(Place::Feed)); rest(&mut a); down(&mut a, None); a }
/// Down the page until something else plays than this.
fn down(a: &mut App, was: Option<&str>) { for _ in 0..200 { if a.clip().is_some_and(|c| Some(c.url.as_str()) != was) { return; } let (w, h) = (a.w, a.h); a.wheel(w / 2.0, h / 2.0, 0.0, -60.0, 0); stay(a, 0.4); } }
fn stay(a: &mut App, secs: f32) { for _ in 0..(secs * 60.0) as usize { a.tick(1.0 / 60.0); a.frame(); } }
#[test] fn the_address_of_a_picture_says_that_it_moves() {
    use super::super::clip::*; let k = moving("/media/x.jpg?w=960#0.5625", 12.4, FILM); assert_eq!(k, "/media/x.jpg?w=960#0.5625~12.4~/media/b.mp4"); assert_eq!((shape(&k), super::super::clip::film(&k), place(&k)), (Some(0.5625), Some((12.4, FILM)), "/media/x.jpg?w=960")); assert_eq!(shape("/media/x.jpg#1.3333"), Some(1.3333)); assert_eq!(super::super::clip::film("/media/x.jpg#1.3333"), None); assert_eq!(super::super::clip::film("kittie"), None);
    let u = net::upload(&json!({ "url": "/media/s.jpg", "contentType": "image/jpeg", "width": 720, "height": 1280, "video": { "url": FILM, "seconds": 8 } }), 960); assert_eq!(super::super::clip::film(&u), Some((8.0, FILM))); let g = net::upload(&json!({ "url": "/media/g.gif", "contentType": "image/gif", "width": 4, "height": 3 }), 960); assert_eq!(super::super::clip::film(&g), Some((0.0, "/media/g.gif"))); assert!(super::super::clip::film(&net::upload(&json!({ "url": "/media/s.jpg", "contentType": "image/jpeg", "width": 4, "height": 3 }), 960)).is_none());
}
#[test] fn the_one_looked_at_plays_and_no_other() {
    for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] {
        let mut a = feed(w, h); let first = a.clip().expect("it plays"); assert_eq!((first.url.as_str(), first.loud), ("/media/b.mp4", false), "{w}");
        down(&mut a, Some("/media/b.mp4")); assert_eq!(a.clip().map(|c| c.url), Some("/media/c.mp4".into()), "{w}");
        // never behind something else, nor when nobody looks, nor for who wants it still
        let mut a = feed(w, h); stay(&mut a, 0.5); a.act(Act::NewPost); stay(&mut a, 0.5); assert_eq!(a.clip(), None); a.act(Act::Shut); stay(&mut a, 1.0); assert!(a.clip().is_some()); a.front(false); a.frame(); assert_eq!(a.clip(), None); a.front(true); stay(&mut a, 0.5); assert!(a.clip().is_some()); a.act(Act::Quiet(2)); a.frame(); assert_eq!(a.clip(), None);
    }
}
#[test] fn its_sound_is_there_for_whoever_asks() {
    for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] { let mut a = feed(w, h); stay(&mut a, 0.5); assert!(a.spoken().iter().any(|s| s.words == "เปิดเสียงคลิป"), "{w}"); press(&mut a, Act::Loud); a.frame(); assert!(a.clip().expect("on").loud); a.tune.playing = true; assert!(!a.clip().expect("on").loud, "a song is heard"); a.tune.playing = false; press(&mut a, Act::Loud); assert!(!a.clip().expect("on").loud); a.act(Act::Post(0)); stay(&mut a, 1.0); assert_eq!(a.clip().map(|c| c.url), Some("/media/b.mp4".into()), "and where it is opened"); assert!(spot(&a, Act::Loud).is_some()); }
}
#[test] fn a_clip_goes_up_with_its_picture_and_a_gif_by_itself() {
    let mut a = inside(); a.act(Act::NewPost); a.add_clip("my-1", 0.5625, 12.4, "my-1.mp4", false); a.add_clip("my-2", 1.0, 0.0, "my-2", false); a.add_photo("my-3"); rest(&mut a); a.asks(); assert!(a.wants().iter().all(|w| !w.1.contains('#') || !w.1.starts_with("my-")));
    a.act(Act::Publish); let mut keys = vec![]; for n in 0..4 { let all = a.asks(); let u = all.iter().find_map(|x| if let Ask::Upload { id, kind, key, .. } = x { Some((*id, kind.clone(), key.clone())) } else { None }).expect("one after the other"); assert_eq!(u.1, "post"); keys.push(u.2); a.answer(u.0, 200, &json!({ "upload": { "id": format!("u{n}") } }).to_string()); }
    assert_eq!(keys, ["my-1.mp4", "my-1", "my-2", "my-3"]); let c = calls(&a.asks()); let b = &c.iter().find(|c| c.1 == "POST" && c.2 == "/api/posts").expect("the post").3; assert_eq!((&b["uploadIds"], &b["stills"]), (&json!(["u0", "u2", "u3"]), &json!({ "u0": "u1" })));
}
