//! A year on somebody else than the one it was made with: nothing of hers is on it, and nothing is broken by what is not there.
use super::{play_tests::{again, at, fresh, As, SIZES}, first_screen::{long, paths}, *};
use super::super::play::Deed;
use crate::{board::{self, What as Put}, text::{Look, Type}};

/// Everybody who can be seen in a picture that came with the app.
const FACES: [&str; 30] = ["p1.png", "p2.png", "p3.png", "p4.png", "p5.png", "yuna.png", "p_earn.png", "p_kittie.png", "p_luna.png", "p_raven.png", "raven.png", "kittie.jpg", "luna.png", "luna_face.jpg", "yuki_face.jpg", "t_blur.jpg", "t_me.jpg", "t_teal.jpg", "t_light.jpg", "t_car.jpg", "bffs.jpg", "top1.jpg", "top2.jpg", "top4.jpg", "top5.jpg", "top6.jpg", "top7.jpg", "top8.jpg", "nails.jpg", "t_boots.jpg"];
/// Somebody who exists and has only just picked their year.
fn new_here(size: [f32; 2], y: &str) -> (App, usize) {
    let mut a = fresh(size[0], size[1]); a.asks(); a.go("/@ploy"); let c = paths(&mut a);
    a.answer(c[0].0, 200, &json!({ "user": person(&long(4), "พลอย"), "profile": { "theme": { "era": { "id": y } } }, "top8": [], "mutualFriends": [], "counts": { "friends": 0 } }).to_string());
    let i = who(&a, &long(4)); for (id, path) in paths(&mut a) { a.answer(id, 200, if path.ends_with("guestbook") { "{\"entries\":[]}" } else { "{\"posts\":[]}" }); } rest(&mut a); a.asks(); assert!(a.visitor(i)); (a, i)
}
/// Every page a year can be on besides its first one's.
pub(super) fn others(size: [f32; 2], y: &str) -> Vec<(&'static str, App, usize)> {
    let (a, i) = new_here(size, y); let (mut b, _) = at(size, y, "", As::Owner, false); b.house.rooms[0].face = String::new(); b.house.rooms[0].era.as_mut().unwrap().photos.clear(); b.stale[0] = true; b.web.rev += 1; rest(&mut b);
    let who = if y == "2007" { "max" } else { "kittie" }; let (c, k) = at(size, y, who, As::Friend, false); vec![("somebody new", a, i), ("you", b, 0), ("a neighbour", c, k)]
}
fn on_the_page(a: &mut App, i: usize) -> Vec<String> {
    let b = a.worn(i).unwrap(); let c = a.cast_of(i, b, true).unwrap_or_default(); let has = |w: &str| a.holds(i, w); let e = a.house.rooms[i].era.clone().unwrap_or_default();
    b.draw.iter().enumerate().filter(|(n, d)| !c.hide.contains(n) && !c.pic.contains_key(n) && !c.none.contains_key(n) && board::holds(&d.on, &has) && !(d.own == 1 && e.photos.contains_key("me"))).filter_map(|(_, d)| match &d.what { Put::Art { a, id, .. } if id.as_ref().is_none_or(|id| !e.photos.contains_key(id)) => Some((b.art[*a].0.clone(), id.clone())), _ => None })
        // what a year hangs there itself, for everybody
        .filter(|(_, id)| !id.as_deref().is_some_and(|id| warren_page::year(&e.id).is_some_and(|y| y.photos.iter().any(|p| p.id == id && !p.now.is_empty())))).map(|p| p.0).collect()
}
#[test] fn nobodys_face_is_on_a_page_unless_its_owner_hung_it() {
    for (y, first) in eras() { for size in [SIZES[0], SIZES[3]] {
        for (what, mut a, i) in others(size, y) {
            // the friends of the sample house are shown on it, and they are who they are
            let b = a.worn(i).unwrap(); let friends: Vec<String> = if a.real(i) { vec![] } else { b.friends.iter().flat_map(|f| f.faces.iter()).chain(b.guests.iter().filter_map(|g| g.face.as_ref())).filter_map(|n| match &b.draw[*n].what { Put::Art { a, .. } => Some(b.art[*a].0.clone()), _ => None }).collect() };
            let seen: Vec<String> = on_the_page(&mut a, i).into_iter().filter(|p| FACES.contains(&p.as_str()) && !friends.contains(p)).collect(); assert!(seen.is_empty(), "{y} {size:?}, {what}: {seen:?}"); again(a);
        }
        let (mut a, i) = at(size, y, first, As::Friend, true); assert!(a.born(i)); assert!(on_the_page(&mut a, i).iter().any(|p| FACES.contains(&p.as_str())), "{y}: its first one is still on hers"); again(a);
    } }
}
/// What stands on a page now, as somebody would read it.
fn read(a: &mut App, i: usize) -> String { let b = a.worn(i).unwrap(); let c = a.cast_of(i, b, true).unwrap_or_default(); let mut o = vec![];
    for (n, d) in b.draw.iter().enumerate() { if c.hide.contains(&n) || !board::holds(&d.on, &|w| a.holds(i, w)) || (d.g > 0 && b.groups[d.g - 1].chat) { continue; } if let Put::Word { t, id, .. } = &d.what { o.push(match id { Some(id) => a.tells(i, id).unwrap_or_else(|| a.house.rooms[i].era.as_ref().and_then(|e| e.words.get(id).cloned()).unwrap_or_else(|| a.unwritten(i, id))), None => c.say.get(&n).map_or(t.clone(), |s| s.0.clone()) }); } } o.join(" / ") }
#[test] fn a_year_does_not_tell_of_somebody_elses_life() {
    // each of these was said on everybody's page
    let hers = ["parfait", "パフェ", "うまっ", "新ネイル", "ズッ友", "ゆきりん", "พาร์เฟ่ต์", "ขนตาข้างซ้าย", "chatuchak", "tattoo: real", "1,204", "214,803", "48,201", "102,664", "via ", "do fish get bored", "not a chapter", "notes app", "red rose at noon", "4 xmas", "took 3 days", "BFFz", "0048213", "218", "124"];
    for (y, _) in eras() { for size in [SIZES[0], SIZES[3]] { for (what, mut a, i) in others(size, y) { let t = read(&mut a, i); let said: Vec<_> = hers.iter().filter(|h| t.contains(*h)).collect(); assert!(said.is_empty(), "{y} {size:?}, {what}: {said:?} in {t}"); again(a); } } }
    // and those who live in the sample house have nothing on their pages that they did not say
    for (who_is, y) in [("jay", "2009"), ("max", "2007"), ("mochi", "2001"), ("nina", "2014"), ("bam", "1998"), ("tong", "2007")] { for size in [SIZES[0], SIZES[3]] { let mut a = fresh(size[0], size[1]); let i = who(&a, who_is); go(&mut a, who_is); assert_eq!(a.house.rooms[i].era.as_ref().unwrap().id, y); let t = read(&mut a, i); let said: Vec<_> = hers.iter().filter(|h| t.contains(*h)).collect(); assert!(said.is_empty(), "{who_is}: {said:?} in {t}"); again(a); } }
}
#[test] fn a_row_nobody_wrote_is_not_there_and_the_rest_moves_up() {
    for size in [SIZES[0], SIZES[3]] {
        let end = |words: &[(&str, &str)]| { let (mut a, i) = new_here(size, "2007"); { let e = a.house.rooms[i].era.as_mut().unwrap(); for (k, t) in words { e.words.insert((*k).into(), (*t).into()); } } a.stale[i] = true; a.web.rev += 1; rest(&mut a); let b = a.worn(i).unwrap(); let at = b.words.iter().find(|w| w.id == "@book").unwrap().at; let hit = b.hits.iter().find(|h| h.act.as_deref() == Some("wear") && h.at[1] > 700.0).unwrap().at; let f = &a.web.flow[&i]; let o = (f.by(0, hit[0] + hit[2] / 2.0, hit[2], hit[1]), f.by(0, at[0], at[2], at[1]), read(&mut a, i)); again(a); o };
        let (none, one, all) = (end(&[]), end(&[("general", "naps")]), end(&[("general", "naps"), ("music", "loud"), ("movies", "sad"), ("heroes", "mom")]));
        assert!(!none.2.contains("My Interests") && !none.2.contains("Heroes") && !none.2.contains(" / ... / "), "{size:?}: {}", none.2); assert!(one.2.contains("My Interests") && one.2.contains("General") && !one.2.contains("Heroes"), "{}", one.2); assert!(all.2.contains("Heroes"));
        // one row and its box, then three rows more, each as high as one line
        let (a, b) = (one.0 - none.0, all.0 - one.0); assert!((35.0..95.0).contains(&a) && (55.0..120.0).contains(&b), "{size:?}: {a} then {b}");
    }
}
#[test] fn the_window_to_talk_in_never_lies_on_the_page() {
    for (y, id) in eras() { let mut had = 0; for w in (1200..1700).step_by(6).chain([1366, 1440, 1470]) {
        let (mut a, i) = at([w as f32, 768.0], y, id, As::Friend, true); let b = a.worn(i).unwrap(); let (_, z) = a.laid(i).unwrap(); let talks = a.page_talks(i); if w == 1366 { assert!(!talks, "{y}: there is no room for it beside the page of a small laptop"); }
        if talks { had += 1; let g = b.groups.iter().position(|g| g.chat).unwrap() + 1; let o = b.off(g, a.sight(i), 0.0, &a.windows(i, b)); let left = b.groups[g - 1].at[0] + o[0]; assert!(left >= b.reach - 8.0, "{y} at {w}: the window begins at {left}, the page ends at {}", b.reach); assert!(z > 0.9); }
        else { a.frame(); let spots: Vec<_> = a.hits.iter().filter(|h| matches!(h.act, Act::Pop(To::One(k)) | Act::Open(To::One(k)) if k == i) || h.act == Act::Do(Deed::Talk)).collect(); assert!(!spots.is_empty(), "{y} at {w}: and there is another way to write to them"); } again(a);
    } assert!(had > 20, "{y}: {had}"); }
}
#[test] fn what_a_sample_person_never_gets_is_not_said_to_have_arrived() {
    for (y, id) in eras() { let (mut a, i) = at(SIZES[0], y, id, As::Friend, false); let hint = "คนนี้เป็นตัวอย่าง ไม่มีใครได้รับ"; let heard = |a: &mut App| { a.frame(); a.boards(); a.spoken().iter().map(|s| s.words.clone()).collect::<Vec<_>>().join(" / ") };
        a.act(Act::Talk); a.typed("hello are you real", true); rest(&mut a); let t = heard(&mut a); assert!(!t.contains("Delivered"), "{y}: {t}"); assert!(a.house.rooms[i].talk.last().is_some_and(|m| m.me)); assert_eq!(a.tr(hint), hint); again(a); }
}
#[test] fn numbers_are_counted() {
    for (y, id) in eras() { for size in [SIZES[0], SIZES[3]] {
        let (mut a, i) = at(size, y, id, As::Friend, false); let n: usize = a.tells(i, "@friends").unwrap().parse().unwrap(); assert_eq!(n, a.mates(i).len(), "{y}: as many as the sheet shows"); assert!(n > 2 && n < a.house.rooms.len()); assert!(a.mates(i).contains(&0), "you are one of them");
        a.house.rooms[i].bond = Bond::None; assert_eq!(a.mates(i).len(), n - 1); again(a);
        let (a, i) = new_here(size, y); assert_eq!(a.tells(i, "@friends").as_deref(), Some("0")); again(a);
    } }
    // the wall of 2014: a photo of theirs says how many liked it
    let (mut a, i) = play_tests::came(SIZES[0], "2014", 4); let t = read(&mut a, i); assert!(t.contains("3 notes") && t.matches("notes").count() == 1, "{t}"); again(a);
}
#[test] fn with_no_friends_there_is_no_place_for_them() {
    for (y, _) in eras() { for size in [SIZES[0], SIZES[3]] { let (a, i) = new_here(size, y); let b = a.worn(i).unwrap(); let spots: Vec<_> = b.friends.iter().flat_map(|f| f.names.iter().map(|n| n.0).chain(f.faces.iter().copied())).filter_map(|n| b.draw[n].at.or(if let Put::Word { x, y, w, .. } = &b.draw[n].what { Some([*x, *y - 8.0, *w, 8.0]) } else { None }).map(|r| (b.draw[n].g, r))).collect(); assert!(spots.len() > 3, "{y}");
        // no frame, no plate and no button is left where one would stand
        for (n, d) in b.draw.iter().enumerate() { let Some(r) = d.at.filter(|r| r[2] > 20.0 && r[2] < 150.0 && r[3] < 190.0) else { continue }; if d.on.as_deref().is_some_and(|o| o.contains("!befriended")) { continue; /* (what is there just because there is nobody, with a sign of its own) */ } if matches!(d.what, Put::Box { .. } | Put::Ramp { .. }) && spots.iter().any(|(g, s)| *g == d.g && s[0] + s[2] / 2.0 > r[0] && s[0] + s[2] / 2.0 < r[0] + r[2] && s[1] + s[3] / 2.0 > r[1] && s[1] + s[3] / 2.0 < r[1] + r[3]) { assert!(!board::holds(&d.on, &|w| a.holds(i, w)), "{y} {size:?}: {n} at {r:?} is left ({:?})", d.on); } } again(a); } }
}
/// The page ends where its last part ends, however little is on it: no empty screens under it.
#[test] fn a_page_ends_where_its_last_part_ends() {
    for (y, _) in eras() { for size in [SIZES[0], SIZES[3]] { let (mut a, i) = new_here(size, y); let b = a.worn(i).unwrap(); let c = a.cast_of(i, b, true).unwrap_or_default(); let f = a.web.flow[&i].clone(); let end = b.h + f.end();
        let low = b.draw.iter().enumerate().filter(|(n, d)| d.g == 0 && (!c.hide.contains(n) || c.none.contains_key(n)) && board::holds(&d.on, &|w| a.holds(i, w))).filter_map(|(_, d)| match (&d.what, d.at) { (Put::Word { x, y, w, .. }, _) => Some(*y + f.by(0, x + w / 2.0, *w, *y - 4.0)), (Put::Art { .. }, Some(r)) => { let r = f.at(0, r, false); Some(r[1] + r[3]) } _ => None }).fold(0.0, f32::max);
        assert!(low > 100.0 && (end - low < 190.0 || end <= b.tall + 0.1), "{y} {size:?}: the last thing ends at {low}, the page at {end}"); again(a); } }
}
/// Words that stand askew turn round a point of their own: it goes up with them when the page gets shorter, or they swing away.
#[test] fn what_stands_askew_goes_where_its_place_goes() {
    let (mut a, i) = new_here(SIZES[3], "2009"); let b = a.worn(i).unwrap(); let f = a.web.flow[&i].clone(); let size = a.sight(i); let down = b.h + f.end() - size[1]; let moved = a.windows(i, b); let o = b.off(0, size, down, &moved);
    let items = a.pen(|a, pen| { a.paint(pen, i, b, [size[0], size[1], size[0]], down, &moved, true, 0.0, false); }); let mut n = 0; let there: Vec<&board::Draw> = b.draw.iter().filter(|d| d.g == 0 && board::holds(&d.on, &|w| a.holds(i, w))).collect();
    for d in there { let (Put::Word { t, x, y, w, .. }, Some(s)) = (&d.what, d.spin) else { continue }; if *y < b.h - 400.0 { continue; }
        let up = f.by(0, x + w / 2.0, *w, *y - 16.0); assert!(up < -900.0, "the page is much shorter: {up}"); let at = [x + w / 2.0 + o[0], s[1] + up + o[1]]; n += 1;
        let near = items.iter().filter(|k| (k.quad.a[3] - s[2]).abs() < 0.001 && (k.quad.a[2] - at[1]).abs() < 30.0).map(|k| (k.quad.a[1] - at[0]).abs()).fold(f32::MAX, f32::min); assert!(near < 30.0, "{t} stands {near} beside its place"); }
    assert!(n >= 2, "{n}"); again(a);
}
#[test] fn the_foot_of_2009_does_not_lie_on_the_guestbook() {
    for size in [SIZES[0], [1440.0, 900.0], [1240.0, 760.0]] { let (mut a, i) = at(size, "2009", "yuki", As::Friend, true); a.web.down.insert(i, 9999.0); a.frame(); let b = a.worn(i).unwrap(); let f = &a.web.flow[&i];
        let low = b.hits.iter().filter(|h| h.g == 0 && matches!(h.act.as_deref(), Some("sign" | "book"))).map(|h| { let r = f.at(0, h.at, false); r[1] + r[3] }).fold(0.0, f32::max); let foot = b.draw.iter().filter_map(|d| match (&d.what, d.at) { (Put::Tile { .. }, Some(r)) if d.g == 0 && r[2] > 900.0 && r[1] > 700.0 => Some(f.at(0, r, true)[1]), _ => None }).fold(f32::MAX, f32::min); assert!(low > 700.0 && low < foot, "{size:?}: the buttons end at {low}, the foot begins at {foot}"); again(a); }
}
#[test] fn a_long_title_stays_a_title() {
    let (long, middle) = ("บ้านของน้องพลอยใสที่สุดในสามโลก ☆ プロイちゃん 🐰✨ forever", "ห้องของพลอยใส ☆ プロイ 🐰");
    // the brush throws its vowels high: none of them is cut off at the edge of its picture
    let mut ty = Type::new(); for f in ["charm", "unifraktur"] { ty.add(f, std::fs::read(format!("../fonts/{f}.ttf")).expect("a font")); } for t in ["ใส", "ไป", "โลก", "น้ำ"] { let b = ty.draw(t, Some("unifraktur"), Look { size: 76.0, hard: true, ..Look::default() }, 1.0); assert!(b.a[..b.px_w * 2].iter().all(|v| *v == 0), "{t} is cut at the top"); assert!(b.a[b.a.len() - b.px_w * 2..].iter().all(|v| *v == 0), "{t} is cut below"); }
    // where a title may take a second line the page makes room for it, and no more than one
    for (y, size) in [("2014", SIZES[0]), ("2014", SIZES[3]), ("2007", SIZES[3])] { let mut last = 0.0; for (t, most) in [("ab", 0.0), (middle, 1.0), (long, 1.0)] { let (mut a, i) = new_here(size, y); a.house.rooms[i].era.as_mut().unwrap().words.insert("title".into(), t.into()); a.stale[i] = true; a.web.rev += 1; rest(&mut a); let b = a.worn(i).unwrap(); let k = b.words.iter().find(|w| w.id == "title").unwrap(); assert_eq!(k.most, Some(2), "{y}"); let d = a.web.flow[&i].by(k.g, k.at[0] + k.at[2] / 2.0, 40.0, k.at[1] + k.at[3] + 1.0); assert!(d >= last && d <= most * k.lead + 0.1, "{y} {size:?} {t}: {d}"); last = d; again(a); } assert!(last > 10.0, "{y} {size:?}: the long one has two"); }
}
/// What somebody says of themselves is on their page whatever year it wears, until they write something else there.
#[test] fn a_bio_is_on_every_years_page() {
    for (y, _) in eras() { for size in [SIZES[0], SIZES[3]] {
        let mut a = fresh(size[0], size[1]); a.asks(); a.go("/@ploy"); let c = paths(&mut a);
        let tell = |a: &mut App, id: u32, words: Value| a.answer(id, 200, &json!({ "user": person(&long(4), "พลอย"), "profile": { "bio": "ชอบทะเลหน้าฝน", "pronouns": "she/they", "theme": { "era": { "id": y, "words": words } } }, "top8": [], "mutualFriends": [], "counts": { "friends": 0 } }).to_string());
        tell(&mut a, c[0].0, json!({})); let i = who(&a, &long(4)); rest(&mut a); a.asks(); let t = read(&mut a, i); assert!(t.contains("ชอบทะเลหน้าฝน") && t.contains("she/they"), "{y} {size:?}: {t}");
        a.house.rooms[i].era.as_mut().unwrap().words.insert("about".into(), "hello".into()); a.stale[i] = true; a.web.rev += 1; rest(&mut a); let t = read(&mut a, i); assert!(t.contains("hello") && !t.contains("ชอบทะเล"), "{y}: what is written there comes first"); again(a);
    } }
}
/// Nobody is told of as if they had nobody: no zero friends, no nought in a guestbook, and in the picture for links nobody is "offline".
#[test] fn nothing_on_a_new_page_sounds_sad() {
    for (y, _) in eras() { for size in [SIZES[0], SIZES[3]] { let (mut a, i) = new_here(size, y); let t = read(&mut a, i);
        for w in ["I have", "Displaying", "lost souls", "people did", "answered", "お姫様が", "0000000", "相互リンク"] { assert!(!t.contains(w), "{y} {size:?}: {w} in {t}"); } let own = t.replace("Mail ( / 0 /", "").replace("Requests ( / 0 /", ""); /* the visitor's own letters, at the top of 2007 */ assert!(!own.split(" / ").any(|w| w == "0"), "{y} {size:?}: a nought in {t}"); a.link.still = true; assert!(!read(&mut a, i).contains("Offline"), "{y}"); again(a); } }
    let (mut a, i) = play_tests::came(SIZES[0], "2007", 4); let t = read(&mut a, i); assert!(t.contains("I have / 12 / friends.") && t.contains("Displaying"), "{t}"); again(a);
}
/// What a page calls a part is the same thing on the desk and in the hand: whoever moves "forever" moves those words and no others.
#[test] fn a_name_means_the_same_on_both_sizes() {
    let mut many = 0; for (y, _) in eras() { let says = |b: &board::Board| -> std::collections::BTreeMap<String, Vec<String>> { let mut m = std::collections::BTreeMap::<String, Vec<String>>::new(); for d in &b.draw { if let (Some(p), Put::Word { t, id: None, .. }) = (d.p.checked_sub(1).map(|p| &b.parts[p]), &d.what) { m.entry(p.id.clone()).or_default().push(t.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase()); } } m };
        let (wide, tall) = (says(board::of(y).unwrap()), says(board::small(y).unwrap())); for (id, a) in &wide { let Some(b) = tall.get(id) else { continue }; many += 1; /* the hand may say it shorter */ let like = |t: &str, u: &str| { let n = t.chars().zip(u.chars()).take_while(|(a, b)| a == b).count(); n > 0 && (n * 3 >= t.chars().count().min(u.chars().count()) * 2 || t.contains(u) || u.contains(t)) || (!t.is_empty() && !u.is_empty() && (t.contains(u) || u.contains(t))) }; /* (some say it with nothing but signs) */ let mute = |v: &[String]| v.iter().all(|t| t.is_empty()); assert!(mute(a) || mute(b) || a.iter().any(|t| b.iter().any(|u| like(t, u))), "{y} {id}: {a:?} on the desk, {b:?} in the hand"); } }
    assert!(many > 20, "{many}"); let b = board::of("2009").unwrap(); let n = b.parts.iter().position(|p| p.id == "forever").unwrap() + 1; assert!(b.draw.iter().any(|d| d.p == n && matches!(&d.what, Put::Word { t, .. } if t.starts_with("ズッ友"))));
}
/// Words of a year that sets its letters far apart, or on top of each other: Thai stays in one piece.
#[test] fn thai_is_never_pulled_apart() {
    let mut ty = Type::new(); for f in ["inter-300", "sarabun"] { ty.add(f, std::fs::read(format!("../fonts/{f}.ttf")).expect("a font")); } let mut wide = |t: &str, track: f32| ty.measure(t, Some("inter-300"), crate::text::Look { size: 28.0, track, ..Default::default() }).0;
    for t in ["ผึ้ง", "น้ำ", "ปิ๊งปั๊ง"] { for track in [9.0, -8.0] { assert!((wide(t, track) - wide(t, 0.0)).abs() < 0.6, "{t} {track}"); } } assert!(wide("pale", 9.0) > wide("pale", 0.0) + 20.0);
}
/// Beside whoever wears 2009 stands who they put there. Nobody else, and until then neither the place nor the words over it are to be seen by others.
#[test] fn the_second_cut_out_is_whoever_they_hung() {
    for size in [SIZES[0], SIZES[3]] { let (mut a, i) = new_here(size, "2009"); let b = a.worn(i).unwrap(); let twin = b.draw.iter().find(|d| matches!(&d.what, Put::Art { id: Some(id), .. } if id == "twin")).expect("a place for it"); let on = twin.on.clone().unwrap();
        assert!(!a.holds(i, &on)); assert!(!read(&mut a, i).contains("ズッ友")); a.house.rooms[i].era.as_mut().unwrap().photos.insert("twin".into(), "/media/u/friend.png".into()); a.stale[i] = true; a.web.rev += 1; rest(&mut a); assert!(a.holds(i, &on)); assert!(read(&mut a, i).contains("ズッ友"), "{size:?}"); again(a); }
}
/// A window of the year that was closed is open again on the next visit, not gone for good.
#[test] fn what_was_closed_is_there_the_next_time() {
    let (mut a, i) = play_tests::at(SIZES[0], "1998", "raven", As::Friend, true); let g = a.worn(i).unwrap().groups.iter().position(|g| g.id == "play").unwrap();
    a.act(Act::Do(Deed::Close(g))); rest(&mut a); assert!(a.web.shut.contains(&(i, g))); a.act(Act::Tab(Place::Feed)); rest(&mut a); a.show(Place::Page(i)); rest(&mut a); assert!(!a.web.shut.contains(&(i, g))); again(a);
}
/// Two lines of the menu are two things to read: each opens what they wrote with its own text on top.
#[test] fn who_she_is_and_her_poems_are_not_the_same_page() {
    for size in [SIZES[0], SIZES[3]] { let (mut a, i) = play_tests::at(size, "1998", "raven", As::Friend, true); let top = |a: &mut App, act: &str| { let d = a.does(i, None, Some(act)).unwrap(); a.act(d); rest(a); let v = a.reads(i); a.act(Act::Shut); rest(a); v[0].clone() };
        let (who_is, poem) = (top(&mut a, "words:about"), top(&mut a, "words:poem")); assert_eq!((who_is, poem), (a.words_of(i, "about"), a.words_of(i, "poem"))); again(a); }
}
/// 1998 has a clock in the corner where the app's own button is: it stands above it.
#[test] fn the_round_button_leaves_the_clock_alone() {
    let (mut a, i) = play_tests::at([1100.0, 800.0], "1998", "raven", As::Friend, true); a.frame(); let b = a.worn(i).unwrap(); let bar = b.groups.iter().find(|g| g.id == "task").unwrap().at[3] * a.zoom(); let at = spot(&a, Act::Pop(To::One(i))).expect("the button"); assert!(at[1] + 21.0 <= a.top + a.h - bar, "{at:?} {bar}"); again(a);
}
/// A vowel and a tone on top of each other stand higher than a line is: the title goes down for them, under whatever is above it.
#[test] fn no_tone_of_a_name_is_cut_off() {
    // where the title is written, as whoever listens hears it. The two are the same letters, so the same size; only one has anything on top
    let at = |a: &mut App, i: usize, t: &str| { a.house.rooms[i].era.as_mut().unwrap().words.insert("title".into(), t.into()); a.stale[i] = true; a.web.rev += 1; rest(a); a.kit().heard = Some(vec![]); let web = a.web.hold(); a.compose(i); let v = a.kit().heard.take().unwrap(); a.web.put_back(web); let r = v.iter().filter(|h| t.starts_with(h.1.split(['\n', '…']).next().unwrap())).map(|h| h.0).max_by(|a, b| a[3].total_cmp(&b[3])); r.unwrap_or_else(|| panic!("{t}: {v:?}")) };
    for (y, size) in [("1998", SIZES[0]), ("1998", SIZES[3]), ("2001", SIZES[3])] {
        // with the year's own letters, in a kit nobody else gets: the small one the other tests share has not got them
        let (mut a, i) = new_here(size, y); a.kit = None; for f in ["unifraktur", "charm", "michroma", "kanit"] { let b = std::fs::read(format!("../fonts/{f}.ttf")).expect("a font"); a.kit().ty.add(f, b); }
        let plain = at(&mut a, i, "นาผง กงกง"); let mut down = 0.0f32;
        // (what goes highest is a tone on a vowel in most letters, and the head of ไ in the brush)
        for t in ["น้าผึ้ง กิ๊งกั๊ง", "ไนผึ้ง โกงไก"].into_iter().take(if y == "1998" { 2 } else { 1 }) { let tall = at(&mut a, i, t); let k = a.worn(i).unwrap().words.iter().find(|w| w.id == "title").unwrap(); let high = a.kit().ty.crown(t, Some(&k.style.f), board::look(&k.style)); let over = high - (k.y - k.ceil.expect("a ceiling")); down = down.max(tall[1] - plain[1]);
            assert!((plain[3] - tall[3]).abs() < 0.6 && tall[1] - plain[1] >= over - 0.6, "{y} {size:?}: {plain:?} {tall:?}, {high} over {}, not above {:?}", k.y, k.ceil); }
        assert!(down > 2.0, "{y} {size:?}: nothing was high enough to go down");
    }
}
/// What is true only now is not in the picture that stays behind a link.
#[test] fn a_picture_that_stays_does_not_tell_the_time() {
    for (y, _) in eras() { let b = board::small(y).unwrap(); for d in &b.draw { if let Put::Word { t, clock, .. } = &d.what { let on = d.on.clone().unwrap_or_default(); let now = on.split(' ').any(|w| w == "now"); if *clock != 0 || ["Offline", "Online", "Last Login"].iter().any(|w| t.contains(w)) { assert!(now || on.split(' ').any(|w| w == "here"), "{y}: {t} [{on}]"); } } } }
}
/// Whoever looks at their own page is there.
#[test] fn nobody_is_offline_to_themselves() { let (mut a, _) = at(SIZES[3], "2007", "kittie", As::Owner, false); let t = read(&mut a, 0); assert!(t.contains("Online Now!") && !t.contains("Offline"), "{t}"); again(a); }
/// 2007: six badges, the same six on both sizes, and whoever wears it can write in every one.
#[test] fn six_badges_can_be_written_in() {
    // the words they come with stand inside them
    for b in [board::of("2007").unwrap(), board::small("2007").unwrap()] { for d in &b.draw { if let Put::Word { id: Some(id), w, t, .. } = &d.what && id.starts_with("badge") { let k = b.words.iter().find(|k| k.id == *id).unwrap(); assert!(*w <= k.w, "{t}: {w} in {}", k.w); } } }
    for size in [SIZES[0], SIZES[3]] { let (mut a, i) = new_here(size, "2007"); let t = read(&mut a, i); assert!(t.contains("rawr xD") && !t.contains("emo boys"), "{t}"); for n in 1..=6 { let id = format!("badge{n}"); assert!(a.worn(i).unwrap().words.iter().any(|w| w.id == id), "{size:?} {id}"); a.house.rooms[i].era.as_mut().unwrap().words.insert(id, format!("mine {n}")); }
        a.stale[i] = true; a.web.rev += 1; rest(&mut a); let t = read(&mut a, i); for n in 1..=6 { assert!(t.contains(&format!("mine {n}")), "{size:?}: {t}"); } assert!(!t.contains("rawr xD")); again(a); }
}
/// The page one is at, from its top to its end: a phone shows what was said last further down.
fn all_the_way(a: &mut App, i: usize) -> Vec<(u32, Vec<Item>)> { let mut v = vec![]; for _ in 0..12 { a.web.rev += 1; a.frame(); v.extend(pictures(a).into_iter().filter(|p| p.0 == i as u32)); a.slide(Pane::Page, [0.0, -500.0]); } v }
/// Everything that is to be painted by itself now: pages as they lie in the window, alive on a card, or small wherever one is seen.
fn pictures(a: &mut App) -> Vec<(u32, Vec<Item>)> { let mut v: Vec<(u32, Vec<Item>)> = a.boards().into_iter().map(|b| (b.0, b.2.items)).collect(); for _ in 0..60 { let s = a.stills(|_| true); if s.is_empty() { break; } v.extend(s.into_iter().map(|s| (s.0 + 100_000, s.1.items))); } v }
/// A friend's new page came up in the feed with the whole private talk on it. Two houses that differ in nothing but what was said there have to paint the same pictures.
#[test] fn what_two_said_to_each_other_is_on_no_picture_of_a_page() {
    crate::app::trial::put(true); for y in eras().into_iter().map(|y| y.0).chain(LEAST) { for size in [[1600.0, 900.0], [402.0, 874.0]] {
        // (both are written on one empty sheet: when an old one runs out half way, the same words stand in another place of it)
        { let mut a = fresh(size[0], size[1]); a.kit().clear(); again(a); }
        let house = |words: &str| { let mut a = fresh(size[0], size[1]); a.clock(MS, 420); let i = who(&a, "kittie"); let r = &mut a.house.rooms[i]; r.era = Some(serde_json::from_value(json!({ "id": y })).expect("a year")); r.fresh = MS - 1000; r.line = String::new(); r.last = MS - 3000;
            r.talk = [true, false].map(|me| Msg { id: format!("m{me}"), me, text: words.into(), when: MS - 3000, ..Msg::default() }).to_vec(); r.talk.push(Msg { id: "p".into(), photo: Some("secret.jpg".into()), when: MS - 3000, ..Msg::default() }); r.talk.push(Msg { id: "q".into(), text: words.into(), when: MS - 3000, ..Msg::default() }); a.drafts.insert(To::One(i), words.into()); a.stale[i] = true; a.web.rev += 1; rest(&mut a); (a, i) };
        let look = |words: &str| { let (mut a, i) = house(words); let mut v = vec![("in the feed", pictures(&mut a))]; assert!(v[0].1.iter().any(|p| p.0 == i as u32 + 100_000), "{y} {size:?}: it is in the feed");
            v.push(("on a door", vec![(0, a.door(i).items), (1, a.page_as_it_is(i, [1200.0, 630.0]).items)])); v.push(("on a phone's print", a.page_on_a_phone(i, [390.0, 4000.0]).map(|p| (0, p.0.items)).into_iter().collect()));
            a.act(Act::Who(i)); rest(&mut a); v.push(("on their card", pictures(&mut a))); a.act(Act::Leave); rest(&mut a); a.act(Act::Tab(Place::People)); a.stale[i] = true; rest(&mut a); v.push(("among friends", pictures(&mut a)));
            a.act(Act::Tab(Place::Swipe)); a.deck = vec![i, 0]; a.go.set(0.0); a.web.rev += 1; rest(&mut a); let p = all_the_way(&mut a, i); assert!(p.iter().any(|p| p.0 == i as u32), "{y} {size:?}: one goes past it"); v.push(("going past", p));
            for (at, v) in &v { for q in v.iter().flat_map(|p| &p.1) { if let Pic::Photo(n) = q.pic { assert!(!a.photos.get(n as usize).is_some_and(|k| k.contains("secret")), "{y} {size:?}: a photo out of the talk is {at}"); } } }
            // gone there it is there, and it is there again after all of that
            a.act(Act::Card(i)); rest(&mut a); a.web.rev += 1; rest(&mut a); let there = all_the_way(&mut a, i); assert_eq!((a.house.rooms[i].talk.len(), a.drafts.get(&To::One(i)).map(String::as_str)), (4, Some(words))); again(a); (v, there) };
        let ((a, on), (b, other)) = (look("รหัสตู้หลังบ้าน 4471"), look("นัดหมอวันอังคาร อย่าบอกใครนะ")); for ((at, a), (_, b)) in a.iter().zip(&b) { assert!(a == b, "{y} {size:?}: what was said can be read {at}"); } assert!(!eras().iter().any(|e| e.0 == y) || !on.is_empty() && on != other, "{y} {size:?}: on the page itself it is read");
    } } crate::app::trial::put(false);
}
/// Turned to any other colour, words stay as light against their ground as the year had them; and as they are where nothing was turned.
#[test] fn words_can_be_read_in_every_colour_a_page_is_turned_to() {
    let luma = |c: [f32; 4]| 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
    for k in 0..12 { let hue = k as f32 / 12.0 * std::f32::consts::TAU; for c in [[0.776, 0.941, 0.0, 1.0], [1.0, 1.0, 1.0, 1.0], [0.639, 0.078, 0.1, 1.0], [0.0, 0.0, 0.0, 1.0]] {
        let t = crate::board::turned([c[0], c[1], c[2]], hue); let is = crate::board::as_light(c, [t[0], t[1], t[2], 1.0]); if luma(c) > 0.5 { assert!(luma(is) > luma(c) * 0.8, "{hue}: {c:?} {is:?}"); } if luma(c) < 0.2 { assert!(luma(is) < luma(c) + 0.14, "{hue}: {c:?} {is:?}"); } if k == 0 { for n in 0..3 { assert!((is[n] - c[n]).abs() < 0.01, "{c:?} {is:?}"); } } } }
}
