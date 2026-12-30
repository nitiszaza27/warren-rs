//! A new year brings a page and a few pieces, and everything else follows. Two made-up ones that bring nothing more (suit/trial.rs)
//! go through every place in the app here, beside two that have it all: what one can do there has to be the same, and all of it read.
use super::*;
use super::super::{chats::contrast, dress::{Do, Tray}, era::ERAS, over::Over, settings::Set, shelf::Shelf, suit::LOOKS, trial};
use std::collections::{BTreeMap, BTreeSet};

/// They are there as long as this is.
struct Tried;
fn tried() -> Tried { trial::put(true); Tried }
impl Drop for Tried { fn drop(&mut self) { trial::put(false); } }
/// The two on trial.
const PAIR: [&str; 2] = ["1994", "2018"];
const FULL: [&str; 2] = ["2001", "2007"];

/// The sample house, everybody in one of two years.
fn house(years: [&str; 2], w: f32, h: f32) -> App {
    let mut o = sample(); for (k, r) in o.rooms.iter_mut().enumerate() { r.era = Some(Wear { id: years[k % 2].into(), ..Wear::default() }); r.look = String::new(); r.top = ["raven", "luna", "yuki", "earn"].map(String::from).to_vec(); }
    let mut a = open(o, w, h); for f in ["anton", "tinos-700", "marker", "michroma"] { a.kit().ty.add(f, std::fs::read(format!("../fonts/{f}.ttf")).expect("a font")); } a.news_here(); a.house.crews[0].me.as_mut().expect("in it").owner = true; a
}
/// Goes to all of it, and shows each place from its top to its foot.
fn walk(a: &mut App, mut see: impl FnMut(&mut App, &str)) {
    let mut down = |a: &mut App, name: &str| { rest(a); for n in 0..60 { see(a, name); let was = seen_now(a); a.wheel(a.w * 0.45, a.top + a.h * 0.6, 0.0, -a.h * 0.7, 0); rest(a); if n > 0 && seen_now(a) == was { break; } } };
    for p in [Place::Feed, Place::Swipe, Place::Crews, Place::Chats, Place::People] { a.act(Act::Tab(p)); down(a, &format!("{p:?}")); }
    for i in [1, 2] { a.act(Act::Open(To::One(i))); down(a, "a conversation"); if i == 1 { a.act(Act::Looks); down(a, "its looks"); a.act(Act::Shut); } a.act(Act::Menu(To::One(i), 0)); down(a, "what one can do with a message"); a.act(Act::Shut); a.act(Act::Who(i)); down(a, "a card"); a.act(Act::Leave); rest(a); }
    a.act(Act::Open(To::Many(0))); down(a, "a group"); a.act(Act::Tab(Place::Feed)); a.act(Act::Pop(To::One(2))); down(a, "a small window"); a.act(Act::PopShut);
    a.act(Act::Post(0)); down(a, "a post"); a.act(Act::Shut); rest(a); a.act(Act::Story(1)); down(a, "a story"); a.act(Act::Shut); rest(a);
    for x in [Act::NewPost, Act::NewStory, Act::NewChat, Act::Plus] { a.act(x.clone()); down(a, &format!("{x:?}")); a.act(Act::Shut); rest(a); }
    for c in 0..2 { a.show(Place::Crew(c)); down(a, "a crew"); } for p in [crews::Part::Make, crews::Part::Menu, crews::Part::Front, crews::Part::People, crews::Part::Person(1), crews::Part::Ranks, crews::Part::Invite] { a.show(Place::Keep(0, p)); down(a, &format!("{p:?}")); }
    a.act(Act::Tab(Place::Feed)); a.show(Place::Notes); down(a, "what happened"); for s in [Set::List, Set::Account, Set::Write, Set::Seen, Set::Blocked, Set::Style, Set::Ais, Set::Warren] { a.show(Place::Settings(s)); down(a, &format!("{s:?}")); }
    for k in [Shelf::Pics, Shelf::Words, Shelf::Friends, Shelf::Book] { a.show(Place::Page(1)); rest(a); a.lift_up(Over::Shelf(1, k)); down(a, &format!("{k:?} of a page")); a.act(Act::Shut); rest(a); }
}
fn seen_now(a: &App) -> Vec<(String, [i32; 2])> { a.hits.iter().map(|h| (format!("{:?}", h.act), h.c.map(|v| v.round() as i32))).collect() }
/// What is written now and can hardly be read on what lies under it, where that is one colour.
pub(super) fn faint(a: &mut App) -> Vec<String> {
    a.kit().heard = Some(vec![]); let scenes = a.frame(); let heard = a.kit().heard.take().unwrap_or_default(); let mut o = vec![]; let inside = |q: [f32; 4], c: [f32; 2]| c[0] >= q[0] && c[0] <= q[2] && c[1] >= q[1] && c[1] <= q[3];
    for (z, s) in scenes.iter().enumerate().filter(|(_, s)| s.at == [0.0; 2]) { for (n, t) in s.items.iter().enumerate() {
        let q = &t.quad; let op = q.tint[3] * q.b[3]; let c = [q.a[1], q.a[2]]; if !matches!(q.a[0] as i32, 3 | 16) || op < 0.5 || q.m != [0.0; 4] || !inside(q.clip, c) { continue; }
        // (something solid was laid over it since, in this scene or in one above it: nobody sees it)
        if s.items[n + 1..].iter().chain(scenes[z + 1..].iter().filter(|s| s.at == [0.0; 2]).flat_map(|s| &s.items)).map(|i| &i.quad).any(|p| (matches!(p.a[0] as i32, 11) && p.m[0] == 0.0 && p.m[2] == 0.0 && p.tint[3] * p.b[3] > 0.85 || p.a[0] as i32 == 13 && p.b[0].min(p.b[1]) > 40.0 && p.b[3] > 0.85) && (c[0] - p.a[1]).abs() < p.b[0] && (c[1] - p.a[2]).abs() < p.b[1] && inside(p.clip, c)) { continue; }
        let mut under: Option<[f32; 3]> = None; for p in s.items[..n].iter().map(|i| &i.quad) {
            let (d, r) = ([c[0] - p.a[1], c[1] - p.a[2]], -p.a[3]); let d = [d[0] * r.cos() - d[1] * r.sin(), d[0] * r.sin() + d[1] * r.cos()]; if d[0].abs() > p.b[0] || d[1].abs() > p.b[1] || !inside(p.clip, c) { continue; } let k = p.tint[3] * p.b[3];
            match p.a[0] as i32 { 3 | 15 | 16 => {} 11 if p.m[0] > 0.0 || p.m[2] > 0.0 => {} 11 if k > 0.97 => under = Some([p.tint[0], p.tint[1], p.tint[2]]), 11 => if let Some(u) = &mut under { for i in 0..3 { u[i] += (p.tint[i] - u[i]) * k; } }, _ if k < 0.02 => {} _ => under = None }
        }
        let Some(u) = under else { continue }; let ink: [f32; 3] = std::array::from_fn(|i| u[i] + (q.tint[i] - u[i]) * op); let v = contrast(ink, u); if v < 3.0 { let word = heard.iter().find(|h| (h.0[0] + h.0[2] / 2.0 - c[0]).abs() < 3.0 && (h.0[1] + h.0[3] / 2.0 - c[1]).abs() < h.0[3]).map(|h| h.1.as_str()); if word.is_none() && op < 0.97 { continue; /* dim because it cannot be pressed now */ } o.push(format!("{:?} {v:.1} at {:.0},{:.0} {ink:.2?} on {u:.2?}", word.unwrap_or("an icon"), c[0], c[1])); }
    } } o
}
/// All one can do in each place.
fn acts(a: &mut App) -> BTreeMap<String, BTreeSet<String>> {
    let mut m = BTreeMap::<String, BTreeSet<String>>::new(); walk(a, |a, name| { let v = m.entry(name.into()).or_default(); let page = if a.place.paged() { a.touch.page.1 } else { 0 }; for h in &a.hits[page..] {
        // (how many years there are, which number a picture has, and what stands on somebody's page itself: that is the page's)
        match h.act { Act::Dye(..) | Act::Era(_) | Act::Year(_) | Act::Crew(crews::Do::Year(_)) => {} Act::Do(_) | Act::Visit(_) | Act::Nudge | Act::Random | Act::Pop(_) => {} Act::Peek(_) => { v.insert("Peek".into()); } _ => { v.insert(format!("{:?}", h.act)); } }
    } }); m
}
#[test] fn every_place_offers_the_same_whatever_year_people_are_in() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let full = acts(&mut house(FULL, w, h)); let _t = tried(); let least = acts(&mut house(PAIR, w, h)); let mut bad = vec![];
        for (k, f) in &full { let l = least.get(k).cloned().unwrap_or_default(); let (a, b): (Vec<_>, Vec<_>) = (f.difference(&l).collect(), l.difference(f).collect()); if !a.is_empty() || !b.is_empty() { bad.push(format!("{w} {k}: missing {a:?}, more {b:?}")); } } assert!(bad.is_empty(), "{}", bad.join("\n"));
    }
}
#[test] fn everything_can_be_read_in_a_year_that_brings_little() {
    reads(PAIR);
}
#[test] fn everything_can_be_read_in_the_ones_somebody_new_begins_with() { reads(["2022", "2023"]); }
#[test] fn and_in_the_third_of_them() { reads(["2024", "1994"]); }
fn reads(two: [&str; 2]) {
    let _t = tried(); let mut bad = BTreeSet::new(); for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] { for dark in [false, true] { for quiet in [0, 1, 2] {
        if quiet > 0 && w > 1000.0 { continue; } let mut a = house(two, w, h); a.manner("th", dark); a.house.quiet = quiet; walk(&mut a, |a, name| for f in faint(a) { bad.insert(format!("{name} ({w}, dark {dark}, quiet {quiet}): {f}")); });
        for (_, p) in a.wants() { if let Some(f) = p.strip_prefix("era/") { assert!(std::path::Path::new(&format!("../eras/art/{f}")).exists(), "{p}"); } }
    } } } assert!(bad.is_empty(), "{} of them:\n{}", bad.len(), bad.into_iter().collect::<Vec<_>>().join("\n"));
}
#[test] fn it_can_be_chosen_wherever_one_chooses() {
    let _t = tried(); let all = eras().len() + LEAST.len(); assert_eq!((ERAS.len(), LOOKS.len()), (all, all + suit::Year::cores().count() + 3)); for (w, h) in [(1470.0, 849.0), (390.0, 844.0), (320.0, 568.0)] {
        // for one's own page, for a conversation, for a crew
        let mut a = house(FULL, w, h); a.show(Place::Page(0)); rest(&mut a); a.act(Act::Dress); rest(&mut a); a.act(Act::Dressing(Do::Open(Tray::Years))); rest(&mut a); let kit = |a: &App, seen: &mut BTreeSet<usize>| { seen.extend(a.hits.iter().filter(|h| h.c[0] > 0.0 && h.c[0] < a.w).filter_map(|h| if let Act::Era(k) = h.act { (k < all).then_some(k) } else { None })); a.hits.iter().rev().find(|h| matches!(h.act, Act::Era(_))).map(|h| h.c) }; let mut seen = BTreeSet::new(); /* (it begins at the one that is worn) */ for by in [600.0, -60.0] { for _ in 0..all * 2 { let Some(p) = kit(&a, &mut seen) else { break }; a.wheel(p[0], p[1], by, 0.0, 0); rest(&mut a); } } let want: BTreeSet<usize> = (0..all).filter(|k| ERAS[*k].0 != FULL[0]).collect(); assert_eq!(seen, want, "{w}: the years there are, but for the one that is worn");
        for y in LEAST { let k = ERAS.iter().position(|e| e.0 == y).expect("there"); a.act(Act::Era(k)); rest(&mut a); assert_eq!(a.house.rooms[0].era.as_ref().map(|e| e.id.as_str()), Some(y)); assert!(a.worn(0).is_some()); }
        let mut a = house(FULL, w, h); a.act(Act::Open(To::One(1))); rest(&mut a); a.act(Act::Looks); rest(&mut a); let mut seen = BTreeSet::new(); for _ in 0..LOOKS.len() * 2 { a.frame(); seen.extend(a.hits.iter().filter_map(|h| if let Act::Dye(_, k) = h.act { Some(k) } else { None })); let Some(p) = a.hits.iter().rev().find(|h| matches!(h.act, Act::Dye(..))).map(|h| h.c) else { break }; a.wheel(p[0], p[1], -120.0, -60.0, 0); rest(&mut a); } assert_eq!(seen.len(), LOOKS.len() - 1, "{w}: {seen:?}"); /* (the rain is not offered) */
        a.show(Place::Keep(usize::MAX, crews::Part::Make)); rest(&mut a); let mut seen = BTreeSet::new(); /* (on a phone they are a row that goes on to the side) */ for _ in 0..all * 2 { a.frame(); let v: Vec<_> = a.hits.iter().filter_map(|h| if let Act::Crew(crews::Do::Year(k)) = h.act { Some((k, h.c, h.half)) } else { None }).collect(); seen.extend(v.iter().filter(|(_, c, half)| half[0] * 2.0 > 30.0 && c[0] - half[0] >= 0.0 && c[0] + half[0] <= w).map(|v| v.0)); let Some(p) = v.last().map(|v| v.1) else { break }; a.wheel(p[0].min(w - 20.0), p[1], -120.0, -60.0, 0); rest(&mut a); } assert_eq!(seen.len(), all, "{w}: {seen:?}");
    }
}
#[test] fn its_page_is_a_page() { let _t = tried(); for y in LEAST { super::play_tests::press_all((y, "oat")); } }
#[test] fn its_page_can_be_dressed() { let _t = tried(); for y in LEAST { super::dressing::hands_and_ai(y); } }
#[test] fn a_year_this_app_does_not_know_is_the_nearest_it_has() {
    let last = suit::Year::all().last().expect("years").id(); let mut a = house(["1996", "2031"], 1470.0, 849.0); assert_eq!((a.suit(0).year.id(), a.suit(1).year.id()), ("1998", last)); for (i, y) in [(0, "1998"), (1, last)] { a.show(Place::Page(i)); rest(&mut a); assert!(std::ptr::eq(a.worn(i).expect("a page"), board::of(y).expect("one"))); }
}
#[test] fn the_website_gets_its_colours_too() {
    let _t = tried(); let mut a = inside(); let v = who(&a, "01a-vex"); a.asks(); let sent = |a: &mut App, look: &str| { a.house.rooms[v].look = look.into(); a.net_look(To::One(v)); let c = calls(&a.asks()); a.answer(c[0].0, 200, "{}"); c[0].3["theme"].clone() };
    let full = sent(&mut a, "2014"); for y in LEAST { let t = sent(&mut a, y); assert_eq!(t["preset"], json!(format!("era-{y}"))); for (k, _) in full["palette"].as_object().expect("colours") { assert!(t["palette"][k].as_str().is_some_and(|c| c.len() == 7 && c.starts_with('#')), "{y}: {k} in {t}"); } assert_eq!(t.as_object().map(|o| o.len()), full.as_object().map(|o| o.len()), "{y}: {t}"); }
}
