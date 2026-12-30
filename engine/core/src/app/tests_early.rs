//! What is made before anybody needs it (early.rs).
use super::*;

/// Letters and bodies that were cut since the last time, and how many of them somebody waits for.
fn cut(a: &mut App) -> [usize; 2] { let p = std::mem::take(&mut a.kit().puts); [p.len(), p.iter().filter(|p| !p.early()).count()] }
/// The people whose pages can be opened from here, by a press that is really there.
fn there(a: &App) -> Vec<(usize, [f32; 2])> { let mut v: Vec<(usize, [f32; 2])> = vec![]; for h in &a.hits { if let Act::Card(i) | Act::Who(i) = h.act && matches!(a.hit(h.c), Act::Card(k) | Act::Who(k) if k == i) && !v.iter().any(|v| v.0 == i) { v.push((i, h.c)); } } v }
fn step(a: &mut App) -> bool { let on = a.tick(1.0 / 120.0); a.frame(); on }

#[test] fn a_page_that_can_be_pressed_has_its_letters_before_it_is() {
    for make in [mac as fn() -> App, phone] {
        let mut a = make(); a.act(Act::Tab(Place::People)); rest(&mut a); a.frame(); cut(&mut a); let who = there(&a); assert!(who.len() > 2, "nobody is here");
        // a little in each frame, nobody waits for any of it, and then it is over: a window at rest is left alone
        let asked = a.wanted.len(); for _ in 0..13 { step(&mut a); cut(&mut a); } /* (a shell goes on for four tenths of a second after the last thing that moved) */ let mut most = 0; let mut n = 0; while step(&mut a) { n += 1; assert!(n < 2000, "it never ends"); let [all, waits] = cut(&mut a); assert_eq!(waits, 0); most = most.max(all); } assert!(n > 3 && most > 0 && most < 120, "{n} frames, {most} in one"); for _ in 0..5 { assert!(!step(&mut a)); }
        let (i, _) = *who.iter().find(|(i, _)| a.worn(*i).is_some() && a.ready_early(*i)).expect("somebody with a year"); assert_eq!(a.wanted.len(), asked, "no picture is asked for");
        // and what is cut as it opens is next to nothing: what the app itself lays over a page
        a.act(Act::Card(i)); let mut late = 0; for _ in 0..60 { step(&mut a); late += cut(&mut a)[1]; }
        let mut b = make(); b.act(Act::Tab(Place::People)); rest(&mut b); b.frame(); b.early.done = (0..b.house.rooms.len()).collect(); b.early.of = (b.kit().turn, [b.w, b.full].map(f32::to_bits)); cut(&mut b); b.act(Act::Card(i)); let mut cold = 0; for _ in 0..60 { step(&mut b); cold += cut(&mut b)[1]; }
        assert!(cold > 20 && late * 4 < cold, "{late} of {cold}");
    }
}
#[test] fn whoever_a_finger_is_on_comes_first() {
    let mut a = phone(); a.act(Act::Tab(Place::People)); rest(&mut a); a.frame(); let who = there(&a); let (i, at) = *who.iter().rev().find(|(i, _)| a.worn(*i).is_some()).expect("somebody with a year"); a.early.done.clear();
    a.down(at[0], at[1]); for _ in 0..40 { step(&mut a); } assert_eq!(a.early.done, [i]); a.up();
}
/// A page looks the same whether its letters were there or not, and so does everything else that is kept about it.
#[test] fn nobody_can_tell_that_it_was_made_early() {
    let mut a = phone(); a.act(Act::Tab(Place::People)); rest(&mut a); a.frame(); let i = there(&a).into_iter().map(|w| w.0).find(|i| a.worn(*i).is_some()).expect("somebody with a year"); let mut b = phone(); b.act(Act::Tab(Place::People)); rest(&mut b); b.frame();
    let kept = |a: &App| (a.place, a.rolls.get(&Pane::Window(i)).copied(), a.hits.len(), (a.web.seen.len(), a.web.flow.len(), a.web.laid.len()), (a.photos.clone(), a.ratios.len()), a.wanted.clone(), a.saved()); let was = kept(&a); let mut n = 0; while !a.letters(i, 60, false) { n += 1; assert!(n < 400); } assert_eq!(kept(&a), was);
    // where everything stands, and what it is; not where on the sheet its letters are
    let page = |a: &mut App| { a.stand = Some(3.0); a.act(Act::Card(i)); for _ in 0..90 { a.tick(1.0 / 60.0); } a.frame(); a.web.seen[&i].1.iter().map(|q| { let v = &q.quad; (q.pic, v.a.map(f32::to_bits), v.b.map(f32::to_bits), v.clip.map(f32::to_bits), v.tint.map(f32::to_bits)) }).collect::<Vec<_>>() }; let (x, y) = (page(&mut a), page(&mut b)); assert!(x.len() > 20); assert_eq!(x, y);
}
/// The frame in which a page opens is the one all of this is for: nothing is made in it for anybody else.
#[test] fn the_frame_that_opens_a_page_does_nothing_else() {
    for make in [mac as fn() -> App, phone] { let mut a = make(); a.act(Act::Tab(Place::People)); rest(&mut a); a.frame(); assert!(there(&a).len() > 2); let i = there(&a)[1].0; let id = a.house.rooms[i].id.clone(); a.early.done.clear(); a.early.moved = -9.0; cut(&mut a);
        a.enter(&id); a.tick(1.0 / 120.0); a.frame(); assert!(a.kit().puts.iter().all(|p| !p.early())); assert!(!a.early.on && a.early.done.is_empty()); }
}
