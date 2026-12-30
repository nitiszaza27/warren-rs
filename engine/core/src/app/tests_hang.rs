//! What somebody puts up can be of any size and any kind: it hangs inside its frame, in every year, at every size of window.
use super::*;
use super::super::hang::{COLUMN, lay, pile, Cut, Shown, Sign};

/// "/media/x.jpg" shaped like this; few dots are said.
fn pic(n: &str, w: i64, h: i64) -> String { super::super::net::media(&format!("/media/{n}-{w}x{h}.jpg"), 960, Some((w, h))) }
/// Each a post: its photos, what was said.
fn strange() -> Vec<(&'static str, Vec<String>, String)> {
    let thai = "วันนี้ตื่นมาแล้วรู้สึกว่าอากาศดีมากเลยออกไปเดินเล่นแถวบ้านเจอแมวตัวเดิมนอนอยู่บนหลังคารถกระบะคันเก่าของลุงข้างบ้าน"; let film = "/media/f.jpg?w=960#0.4615~12.4~/media/f.mp4".to_string();
    vec![("a strip", vec![pic("a", 1080, 20_000)], String::new()), ("a strip and words", vec![pic("b", 1080, 20_000)], "อ่านให้จบนะ".into()), ("a panorama", vec![pic("c", 12_000, 700)], "พาโนรามา".into()), ("one dot wide", vec![pic("d", 1, 4000)], String::new()), ("one dot high", vec![pic("e", 4000, 1)], "เส้น".into()), ("a dot", vec![pic("f", 1, 1)], "จุด".into()), ("an old avatar", vec![pic("g", 90, 120)], String::new()),
        ("ten", [(1200, 800), (800, 1200), (400, 6000), (4000, 240), (900, 900), (1, 1), (1600, 700), (90, 120), (1, 800), (16, 16)].iter().map(|(w, h)| pic("h", *w, *h)).collect(), "ทั้งทริป".into()), ("two strips", vec![pic("i", 400, 6000), pic("j", 300, 9000)], String::new()), ("a strip and a line", vec![pic("k", 400, 6000), pic("l", 4000, 9)], String::new()), ("four", vec![pic("m", 400, 6000), pic("n", 4000, 240), pic("o", 1, 1), pic("p", 800, 1200)], String::new()),
        ("a clip and a photo", vec![film, pic("q", 1200, 800)], "คลิปกับรูป".into()), ("no shape known", vec!["/media/old.png".into()], String::new()), ("a page", vec![], format!("{thai} ").repeat(18)), ("a word without end", vec![], "a".repeat(2200)), ("a word without end under a photo", vec![pic("r", 800, 1200)], format!("https://example.com/{}", "x".repeat(500))), ("no spaces", vec![], thai.repeat(8)), ("a letter", vec![], "ค".into()), ("lines", vec![], "ก\n\n\n\n\n\n\n\nข\n".repeat(60)), ("nothing but lines", vec![], "\n\n\n".into()), ("faces", vec![], "😭".repeat(80)), ("marks on marks", vec![], format!("ผ{}ใหญ่ Z{}", "ู้้้้้้้้้้".repeat(9), "\u{337}\u{322}\u{31b}".repeat(30)))]
}

#[test] fn thrown_photos_lie_whole_on_their_cloth_in_any_window() {
    let few = |w: f32, h: f32| (w.min(h) < 240.0).then_some([w, h]);
    for w in [240.0, 300.0, 382.0, 688.0] { for most in [300.0f32, 320.0, 470.0, 580.0] { for seed in 0..40 { for z in [&[[400.0f32, 6000.0]][..], &[[400.0, 6000.0], [400.0, 6000.0]], &[[4000.0, 9.0], [1.0, 4000.0]], &[[1200.0, 800.0], [16.0, 16.0], [800.0, 1200.0]], &[[1.0, 1.0], [400.0, 6000.0], [4000.0, 240.0], [900.0, 900.0]]] {
        let shapes: Vec<f32> = z.iter().map(|z| (z[0] / z[1]).max(0.05)).collect(); let own: Vec<_> = z.iter().map(|z| few(z[0], z[1])).collect(); let (h, v) = pile(seed, &shapes, &own, [9.0, 26.0], w, most); assert_eq!(v.len(), z.len()); assert!(h <= most + 66.0 && h > 60.0);
        for (c, half, rot) in v { assert!(half[0] >= 20.0 && half[1] >= 20.0, "{z:?} {half:?}"); for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            // its paper: nine beside it, twenty six under it, in the year that has most of it
            let d = [x * (half[0] + 9.0), if y > 0.0 { half[1] + 26.0 } else { -half[1] - 9.0 }]; let p = [c[0] + d[0] * rot.cos() - d[1] * rot.sin(), c[1] + d[0] * rot.sin() + d[1] * rot.cos()]; assert!(p[0] >= -0.6 && p[0] <= w + 0.6 && p[1] >= -0.6 && p[1] <= h + 0.6, "{z:?} in {w}x{h}, seed {seed}: {p:?}"); } }
    } } } }
}
#[test] fn a_picture_by_itself_is_as_flat_as_it_is_and_no_higher_than_a_window() {
    let h = |r: f32| lay(&[r], 382.0, 560.0, true).0[1]; assert_eq!((h(2.5).round(), h(16.0).round(), h(0.0667).round()), (153.0, 119.0, 509.0));
}
#[test] fn whatever_is_put_up_hangs_inside_its_frame_in_every_year() {
    for (w, h) in [(320.0, 568.0), (402.0, 874.0), (874.0, 402.0), (1440.0, 860.0), (2200.0, 500.0)] { let mut a = open(sample(), w, h);
        for (_, by) in eras() { let i = who(&a, by); for dressed in [true, false] { let own = if dressed { a.dressy(i) } else { None }; for (what, photos, text) in strange() { for (n, hang) in ["", "", "", "", "", "pile-77", "bare-4", "aside-9", "frame-1", "sideways-x", "-"].into_iter().enumerate() {
            let post = Post { id: format!("{what}{n}"), by: by.into(), text: text.clone(), photos: photos.clone(), hang: hang.into(), ..Post::default() }; let pics: Vec<Pic> = photos.iter().map(|p| a.pic(p)).collect(); let room = if w >= 760.0 { w - 64.0 } else { w };
            a.pen(|a, pen| { let s = Shown { who: i, own: own.as_ref(), post: &post, pics: &pics, page: false, k: None, acts: &[], there: None, words: Default::default() }; let g = a.hung_as(pen, &s, room, 60.0); let why = format!("{what} ({hang}) by {by} at {w}x{h}: {:?}", g.cut);
                assert!(g.frame.iter().chain(&g.size).all(|v| v.is_finite() && *v > 0.0), "{why}"); assert!((g.frame[0] - room.min(COLUMN)).abs() < 0.6 && (g.size[0] + g.side * 2.0 - g.frame[0]).abs() < 0.6, "{why}: as wide as the column, whatever it is: {:?} {:?}", g.frame, g.size); assert!(g.size[1] <= 680.0, "{why} {:?}", g.size); assert!(g.frame[1] >= g.top + g.size[1] + 60.0, "{why}: room for what one does about it");
                if own.is_none() { assert_eq!(g.cut, Cut::Frame, "{why}"); } if (pics.len() == 1) != (g.cut == Cut::Aside) { assert!(g.cut != Cut::Aside, "{why}"); }
                let from = pen.items.len(); a.hang_it(pen, &s, &g, [0.0, 0.0], ["ชื่อยาวมากๆๆๆๆๆๆๆๆๆๆๆๆๆๆๆๆๆๆ WWWWWWWWWWWWWWWW", "3 ชม."], None, true);
                // the photos themselves: inside the frame, and one of a few dots no larger than a few dots can be
                for q in &pen.items[from..] { if let Pic::Photo(p) = q.pic && let Some(at) = pics.iter().position(|x| *x == Pic::Photo(p)) { let (c, half) = ([q.quad.a[1], q.quad.a[2]], q.quad.b); assert!(c[0] - half[0] >= -1.0 && c[0] + half[0] <= g.frame[0] + 1.0 && c[1] - half[1] >= -1.0 && c[1] + half[1] <= g.frame[1] - 58.0, "{why}: photo {at} at {c:?} {half:?} in {:?}", g.frame);
                    if photos[at].contains("-1x1.") || photos[at].contains("-16x16.") { assert!(half[0] <= 23.0 && half[1] <= 23.0, "{why}: {half:?}"); } if photos[at].contains("-90x120.") { assert!(half[0] <= 113.0 && half[1] <= 151.0, "{why}: {half:?}"); } } } });
        } } } } }
}
#[test] fn the_feed_shows_every_strange_post_and_each_can_be_opened() {
    for (w, h) in [(320.0, 568.0), (402.0, 874.0), (1440.0, 860.0)] { let mut house = sample(); house.posts.clear(); house.stories.clear(); for (n, (_, photos, text)) in strange().into_iter().enumerate() { house.posts.push(Post { id: format!("s{n}"), by: eras()[n % eras().len()].1.into(), text, photos, when: MS - 1000 - n as i64 * 90_000_000, ..Post::default() }); }
        for one in [false, true] { let mut house = house.clone(); if one { house.posts.truncate(1); } let many = house.posts.len(); let mut a = open(house, w, h); let mut seen = HashSet::new();
            for _ in 0..400 { for h in &a.hits { if let Act::Post(k) = h.act { seen.insert(k); } } let was = a.rolled(Pane::Feed); a.slide(Pane::Feed, [0.0, -120.0]); a.frame(); if a.rolled(Pane::Feed) == was { break; } }
            assert_eq!(seen.len(), many, "at {w}: {:?}", (0..many).filter(|k| !seen.contains(k)).collect::<Vec<_>>()); for k in 0..many { a.act(Act::Post(k)); shell(&mut a); rest(&mut a); assert!(a.open_post().is_some()); a.act(Act::Shut); a.frame(); } } }
}
#[test] fn a_picture_that_does_not_come_says_so_and_goes_quiet_when_it_does() {
    let mut house = sample(); house.stories.clear(); house.posts = vec![Post { id: "x".into(), by: "kittie".into(), photos: vec!["/media/gone.jpg?w=960#1.0000".into()], when: MS - 1000, ..Post::default() }]; let mut a = open(house, 402.0, 874.0); a.frame(); let n = a.wants().into_iter().find(|w| w.1.contains("gone")).expect("asked for").0;
    let says = |a: &mut App| { a.frame(); a.spoken().iter().any(|s| s.words.contains("รูปนี้ยังไม่มา")) }; assert!(!says(&mut a), "it may still come"); a.missed(n); assert!(!says(&mut a), "once is nothing"); a.missed(n); assert!(says(&mut a)); a.got(Pic::Photo(n), 900.0, 900.0); assert!(!says(&mut a));
}
#[test] fn what_the_server_says_of_a_picture_says_when_it_is_little() {
    use super::super::{clip::{grain, shape}, net::media}; let k = media("/media/a.png", 960, Some((16, 12))); assert_eq!((k.as_str(), shape(&k), grain(&k)), ("/media/a.png?w=960#1.3333x16x12", Some(1.3333), Some([16.0, 12.0]))); let k = media("/media/a.jpg", 960, Some((1200, 900))); assert_eq!((k.as_str(), grain(&k)), ("/media/a.jpg?w=960#1.3333", None));
    // one that is flat is asked for wide enough to have a height
    assert_eq!(media("/media/a.jpg", 960, Some((4000, 400))), "/media/a.jpg?w=2048#10.0000"); assert_eq!(media("/media/a.jpg", 320, Some((4000, 400))), "/media/a.jpg?w=320#10.0000"); let k = super::super::clip::moving(&media("/media/a.gif", 960, Some((88, 31))), 2.0, "/media/a.gif"); assert_eq!((shape(&k), grain(&k), super::super::clip::film(&k)), (Some(2.8387), Some([88.0, 31.0]), Some((2.0, "/media/a.gif"))));
}
#[test] fn words_that_do_not_fit_lose_only_what_the_dots_need() {
    let mut a = open(sample(), 402.0, 874.0); let ty = &mut a.kit().ty; let look = Look { size: 16.0, max: 300.0, ..Look::default() }; assert_eq!(ty.cut("บรรทัดแรก\nบรรทัดสอง\nบรรทัดสาม", None, look, 2).as_deref(), Some("บรรทัดแรก\nบรรทัดสอง..."));
    let long = "คำที่ยาวมาก ".repeat(30); let t = ty.cut(&long, None, look, 3).expect("cut"); let (_, h) = ty.measure(&t, None, look); let one = ty.measure("ก", None, look).1; assert!(h <= one * 3.2, "{h} {one}"); assert!(t.ends_with("...") && t.len() > 200);
}
/// On a wide window there was an empty half beside words, and what somebody said about a photo stood there and on its plate.
#[test] fn the_feed_is_one_column_and_says_what_was_said_once() {
    for (w, h) in [(390.0, 844.0), (760.0, 900.0), (1080.0, 800.0), (1440.0, 860.0), (2200.0, 1200.0)] { for quiet in [0, 2] {
        let mut house = sample(); house.stories.clear(); let note = |n: usize, by: &str, t: &str| Msg { id: format!("n{n}"), by: by.into(), text: t.into(), when: MS - 500 + n as i64, ..Msg::default() };
        house.posts = vec![Post { id: "w".into(), by: "raven".into(), text: "แค่คำเดียว".into(), when: MS - 1000, ..Post::default() }, Post { id: "p".into(), by: "kittie".into(), text: "ดอกไม้หลังบ้าน".into(), photos: vec![pic("a", 1200, 900)], notes: vec![note(1, "luna", "คนแรก"), note(2, "raven", "สวยมากเลย")], said: 2, when: MS - 90_000_000, ..Post::default() }];
        let mut a = open(house, w, h); a.act(Act::Quiet(quiet)); a.act(Act::Shut); a.frame(); let (from, full) = a.measure(); let mut said = HashSet::new(); let mut wide: HashMap<usize, [f32; 2]> = HashMap::new();
        for _ in 0..200 { let v = a.spoken(); for t in ["แค่คำเดียว", "ดอกไม้หลังบ้าน", "สวยมากเลย"] { let n = v.iter().filter(|s| s.words.contains(t)).count(); assert!(n <= 1, "{t} stands there {n} times at {w}"); if n == 1 { said.insert(t); } } for h in &a.hits { if let Act::Post(k) = h.act { let e = wide.entry(k).or_insert([f32::MAX, 0.0]); *e = [e[0].min(h.c[0] - h.half[0]), e[1].max(h.c[0] + h.half[0])]; } } let was = a.rolled(Pane::Feed); a.slide(Pane::Feed, [0.0, -60.0]); a.frame(); if a.rolled(Pane::Feed) == was { break; } }
        assert_eq!(said.len(), 3, "{said:?} at {w}"); let room = if w >= 760.0 { full.min(COLUMN) } else { w }; for (k, [l, r]) in &wide { assert!(r - l > room - 60.0 && r - l <= room + 1.0 && *l >= if w >= 760.0 { from } else { 0.0 } - 1.0, "post {k} at {w}: from {l} to {r}, of {room}"); } assert_eq!(wide.len(), 2);
    } }
}
/// Do two of them meet?
fn meet(a: [f32; 4], b: [f32; 4]) -> bool { a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3] }
#[test] fn no_tag_lies_on_a_word_or_on_another_tag() {
    let tag = |t: &str| Sign { icon: crate::icons::CREW, t: t.into(), act: None }; let long = "ชมรมคนรักการซ้อมดนตรีตอนตีสามหลังตลาดเก่า WWWWWWWWWWWW"; let thai = "ซ้อมวันเสาร์ บ่ายสาม ใครเอาแอมป์มาได้บ้าง";
    for (w, h) in [(320.0, 568.0), (402.0, 874.0), (1440.0, 860.0)] { let mut a = open(sample(), w, h);
        for (_, by) in eras() { let i = who(&a, by); for dressed in [true, false] { let own = if dressed { a.dressy(i) } else { None };
            for (photos, text, hang) in [(vec![], "ok", ""), (vec![], "😭😭😭", ""), (vec![], thai, ""), (vec![], &*thai.repeat(9), ""), (vec![pic("a", 800, 1200)], thai, "aside-1"), (vec![pic("a", 1000, 1000)], thai, "bare-1"), (vec![pic("a", 1200, 800)], thai, "frame-1"), (vec![pic("a", 900, 900), pic("b", 900, 900)], thai, "pile-3")] {
                for signs in [vec![], vec!["ห้องใหม่"], vec!["วง"], vec!["วง", "ห้องใหม่"], vec![long, "ห้องใหม่"]] {
                    let post = Post { id: "t".into(), by: by.into(), text: text.into(), photos: photos.clone(), hang: hang.into(), ..Post::default() }; let pics: Vec<Pic> = photos.iter().map(|p| a.pic(p)).collect(); let n = signs.len();
                    a.pen(|a, pen| { let s = Shown { who: i, own: own.as_ref(), post: &post, pics: &pics, page: false, k: None, acts: &[], there: None, words: Default::default() }; let mut g = a.hung_as(pen, &s, if w > 760.0 { w - 64.0 } else { w }, 60.0); let free = g.frame[1] - g.size[1]; let v = a.tags_on(pen, &mut g, signs.iter().map(|t| tag(t)).collect()); let why = format!("{signs:?} on {hang:?} {} by {by} at {w}: {v:?} {:?}", text.len(), g.cut, v = v.iter().map(|v| v.1).collect::<Vec<_>>());
                        assert_eq!(v.len(), n); assert_eq!(g.frame[1] - g.size[1], free, "{why}: the frame grows with it"); for (k, (_, r)) in v.iter().enumerate() { assert!(r[0] >= g.side && r[0] + r[2] <= g.side + g.size[0] && r[1] >= g.top && r[1] + r[3] <= g.top + g.size[1], "{why}"); assert!(v[..k].iter().all(|o| !meet(o.1, *r)), "{why}"); }
                        // where the words stand: large ones by themselves, and those beside a photo
                        if g.cut == Cut::Aside || pics.is_empty() { let p = a.page_of(pen, &g, own.as_ref()); assert!(v.iter().all(|t| !meet([t.1[0], t.1[1], t.1[2], t.1[3] + 6.0], p.at)), "{why}: {:?}", p.at); let th = pen.kit.ty.measure(&post.text, p.face, p.look).1; if pics.is_empty() && text.len() < 200 { assert!(p.at[1] + th + 12.0 <= g.top + g.size[1], "{why}: and room under them"); } } }); } } } } }
}
