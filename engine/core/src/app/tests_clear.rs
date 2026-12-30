//! Nothing that matters lies under anything: every year, everybody, from a small phone to a wide window. What the app lays over a page is
//! not listed here, it is read off what is painted; so whoever lays something new over a page and does not say so in clear.rs is told.
use super::{play_tests::{again, fresh}, *};
use super::super::{settings::Set, swipe::CARD};
use crate::pen::FROST;

/// The windows: how wide and high, and what a phone keeps for itself at the top and at the foot.
const WINDOWS: [([f32; 2], [f32; 2]); 12] = [([360.0, 640.0], [0.0; 2]), ([375.0, 667.0], [20.0, 0.0]), ([390.0, 844.0], [47.0, 34.0]), ([402.0, 874.0], [62.0, 34.0]), ([440.0, 956.0], [62.0, 34.0]), ([768.0, 1024.0], [0.0; 2]), ([834.0, 1210.0], [0.0; 2]), ([1024.0, 768.0], [0.0; 2]), ([1280.0, 720.0], [0.0; 2]), ([1440.0, 860.0], [0.0; 2]), ([1920.0, 1080.0], [0.0; 2]), ([2560.0, 1440.0], [0.0; 2])];
const EVERYBODY: [&str; 15] = ["kittie", "raven", "luna", "yuki", "earn", "max", "mew", "dylan", "tong", "bam", "mochi", "nina", "jay", "vesper", "bat"];
type Box4 = [f32; 4];
fn meet(a: Box4, b: Box4) -> [f32; 2] { [(a[2].min(b[2]) - a[0].max(b[0])).max(0.0), (a[3].min(b[3]) - a[1].max(b[1])).max(0.0)] }
fn seen(i: &Item) -> Box4 { let q = &i.quad; [(q.a[1] - q.b[0]).max(q.clip[0]), (q.a[2] - q.b[1]).max(q.clip[1]), (q.a[1] + q.b[0]).min(q.clip[2]), (q.a[2] + q.b[1]).min(q.clip[3])] }
fn fits(a: &mut App, size: [f32; 2], safe: [f32; 2]) { a.resize(size[0], size[1], 1.0, safe); a.frame(); a.frame(); }

/// What the app has painted over the page in sight, as boxes on the window: whatever is a surface, and not a shadow or a line.
fn over_it(a: &mut App) -> Vec<Box4> {
    let all = a.frame(); all[all.len() - 2..].iter().flat_map(|s| &s.items).filter(|i| { let q = &i.quad; let k = q.a[0]; (k == FROST || (k == 11.0 && q.m[0] == 0.0 && q.m[2] == 0.0) || k == 13.0) && q.b[3] * q.tint[3] > 0.2 && q.b[0] > 5.0 && q.b[1] > 5.0 }).map(seen).filter(|r| r[2] - r[0] > 8.0 && r[3] - r[1] > 8.0).collect()
}
/// What on the page has to be read or pressed, or is somebody's face, and is there: on the window, and what it is.
fn matters(a: &mut App, i: usize) -> Vec<(Box4, String)> {
    // (the page is painted once more, for somebody who listens: then it says where every line stands)
    a.kit().heard = Some(vec![]); a.web.seen.remove(&i); a.compose(i); let told = a.kit().heard.take().unwrap_or_default();
    let z = a.zoom_of(i); let [top, high] = a.view(); let on = |r: Box4| [r[0] * z, r[1] * z + top, r[2] * z, r[3] * z]; let mut v = vec![];
    for ([x, y, w, h], t) in told { let r = on([x, y, x + w, y + h]); let air = ((r[3] - r[1]) * 0.27).min(7.0); /* (a letter that stands for a photo is a picture) */ if !t.trim().is_empty() && (t.chars().count() > 1 || r[3] - r[1] < 60.0) { v.push(([r[0] + 2.0, r[1] + air, r[2] - 2.0, r[3] - air], format!("{t:?} {:?}", r.map(f32::round)))); } }
    // (a title that is meant to run off the edge of the window goes by letter by letter as the page is turned: none of it is lost under a card)
    if a.worn(i).is_some_and(|b| b.words.iter().any(|w| w.pan.is_some())) { let tall = v.iter().map(|m| m.0[3] - m.0[1]).fold(0.0, f32::max); v.retain(|m| m.0[3] - m.0[1] < tall); }
    for t in &a.web.seen[&i].1 { let q = &t.quad; if q.b[3] * q.tint[3] < 0.3 { continue; } let r = on(seen(t)); if r[3] <= r[1] || r[2] <= r[0] { continue; }
        if q.a[0] == 13.0 && q.m[3] == 0.0 && q.b[0].min(q.b[1]) * 2.0 < 100.0 { let (x, y) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0); v.push(([x - 5.0, y - 5.0, x + 5.0, y + 5.0], format!("a picture {:?}", r.map(f32::round)))); } }
    for h in &a.hits[..a.touch.page.1] { if matches!(h.act, Act::Panel | Act::Pane(_) | Act::Do(super::super::play::Deed::Photo(_)) | Act::Nothing) || h.half[1] > high * 0.2 { continue; } let r = [h.c[0] - h.half[0], h.c[1] - h.half[1], h.c[0] + h.half[0], h.c[1] + h.half[1]]; v.push(([r[0] + 4.0, r[1] + 4.0, r[2] - 4.0, r[3] - 4.0], format!("{:?}", h.act))); }
    for m in &mut v { m.0 = [m.0[0].max(0.0), m.0[1].max(top), m.0[2].min(a.w), m.0[3].min(top + high)]; } v.retain(|(r, _)| r[3] > r[1] && r[2] > r[0]); v
}
fn covered(a: &mut App, i: usize, below: f32) -> Vec<String> { let over = over_it(a); matters(a, i).into_iter().filter(|(r, _)| over.iter().any(|o| { let m = meet(*r, *o); o[3] > below && m[0] > 2.0 && m[1] > 2.0 })).map(|x| x.1).collect() }
/// Going past it, in it, and at its end.
fn looked_over(a: &mut App, i: usize, what: &str) -> Vec<String> {
    let mut bad = vec![]; let mut say = |v: Vec<String>, where_: &str| if !v.is_empty() { bad.push(format!("{what}, {where_}: {} covered: {:?}", v.len(), &v[..v.len().min(3)])); };
    a.show(Place::Swipe); a.deck = vec![i]; a.go.set(0.0); a.out.set(0.0); a.frame(); a.frame(); say(covered(a, i, 0.0), "going past");
    a.show(Place::Page(i)); a.cover.set(0.0); a.out.set(1.0); a.frame(); a.frame(); say(covered(a, i, 0.0), "opened"); let top = a.clear().top + a.view()[0]; let first = matters(a, i).iter().map(|m| m.0[1]).fold(f32::MAX, f32::min); if first < top - 5.0 { say(vec![format!("{first} over {top}")], "at the top"); }
    // turned as far as it goes: what is over its foot is not on its last words, and those are there
    a.turn_page(-90_000.0); a.frame(); a.frame(); let mid = a.view()[0] + a.view()[1] / 2.0; say(covered(a, i, mid), "at its end"); let foot = a.view()[0] + a.clear().foot; let bar = a.view()[0] + a.view()[1] - a.bars_of(i)[1] - 1.0; let last = matters(a, i).iter().filter(|m| m.0[1] < bar).map(|m| m.0[3]).fold(0.0, f32::max); if last > foot + 6.0 { say(vec![format!("{last} under {foot}")], "past its end"); }
    a.web.down.remove(&i); bad
}
fn everywhere(who_is: &[&str]) {
    let mut bad = vec![]; for (size, safe) in WINDOWS { let mut a = fresh(size[0], size[1]); fits(&mut a, size, safe); for id in who_is { let i = who(&a, id); bad.extend(looked_over(&mut a, i, &format!("{id} {size:?}"))); assert!(matters(&mut a, i).len() > 5); } again(a); } assert!(bad.is_empty(), "{} places\n{}", bad.len(), bad.join("\n"));
}
#[test] fn nothing_that_matters_on_anybodys_page_is_covered_1() { everywhere(&EVERYBODY[..3]) }
#[test] fn nothing_that_matters_on_anybodys_page_is_covered_2() { everywhere(&EVERYBODY[3..6]) }
#[test] fn nothing_that_matters_on_anybodys_page_is_covered_3() { everywhere(&EVERYBODY[6..9]) }
#[test] fn nothing_that_matters_on_anybodys_page_is_covered_4() { everywhere(&EVERYBODY[9..13]) }
#[test] fn nothing_that_matters_on_anybodys_page_is_covered_5() { everywhere(&EVERYBODY[13..]) }
/// What does not fit above the card goes whole: no box stands there after everything that was said in it was left out.
#[test] fn no_empty_box_is_left_above_the_card() {
    type Page = (Vec<(Box4, String)>, Vec<Box4>, Vec<Box4>); // its lines, its boxes, its pictures
    fn page(a: &mut App, i: usize) -> Page {
        a.kit().heard = Some(vec![]); a.web.seen.remove(&i); a.compose(i); let told = a.kit().heard.take().unwrap_or_default(); let (mut b, mut p) = (vec![], vec![]);
        for t in &a.web.seen[&i].1 { let q = &t.quad; if q.b[3] * q.tint[3] < 0.5 { continue; } let r = [q.a[1] - q.b[0], q.a[2] - q.b[1], q.a[1] + q.b[0], q.a[2] + q.b[1]]; let (w, h) = (r[2] - r[0], r[3] - r[1]); if q.a[0] == 13.0 { if w < 200.0 { p.push(r); } } else if w > 40.0 && h > 18.0 && h < 200.0 { b.push(r); } }
        (told.into_iter().filter(|t| t.1.trim().chars().count() > 1).map(|([x, y, w, h], t)| ([x, y, x + w, y + h], t)).collect(), b, p)
    }
    let mut bad = vec![]; let mut looked = 0; let inside = |b: &Box4, r: &Box4, dy: f32| { let (x, y) = ((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0 + dy); x > b[0] && x < b[2] && y > b[1] && y < b[3] };
    for (size, safe) in &WINDOWS[..5] { let mut a = fresh(size[0], size[1]); a.fingers(true); fits(&mut a, *size, *safe); for id in EVERYBODY { let i = who(&a, id);
        a.show(Place::Page(i)); a.cover.set(0.0); a.out.set(1.0); a.frame(); a.frame(); let whole = page(&mut a, i); a.show(Place::Swipe); a.deck = vec![i]; a.go.set(0.0); a.out.set(0.0); a.frame(); a.frame(); let part = page(&mut a, i);
        // how much higher everything stands while one goes past it
        let dy = part.0.iter().find_map(|(r, t)| whole.0.iter().find(|w| w.1 == *t && (w.0[0] - r[0]).abs() < 0.5).map(|w| r[1] - w.0[1])).expect("a line that is in both");
        for b in &whole.1 { let said = whole.0.iter().filter(|w| inside(b, &w.0, 0.0)).count(); if said == 0 { continue; } let Some(p) = part.1.iter().find(|p| (p[0] - b[0]).abs() < 0.6 && (p[2] - b[2]).abs() < 0.6 && (p[1] - b[1] - dy).abs() < 0.6 && (p[3] - b[3] - dy).abs() < 0.6) else { continue }; looked += 1;
            if !part.0.iter().any(|w| inside(p, &w.0, 0.0)) && !part.2.iter().any(|w| inside(p, w, 0.0)) { bad.push(format!("{id} {size:?}: {:?}", p.map(f32::round))); } }
    } again(a); }
    assert!(looked > 200, "only {looked} boxes"); assert!(bad.is_empty(), "{} places\n{}", bad.len(), bad.join("\n"));
}
/// A picture is about what is in its upper part, as high as it is wide: a face, or the head of somebody cut out. Where that would lie under the card it is made to fit, or is not begun; and what a page has first is always there.
#[test] fn no_face_is_under_the_card() {
    fn pictures(a: &mut App, i: usize) -> Vec<[f32; 4]> { a.web.seen.remove(&i); a.compose(i); let z = a.zoom_of(i); a.web.seen[&i].1.iter().map(|t| &t.quad).filter(|q| q.a[0] == 13.0 && q.b[3] * q.tint[3] > 0.3).map(|q| [(q.a[1] - q.b[0]) * z, (q.a[2] - q.b[1]) * z, q.b[0] * 2.0 * z, q.b[1] * 2.0 * z]).filter(|r| r[2] > 66.0 && r[3] > 66.0).collect() }
    fn look(a: &mut App, i: usize, what: String, bad: &mut Vec<String>) {
        a.show(Place::Page(i)); a.cover.set(0.0); a.out.set(1.0); a.frame(); a.frame(); let whole = pictures(a, i); let down = a.clear_at(true).top - a.clear_at(false).top; a.show(Place::Swipe); a.deck = vec![i]; a.go.set(0.0); a.out.set(0.0); a.frame(); a.frame(); let part = pictures(a, i); let foot = a.clear().foot;
        for [x, y, w, h] in &part { /* (as wide as the page: its ground) */ if *w < a.w * 0.95 && *y < foot && y + h.min(*w) > foot + 1.0 { bad.push(format!("{what}: {:?} ends {:.0} under {foot:.0}", [*x, *y, *w, *h].map(f32::round), y + h.min(*w) - foot)); } }
        let first = whole.iter().map(|r| r[1] - down).fold(f32::MAX, f32::min); if first < foot * 0.6 && !part.iter().any(|r| (r[1] - first).abs() < 3.0) { bad.push(format!("{what}: what it has first is gone, {first:.0} of {foot:.0}; whole {:?} part {:?}", whole.iter().take(4).map(|r| r.map(f32::round)).collect::<Vec<_>>(), part.iter().take(4).map(|r| r.map(f32::round)).collect::<Vec<_>>())); }
        // and in the page it is as large as it ever was
        a.show(Place::Page(i)); a.cover.set(0.0); a.out.set(1.0); a.frame(); a.frame(); assert_eq!(pictures(a, i), whole, "{what}");
    }
    let small = [([320.0, 568.0], [20.0, 0.0])]; let mut bad = vec![]; let mut n = 0;
    for (size, safe) in small.iter().chain(&WINDOWS[..5]) { let mut a = fresh(size[0], size[1]); a.fingers(true); fits(&mut a, *size, *safe); for id in EVERYBODY { let i = who(&a, id); look(&mut a, i, format!("{id} {size:?}"), &mut bad); n += 1; } again(a); }
    crate::app::trial::put(true); for y in eras().into_iter().map(|y| y.0).chain(LEAST) { for (size, safe) in small.iter().chain(&WINDOWS[..4]) { for (what, mut a, i) in super::worn::others(*size, y) { a.fingers(true); fits(&mut a, *size, *safe); look(&mut a, i, format!("{y}, {what} {size:?}"), &mut bad); n += 1; } } } crate::app::trial::put(false);
    assert!(n > 100); assert!(bad.is_empty(), "{} places\n{}", bad.len(), bad.join("\n"));
}
/// What is there while one goes past a page is there in every moment of opening it, and of going back: nothing goes away to come again.
#[test] fn nothing_blinks_while_a_page_opens() {
    // every picture and every word, by what it is, and how much of it is there
    fn there(a: &mut App, i: usize) -> Vec<(String, f32)> { let z = a.zoom_of(i); a.web.seen[&i].1.iter().filter(|t| match t.quad.a[0] as i32 { 13 => t.quad.m[3] == 0.0 && t.quad.b[0] * 2.0 * z > 66.0 && t.quad.b[1] * 2.0 * z > 66.0, 15 | 16 => t.quad.clip[2] - t.quad.clip[0] > 0.0, _ => false }).map(|t| (format!("{} {:?} {:?}", t.quad.a[0], t.pic, t.quad.rect), t.quad.b[3] * if t.quad.a[0] == 13.0 { t.quad.tint[3] } else { 1.0 })).collect() }
    let mut bad = vec![]; let mut n = 0; for (size, safe) in [([320.0, 568.0], [20.0, 0.0]), WINDOWS[0], WINDOWS[1], WINDOWS[3]] { let mut a = fresh(size[0], size[1]); a.fingers(true); fits(&mut a, size, safe); for id in EVERYBODY { let i = who(&a, id);
        // (what you and they said comes in as one arrives and is not there before: tests_worn.rs)
        a.house.rooms[i].talk.clear(); a.show(Place::Swipe); a.deck = vec![i]; a.go.set(0.0); a.out.set(0.0); rest(&mut a); a.frame(); a.frame(); let was: Vec<_> = there(&mut a, i).into_iter().filter(|p| p.1 > 0.9).collect(); let mut look = |a: &mut App, way: &str| for k in 0..90 { a.tick(1.0 / 60.0); a.frame(); let now = there(a, i); n += 1; for (p, _) in &was { let op = now.iter().filter(|x| x.0 == *p).map(|x| x.1).fold(0.0, f32::max); if op < 0.9 { bad.push(format!("{id} {size:?} {way}, frame {k}: {p} is {op:.2} there")); break; } } };
        a.step_into(Act::Card(i)); look(&mut a, "in"); a.step_into(Act::Back); look(&mut a, "out"); } again(a); }
    assert!(n > 5000); assert!(bad.is_empty(), "{} moments\n{}", bad.len(), bad.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
}
/// A year on somebody it was not made with: whoever has just come, with one name as long as names get, and you. And two years that are only made up (suit/trial.rs): nobody told this about them.
#[test] fn nor_on_a_page_nobody_has_written_much_on() {
    crate::app::trial::put(true); let mut bad = vec![]; for y in eras().into_iter().map(|y| y.0).chain(LEAST) { for (size, safe) in [WINDOWS[1], WINDOWS[3], WINDOWS[7], WINDOWS[9]] { for (what, mut a, i) in super::worn::others(size, y) {
        fits(&mut a, size, safe); bad.extend(looked_over(&mut a, i, &format!("{y}, {what} {size:?}"))); { let r = &mut a.house.rooms[i]; r.name = "ก็แค่คนชื่อยาวที่สุดเท่าที่ตั้งได้ wwwwwwwww".into(); let e = r.era.as_mut().unwrap(); for k in ["title", "headline", "about", "general", "music", "name"] { e.words.insert(k.into(), "a very long thing to say about oneself, and then some more of it ".repeat(4)); } } a.stale[i] = true; a.web.rev += 1; a.frame(); bad.extend(looked_over(&mut a, i, &format!("{y}, {what}, much said {size:?}"))); again(a);
    } } } crate::app::trial::put(false); assert!(bad.is_empty(), "{} places\n{}", bad.len(), bad.join("\n"));
}
/// People move what is on their page, over its upper edge and past its end as well.
#[test] fn nor_what_somebody_moved_or_put_there() {
    let mut bad = vec![]; for (_, id) in eras() { for (size, safe) in [WINDOWS[1], WINDOWS[3], WINDOWS[7], WINDOWS[9]] { let mut a = fresh(size[0], size[1]); fits(&mut a, size, safe); let i = who(&a, id); let b = a.worn(i).unwrap(); let (w, h) = (b.w, b.h);
        let phone = w < 1000.0; let add = |a: &mut App, n: usize, link: bool, x: f32, y: f32| { use warren_page::{edit_at_home, Kind, Op, Thing, Which}; let was = a.house.rooms[i].era.clone().unwrap(); let t = Thing { kind: if link { Kind::Link } else { Kind::Words }, text: format!("อยู่ตรงนี้ {n}"), url: if link { "https://example.com/a".into() } else { String::new() }, x: if phone { 300.0 } else { x }, y: if phone { 300.0 } else { y }, w: 150.0, ..Thing::default() };
            let e = edit_at_home(&was, &[Op::add(&t)]); let id = e.done[0].thing.clone().expect("a thing"); let mut e = e.doc; if phone { e = edit_at_home(&e, &[Op::Phone { what: Which::Thing(id.clone()), x: Some(x), y: Some(y), s: None, r: None, w: Some(150.0), on: None }]).doc; } a.house.rooms[i].era = Some(e); id };
        let mut ids = vec![];
        for (n, (x, y)) in [(0.5, -36.0), (0.3, 300.0), (0.6, 520.0), (0.5, h + 160.0)].into_iter().enumerate() { ids.push(add(&mut a, n, n % 2 == 1, w.min(1000.0) * x, y)); } a.stale[i] = true; a.web.rev += 1; a.show(Place::Page(i)); a.cover.set(0.0); a.frame(); a.frame();
        let n = a.web.laid[&i].all.iter().filter(|s| ids.contains(&s.id)).count(); assert_eq!(n, 4, "{id}: they are on it"); bad.extend(looked_over(&mut a, i, &format!("{id}, moved {size:?}"))); again(a);
    } } assert!(bad.is_empty(), "{} places\n{}", bad.len(), bad.join("\n"));
}
/// The small window one talks in: beside a page that is gone past it stands under the card, and in a page all of it can be turned out from under it.
#[test] fn nor_by_the_small_window_one_talks_in() {
    let mut bad = vec![]; for (size, safe) in WINDOWS.into_iter().filter(|w| w.0[0] >= 760.0) { let mut a = fresh(size[0], size[1]); fits(&mut a, size, safe); for (_, id) in eras() { let i = who(&a, id); let other = one(&a, if id == "max" { "mew" } else { "max" });
        a.pop = Some(other); a.pops.set(1.0); bad.extend(looked_over(&mut a, i, &format!("{id}, talking {size:?}")).into_iter().filter(|l| !l.contains(", opened:"))); assert_eq!(a.pop, Some(other)); let [_, y, _, h] = a.pop_at().unwrap(); assert!(y >= 0.0 && y + h <= a.full); } again(a); } assert!(bad.is_empty(), "{} places\n{}", bad.len(), bad.join("\n"));
}
/// What a year keeps beside its page lies on the page nowhere.
#[test] fn nor_by_what_the_year_itself_has_beside_the_page() {
    let mut bad = vec![]; for (_, id) in eras() { for w in (760..2600).step_by(40) { let mut a = fresh(w as f32, 800.0); let i = who(&a, id); for swipe in [true, false] { a.show(if swipe { Place::Swipe } else { Place::Page(i) }); a.deck = vec![i]; a.go.set(0.0); a.cover.set(0.0); a.out.set(if swipe { 0.0 } else { 1.0 }); a.frame(); a.frame();
        let b = a.worn(i).unwrap(); let (size, down, moved) = (a.sight(i), a.down_to(i).round(), a.windows(i, b)); a.kit().heard = Some(vec![]); a.web.seen.remove(&i); a.compose(i); let told = a.kit().heard.take().unwrap_or_default();
        for g in (0..b.groups.len()).filter(|g| b.beside(*g) && a.is_there(i, b, *g)) { let o = b.off(g + 1, size, down, &moved); let r = b.groups[g].at; let r = [r[0] + o[0], r[1] + o[1], r[0] + o[0] + r[2], r[1] + o[1] + r[3]]; if r[2] > a.clear().right / a.zoom_of(i) + 1.0 { bad.push(format!("{id} at {w}, {swipe}: {} reaches {}", b.groups[g].id, r[2])); }
            // (its own words are in it: those it has in every window)
            let own: Vec<&str> = b.draw.iter().filter(|d| d.g == g + 1).filter_map(|d| match &d.what { crate::board::What::Word { t, .. } => Some(t.as_str()), _ => None }).collect(); let on: Vec<&String> = told.iter().filter(|(q, t)| !own.contains(&t.as_str()) && { let m = meet([q[0] + 3.0, q[1] + 4.0, q[0] + q[2] - 3.0, q[1] + q[3] - 4.0], r); m[0] > 3.0 && m[1] > 3.0 && q[0] < r[0] - 4.0 }).map(|q| &q.1).collect(); if !on.is_empty() { bad.push(format!("{id} at {w}, {swipe}: {} on {on:?}", b.groups[g].id)); } }
    } again(a); } } assert!(bad.is_empty(), "{} places\n{}", bad.len(), bad.join("\n"));
}
#[test] fn somebody_alone_here_sees_their_page_too() {
    for (size, safe) in WINDOWS { let mut a = fresh(size[0], size[1]); a.house.rooms.truncate(1); a.stale.truncate(1); fits(&mut a, size, safe); a.show(Place::Swipe); a.frame(); a.frame(); assert_eq!(a.cur(), 0); let bad = covered(&mut a, 0, 0.0); let c = a.clear(); assert!(bad.is_empty() && c.foot - c.top > 150.0, "{size:?} {c:?}: {bad:?}"); again(a); }
}
/// A room from before there were years: what is pinned to it is in what is left of the window, however large the letters are.
#[test] fn nor_in_a_room_without_a_year() {
    let mut bad = vec![]; for (size, safe) in WINDOWS { let mut a = fresh(size[0], size[1]); fits(&mut a, size, safe); for id in ["kittie", "bam"] { let i = who(&a, id); a.house.rooms[i].era = None; a.house.rooms[i].page = a.house.rooms[0].page.clone(); assert!(a.house.rooms[i].page.things.len() > 2); for swipe in [true, false] { a.show(if swipe { Place::Swipe } else { Place::Page(i) }); a.deck = vec![i]; a.go.set(0.0); a.cover.set(0.0); a.out.set(if swipe { 0.0 } else { 1.0 }); a.frame();
        let all = a.frame(); let c = a.clear(); let top = a.view()[0]; for t in all[0].items.iter().filter(|t| matches!(t.quad.a[0] as i32, 1 | 2 | 3 | 8)) { let r = seen(t); if r[1] < c.top - 26.0 || r[3] > c.foot + 26.0 || r[2] > c.right + if c.right < a.w { 26.0 } else { 400.0 } { bad.push(format!("{id} {size:?} {swipe} {:?} in {c:?} {top}", r)); break; } } } } again(a); } assert!(bad.is_empty(), "{} places\n{}", bad.len(), bad.join("\n"));
}

// ---- one movement at a time
/// What is moving now, of all that brings one from a place into a page.
fn moving(a: &App) -> Vec<&'static str> { let s = |s: &Spring, n| (s.x != s.to).then_some(n); [s(&a.cover, "it grows"), s(&a.out, "what lay over it goes"), s(&a.lift, "something is lifted"), s(&a.dress, "it is dressed"), s(&a.go, "the pages pass"), a.slides().map(|_| "the screen slides")].into_iter().flatten().collect() }
/// Presses it, and watches until nothing moves any more: what moved, and where the page was each time (left, top and width in the window, how far it was turned, how large a point is).
fn watch(a: &mut App, i: usize, act: Act) -> (Vec<&'static str>, Vec<[f32; 5]>) {
    let p = spot(a, act).unwrap_or_else(|| panic!("{act:?}")); a.down(p[0], p[1]); a.up(); let (mut what, mut at) = (vec![], vec![]);
    for n in 0..240 { let m = moving(a); assert!(m.len() < 2, "at once: {m:?}"); for k in &m { if !what.contains(k) { what.push(*k); } }
        let all = a.frame(); if let Some((s, q)) = all.iter().find_map(|s| s.items.iter().find(|t| t.pic == Pic::Board(i as u32) && matches!(t.quad.a[0] as i32, 13 | 17)).map(|t| (s, &t.quad))) { at.push([s.at[0] + q.a[1] - q.b[0], s.at[1] + q.a[2] - q.b[1], q.b[0] * 2.0, if a.cur() == i { a.down_to(i) } else { f32::NAN }, a.zoom_of(i)]); }
        if m.is_empty() && n > 0 { break; } a.tick(1.0 / 60.0); } (what, at)
}
/// It goes one way only, without a jump at the end.
fn one_way(v: &[[f32; 5]], k: usize, most: f32, what: &str) { let v: Vec<f32> = v.iter().map(|r| r[k]).filter(|x| !x.is_nan()).collect(); let (up, down) = v.windows(2).fold((0.0f32, 0.0f32), |s, w| (s.0.max(w[1] - w[0]), s.1.max(w[0] - w[1]))); assert!(up.min(down) < 0.6, "{what}: {k} there and back {v:?}"); if let [.., a, b] = v[..] { assert!((b - a).abs() <= most, "{what}: {k} jumps at the end from {a} to {b}"); } }
#[test] fn a_page_opens_in_one_movement_and_goes_back_the_same_way() {
    for (size, safe) in [WINDOWS[1], WINDOWS[3], WINDOWS[7], WINDOWS[9]] { for (_, id) in eras() { for from in [Place::People, Place::Swipe] {
        let mut a = fresh(size[0], size[1]); a.fingers(size[0] < 760.0); fits(&mut a, size, safe); let i = who(&a, id); a.show(from); if from == Place::Swipe { a.deck = a.strangers_and_friends(i); a.go.set(0.0); } rest(&mut a); let named = format!("{id} {size:?} from {from:?}");
        if from == Place::People { for _ in 0..80 { if spot(&a, Act::Card(i)).is_some() { break; } a.wheel(size[0] * 0.5, size[1] * 0.6, 0.0, -60.0, 0); a.frame(); } rest(&mut a); }
        let (what, at) = watch(&mut a, i, Act::Card(i)); assert!(what.len() <= 1, "{named}: {what:?}"); for k in 0..5 { one_way(&at, k, 8.0, &named); } assert_eq!(a.place, Place::Page(i));
        // it is where it stays: nothing about it changes any more
        assert_eq!(a.clear(), a.clear_at(true), "{named}"); rest(&mut a); a.frame(); assert_eq!([a.down_to(i), a.zoom_of(i)], at.last().unwrap()[3..], "{named}");
        let (what, at) = watch(&mut a, i, Act::Back); assert!(what.len() <= 1, "back from {named}: {what:?}"); for k in 0..5 { one_way(&at, k, 8.0, &format!("back from {named}")); } assert_eq!(a.place, from); again(a);
    } } }
}
#[test] fn your_own_page_is_one_press_away_from_everywhere() {
    for (size, safe) in WINDOWS { for signed in [false, true] { let mut a = if signed { super::inside() } else { fresh(size[0], size[1]) }; a.fingers(size[0] < 760.0); fits(&mut a, size, safe);
        for from in super::super::ways::ROOTS { if from == Place::Swipe && size[0] < 760.0 { continue; } /* (there a whole page is, and the five are under it) */ a.show(from); a.cover.set(if from == Place::Swipe { 0.0 } else { 1.0 }); rest(&mut a);
            let p = spot(&a, Act::Card(0)).unwrap_or_else(|| panic!("{size:?} {from:?}")); assert!(p[0] > size[0] - 40.0 && p[1] < a.top, "{size:?} {from:?}: {p:?}"); tap(&mut a, p[0], p[1]); assert_eq!(a.place, Place::Page(0)); assert!(a.over.is_none() && spot(&a, Act::Dress).is_some());
            // and there is everything about you: what to set, and the way out
            if signed { assert!(spot(&a, Act::Desk(super::super::account::Do::Pass(0))).is_some()); } let v = a.spoken(); assert!(v.iter().any(|s| s.words == "ตั้งค่า" && s.at[1] < a.top + 10.0 && s.at[0] > size[0] - 200.0), "{size:?}: it stands where the face was");
            press(&mut a, Act::Set(Set::List)); assert_eq!(a.place, Place::Settings(Set::List)); let mut v = vec![]; for _ in 0..12 { v.extend(a.spoken().into_iter().map(|s| s.words)); a.slide(Pane::Settings, [0.0, -80.0]); a.frame(); } assert!(v.iter().any(|w| w.starts_with(if signed { "ออกจากระบบ" } else { "เข้าสู่ระบบ" })), "{v:?}"); a.act(Act::Back); a.act(Act::Back); rest(&mut a); assert_eq!(a.place, from); }
        // a face of yours in a list is you, too
        a.act(Act::Who(0)); assert_eq!((a.place, a.near.who), (Place::Page(0), None)); if !signed { again(a); } } }
}
/// Whoever asked their machine for less movement is there at once, and back at once. And a page that is opened to be dressed comes dressed.
#[test] fn nothing_moves_for_whoever_wants_it_still() {
    for (size, safe) in [WINDOWS[3], WINDOWS[9]] { let mut a = fresh(size[0], size[1]); a.still(true); a.fingers(size[0] < 760.0); fits(&mut a, size, safe); let i = who(&a, "luna"); for from in [Place::Feed, Place::People, Place::Swipe] { a.show(from); if from == Place::Swipe { a.deck = a.strangers_and_friends(i); a.go.set(0.0); } rest(&mut a); a.step_into(Act::Card(i)); assert!(moving(&a).is_empty(), "{size:?} {from:?}: {:?}", moving(&a)); assert_eq!(a.clear(), a.clear_at(true)); a.step_into(Act::Back); assert!(moving(&a).is_empty()); assert_eq!(a.place, from); } a.still(false); again(a); }
    for (size, safe) in [WINDOWS[3], WINDOWS[9]] { let mut a = fresh(size[0], size[1]); a.fingers(size[0] < 760.0); fits(&mut a, size, safe); a.show(Place::People); rest(&mut a); a.step_into(Act::Dress); assert!(a.dressing() && moving(&a).len() < 2, "{:?}", moving(&a)); again(a); }
}

/// The other way round: what a phone writes at the top, and what the app writes on its panes, goes by what really lies there, and not by the app being light or dark.
#[test] fn the_clock_and_the_five_go_by_what_lies_under_them() {
    use super::super::light::{parts, Parts}; use crate::pen::Pic; let one = |c: [u8; 4]| -> Parts { parts(16, 16, &c.repeat(256)) };
    // half a picture is half of it
    let p = parts(16, 16, &[[255u8, 255, 255, 255].repeat(8), [0, 0, 0, 255].repeat(8)].concat().repeat(16)); assert!(p[0][0] > 0.99 && p[7][0] < 0.01 && p[63][3] > 0.99);
    let contrast = chats::contrast; let phone = |dark: bool| { let mut a = fresh(402.0, 874.0); a.fingers(true); a.manner("th", dark); fits(&mut a, [402.0, 874.0], [62.0, 34.0]); a };
    for dark in [false, true] {
        // a room without a year stands in a place that was filmed: by night, by day, and one nobody has seen yet
        let mut a = phone(dark); let i = who(&a, "kittie"); a.house.rooms[i].era = None; a.show(Place::Swipe); a.deck = vec![i]; a.go.set(0.0); a.out.set(0.0); let w = a.world(i) as u32; a.frame(); assert!(a.top_is_dark(), "dark: {dark}, before it came: what is laid over such a room is dark");
        for (c, light) in [([14u8, 18, 46, 255], true), ([236, 238, 242, 255], false), ([14, 18, 46, 255], true)] { a.how_light(Pic::Poster(w), one(c)); a.frame(); a.frame(); assert_eq!(a.top_is_dark(), light, "dark: {dark}, {c:?}");
            // and the five are read on their pane
            let (t, _) = a.bars_in(); let g = [t.paper[0], t.paper[1], t.paper[2]]; let k = a.coat(&a.touch.light.foot, &t, 0.42, 0.72); let u = a.touch.light.foot[2]; let on: [f32; 3] = std::array::from_fn(|n| u[n] + (g[n] - u[n]) * k); assert_eq!(a.touch.light.foot.len(), 5); assert!(contrast(t.ink, on) > 5.0, "{c:?}: {k} {on:?}"); }
        a.show(Place::Page(i)); a.cover.set(0.0); a.out.set(1.0); a.frame(); assert!(a.top_is_dark());
        // a year: hers begins in dark blue, whatever paper the rest of it is on, and yours stays yours behind it
        let i = who(&a, "luna"); a.show(Place::Page(i)); a.cover.set(0.0); a.frame(); a.frame(); assert!(a.touch.light.top.is_some() && a.top_is_dark(), "dark: {dark}, dark blue under it"); let earn = who(&a, "earn"); a.show(Place::Page(earn)); a.cover.set(0.0); a.frame(); a.frame(); assert!(!a.top_is_dark(), "white paper");
        // half of it dark and half light: a little shade, and only there
        let i = who(&a, "mochi"); a.show(Place::Page(i)); a.cover.set(0.0); a.frame(); a.frame(); assert!(a.top_is_dark() && a.touch.light.shade > 0.05 && a.touch.light.shade < 0.4, "{}", a.touch.light.shade); a.show(Place::Feed); a.cover.set(1.0); a.frame(); a.frame(); assert_eq!((a.top_is_dark(), a.touch.light.shade), (dark, 0.0)); again(a);
    }
}
/// Beside a wide page stand a card, and the window one talks in: neither on something somebody put there themselves.
#[test] fn nor_a_picture_somebody_pasted_beside_their_page() {
    use warren_page::{edit_at_home, Kind, Op, Thing}; let mut bad = vec![]; let (mut n, mut away, mut kept) = (0, 0, 0); let share = |r: Box4, t: Box4| { let m = meet(r, t); m[0] * m[1] / ((t[2] - t[0]) * (t[3] - t[1])).max(1.0) }; let ends = |r: [f32; 4]| [r[0], r[1], r[0] + r[2], r[1] + r[3]];
    for (size, safe) in &WINDOWS[8..] { for (_, id) in eras() { for (from_right, up) in [(150.0, 0.18), (150.0, 0.8), (250.0, 0.5), (700.0, 0.4)] { let mut a = fresh(size[0], size[1]); fits(&mut a, *size, *safe); let i = who(&a, id); let z = a.zoom_of(i);
        let was = a.house.rooms[i].era.clone().unwrap(); let t = Thing { kind: Kind::Photo, photo: "era/parfait.jpg".into(), x: (a.w - from_right) / z, y: a.view()[1] * up / z, w: 180.0, ..Thing::default() }; a.house.rooms[i].era = Some(edit_at_home(&was, &[Op::add(&t)]).doc); a.stale[i] = true; a.web.rev += 1; let named = format!("{id} {size:?} {from_right} {up}");
        a.show(Place::Swipe); a.deck = vec![i]; a.go.set(0.0); a.out.set(0.0); rest(&mut a); a.frame(); let y = a.touch.beside.expect("it stands there").1; let high = a.touch.card; let card = |y: f32| [a.w - CARD - 24.0, y, a.w - 24.0, y + high]; let all: Vec<Box4> = a.owners_own(i, false).into_iter().map(ends).collect(); assert!(!all.is_empty(), "{named}"); n += all.len();
        let on = |y: f32| all.iter().map(|t| share(card(y), *t)).fold(0.0, f32::max); let mid = a.top + (a.h - high) / 2.0; if on(y) > on(mid) + 0.01 { bad.push(format!("{named}: worse than in the middle")); } if up != 0.5 && on(y) > 0.02 { bad.push(format!("{named}, going past: {:.0}% under the card at {y}", on(y) * 100.0)); }
        // stepping in moves nothing
        a.step_into(Act::Card(i)); for _ in 0..6 { a.tick(1.0 / 60.0); a.frame(); assert_eq!(a.touch.beside.map(|b| b.1), Some(y), "{named}: the card slides out where it was"); } rest(&mut a); a.frame();
        if a.roomy(i) { if a.page_talks(i) { kept += 1; } else { away += 1; assert!(a.hits.iter().any(|h| h.act == a.bonding(i).2), "{named}: then the way to talk to them is said in the bar"); } }
        if a.page_talks(i) { let (b, z) = a.laid(i).expect("a page"); let sight = a.sight(i); for (g, w) in b.groups.iter().enumerate().filter(|g| g.1.chat) { let o = b.off(g + 1, sight, 0.0, &[]); let r = ends([(w.at[0] + o[0]) * z, (w.at[1] + o[1]) * z + a.view()[0], w.at[2] * z, w.at[3] * z]); for t in a.owners_own(i, true).into_iter().map(ends) { let k = share(r, t); if k > 0.21 { bad.push(format!("{named}, opened: {:.0}% under the window one talks in", k * 100.0)); } } } }
        again(a); } } }
    assert!(n > 20 && away > 4 && kept > 4, "{n} {away} {kept}"); assert!(bad.is_empty(), "{} of them\n{}", bad.len(), bad.join("\n"));
}
