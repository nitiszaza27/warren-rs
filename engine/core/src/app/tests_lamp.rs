//! The remote on the page of 2020: every key does what is printed on it, for whoever presses it and nobody else, and the light is the owner's again for whoever comes in.
use super::{super::{lamp::Key, play::Deed}, play_tests::{As, SIZES, again, at}, *};
use std::collections::HashSet;

fn press(a: &mut App, k: Key) { a.act(Act::Do(Deed::Lamp(k))); rest(a); }
fn owners(a: &App, i: usize) -> f32 { a.house.rooms[i].era.as_ref().expect("a year").hue }
fn sees(a: &App, i: usize) -> f32 { a.light_of(i, owners(a, i)) }

#[test] fn every_key_is_there_and_says_what_it_does() {
    for size in SIZES {
        let (a, i) = at(size, "2020", "vin", As::Friend, false); let b = a.worn(i).expect("a page"); let on = |k: Key| b.hits.iter().filter(|h| a.does(i, None, h.act.as_deref()) == Some(Act::Do(Deed::Lamp(k)))).count();
        for k in [Key::On, Key::Off, Key::Up, Key::Down, Key::White, Key::Flash, Key::Strobe, Key::Fade, Key::Smooth, Key::Back] { assert_eq!(on(k), 1, "{size:?} {k:?}"); }
        let all: Vec<u16> = b.hits.iter().filter_map(|h| match Key::of(h.act.as_deref()?.strip_prefix("light:")?)? { Key::Turn(d) => Some(d), _ => None }).collect(); assert_eq!((all.len(), all.iter().collect::<HashSet<_>>().len()), (15, 15), "{size:?}");
        // its paint is no smaller than a finger, where it is a finger that presses
        if b.w < 1000.0 { for h in b.hits.iter().filter(|h| h.act.as_deref().is_some_and(|t| t.starts_with("light:"))) { assert!(h.at[2] >= 44.0 && h.at[3] >= 44.0, "{:?} is {:?}", h.act, h.at); } } again(a);
    }
}
#[test] fn a_visitor_turns_the_light_for_themselves() {
    let (mut a, i) = at(SIZES[0], "2020", "vin", As::Friend, false); let before = owners(&a, i); a.asks();
    press(&mut a, Key::Turn(125)); assert!((sees(&a, i) - before).abs() > 1.0); assert_eq!(owners(&a, i), before, "it is still their room"); assert!(!a.asks().iter().any(|k| matches!(k, Ask::Save | Ask::Call { .. } | Ask::Card { .. })), "nobody is told");
    assert!(a.holds(i, "lamp") && !a.holds(i, "lamp:off")); press(&mut a, Key::Off); assert!(a.holds(i, "lamp:off")); let green = sees(&a, i); press(&mut a, Key::On); assert!(!a.holds(i, "lamp:off") && sees(&a, i) == green, "it comes on as it was"); press(&mut a, Key::On); assert!(!a.holds(i, "lamp") && sees(&a, i) == before);
    press(&mut a, Key::White); assert_eq!(sees(&a, i), crate::board::WHITE); let g = crate::board::turned([1.0, 0.2, 0.7], sees(&a, i)); assert!(g[0] == g[1] && g[1] == g[2] && g[0] > 0.5, "{g:?}");
    // somebody else, and back: as the owner has it
    go(&mut a, "luna"); let id = a.house.rooms[i].id.clone(); go(&mut a, &id); assert!(!a.holds(i, "lamp") && sees(&a, i) == before); again(a);
}
#[test] fn what_is_taken_home_is_what_was_seen() {
    let (mut a, i) = at(SIZES[0], "2020", "vin", As::Friend, false); press(&mut a, Key::Turn(125)); let green = sees(&a, i); a.act(Act::Wear(i)); rest(&mut a); let mine = owners(&a, 0); assert_eq!(a.house.rooms[0].era.as_ref().unwrap().id, "2020"); assert!((mine - green).abs() < 0.02, "{mine} {green}"); again(a);
    // white is no colour a page can have, so it is theirs
    let (mut a, i) = at(SIZES[0], "2020", "vin", As::Friend, false); let theirs = owners(&a, i); press(&mut a, Key::White); a.act(Act::Wear(i)); rest(&mut a); assert_eq!(owners(&a, 0), theirs); again(a);
}
#[test] fn at_home_it_is_the_light_of_the_room() {
    let (mut a, _) = at(SIZES[0], "2020", "vin", As::Owner, false); press(&mut a, Key::Turn(125)); let hue = owners(&a, 0); assert!(hue.abs() > 1.0 && sees(&a, 0) == hue && !a.holds(0, "lamp"), "{hue}"); again(a);
}
#[test] fn by_itself_it_never_goes_faster_than_a_second() {
    for k in [Key::Flash, Key::Strobe, Key::Fade, Key::Smooth] {
        let (mut a, i) = at(SIZES[0], "2020", "vin", As::Friend, false); a.still(false); a.act(Act::Do(Deed::Lamp(k))); let mut seen: Vec<(u32, bool)> = vec![]; let mut turns = 0;
        for _ in 0..(60 * 7) { a.tick(1.0 / 60.0); let now = (sees(&a, i).to_bits(), a.holds(i, "lamp:half")); if seen.last() != Some(&now) { if !seen.is_empty() { turns += 1; } seen.push(now); } }
        match k { Key::Flash | Key::Strobe => assert!((5..=8).contains(&turns), "{k:?} changed {turns} times in seven seconds"), _ => { assert!(turns > 60, "{k:?} stands still"); let step = seen.windows(2).map(|w| (f32::from_bits(w[1].0) - f32::from_bits(w[0].0)).abs()).fold(0.0, f32::max); assert!(step < 0.05, "{k:?} jumps by {step}"); } } again(a);
        // whoever asked for less that moves gets one colour a press
        let (mut a, i) = at(SIZES[0], "2020", "vin", As::Friend, false); a.still(true); press(&mut a, k); let one = sees(&a, i); rest(&mut a); assert_eq!(sees(&a, i), one); press(&mut a, k); assert!(sees(&a, i) != one); again(a);
    }
}
/// With something of the owner's behind it there is no wall and no strip of lights left, on either size; and the remote turns that down, too.
#[test] fn it_dims_what_somebody_put_behind_their_page() {
    for size in SIZES { let (mut a, i) = at(size, "2020", "vin", As::Friend, false); let b = a.worn(i).expect("a page"); assert!(!b.base.skies.is_empty(), "{size:?}");
        for (n, d) in b.draw.iter().enumerate() { if let crate::board::What::Tile { a: k, .. } = &d.what && ["v_room.jpg", "v_dark.png", "v_led.jpg", "v_led2.jpg"].contains(&b.art[*k].0.as_str()) && d.at.is_some_and(|r| r[2] > size[0].min(1000.0) * 0.6) { assert!(b.base.skies.contains(&n), "{size:?}: {} stays at {:?}", b.art[*k].0, d.at); } }
        a.house.rooms[i].era.as_mut().expect("a year").ground = "era/velvet.jpg".into(); a.web.rev += 1; rest(&mut a); let over = |a: &mut App| { a.frame(); let v = &a.web.seen[&i].1; let tall = || v.iter().filter(|t| t.quad.b[1] > 200.0); let w = tall().map(|t| t.quad.b[0]).fold(0.0, f32::max); tall().filter(|t| t.quad.b[0] > w * 0.99).count() };
        let lit = over(&mut a); press(&mut a, Key::Off); assert!(a.holds(i, "lamp:off")); assert_eq!(over(&mut a), lit + 1, "{size:?}: it lies in the dark"); press(&mut a, Key::On); assert_eq!(over(&mut a), lit, "{size:?}"); again(a); }
}
