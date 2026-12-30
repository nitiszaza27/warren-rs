//! How people stand in lists and on cards: the same everywhere, and nothing in the way of what is written.
use super::*;
use super::super::{account::{Desk, Do}, crews::Part, stand::SAID};

/// The pieces of this picture that are painted, each where it can be seen: the middle of it, half its size, and where the pattern on it starts.
fn cloth(a: &mut App, key: &str) -> Vec<([f32; 4], [f32; 2])> { let p = a.pic(key); a.frame().iter().flat_map(|s| s.items.iter().filter(|i| i.pic == p && i.quad.a[0] == 12.0 && i.quad.b[1] > 15.0).map(|i| { let q = &i.quad; ([q.a[1], q.a[2], q.b[0], q.b[1]], [q.a[1] - q.b[0] + q.rect[2], q.a[2] - q.b[1] + q.rect[3]]) }).collect::<Vec<_>>()).collect() }
const ZEBRA: &str = "era/zebra2.png";
/// The window with only her in every list there is, so that what is hers can be told from everybody else's.
fn only(id: &str, w: f32, h: f32) -> (App, usize) { let mut s = sample(); for r in s.rooms.iter_mut().filter(|r| r.id != id) { r.era = None; } let a = open(s, w, h); let i = who(&a, id); (a, i) }

#[test] fn whoever_is_in_a_list_brings_their_cloth_into_all_of_them() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let (mut a, i) = only("kittie", w, h); a.act(Act::Tab(Place::Chats)); rest(&mut a); let at = |a: &mut App, whose: Act, t: &str| { let v = cloth(a, ZEBRA); let r: Vec<[f32; 4]> = a.hits.iter().filter(|x| x.act == whose).map(|x| [x.c[0], x.c[1], x.half[0], x.half[1]]).collect(); assert!(v.iter().any(|(q, _)| q[2] > 25.0 && r.iter().any(|r| (q[1] - r[1]).abs() < 1.0 && q[0] > r[0])), "{t} at {w}: {v:?} on {r:?}"); };
        at(&mut a, Act::Open(To::One(i)), "her chat"); a.act(Act::NewChat); shell(&mut a); rest(&mut a); at(&mut a, Act::Choose(i), "a new chat"); a.act(Act::Shut); rest(&mut a);
        let g = a.house.groups.iter().position(|g| g.crew.is_empty() && g.who.iter().any(|w| w == "kittie")).expect("a group with her"); a.act(Act::Desk(Do::Open(Desk::Folk(g)))); rest(&mut a); at(&mut a, Act::Card(i), "who is in a group"); a.act(Act::Shut); rest(&mut a);
        a.house.crews[0].faces.push("kittie".into()); a.show(Place::Keep(0, Part::People)); rest(&mut a); at(&mut a, Act::Who(i), "who is in a crew"); a.den.waiting = Some(vec![i]); a.show(Place::Keep(0, Part::Asks)); rest(&mut a); at(&mut a, Act::Who(i), "who asks to come in");
        a.den.banned = Some(vec![i]); a.show(Place::Keep(0, Part::Bans)); rest(&mut a); assert!(cloth(&mut a, ZEBRA).is_empty(), "whoever was put out brings nothing");
        if w < 500.0 { a.house.rooms[i].bond = Bond::Asks; a.act(Act::Tab(Place::People)); rest(&mut a); at(&mut a, Act::Card(i), "who asks to be a friend"); a.house.rooms[i].bond = Bond::Friend; a.texts.insert("find", "kittie".into()); rest(&mut a); at(&mut a, Act::Card(i), "whoever was looked for"); }
    }
}
#[test] fn whoever_is_not_wanted_or_not_known_brings_nothing() {
    let (mut a, i) = only("kittie", 390.0, 844.0); a.show(Place::Keep(0, Part::Rules)); rest(&mut a); assert!(cloth(&mut a, ZEBRA).is_empty()); let g = a.house.groups.iter().position(|g| g.crew.is_empty() && g.who.iter().any(|w| w == "kittie")).expect("a group with her"); a.house.rooms[i].bond = Bond::Blocked; a.act(Act::Desk(Do::Open(Desk::Folk(g)))); rest(&mut a); assert!(cloth(&mut a, ZEBRA).is_empty()); assert!(spot(&a, Act::Card(i)).is_none());
    a.act(Act::Shut); a.house.rooms[i].bond = Bond::Asks; a.house.rooms[i].asks_far = true; a.act(Act::Desk(Do::Open(Desk::Far))); rest(&mut a); assert!(cloth(&mut a, ZEBRA).is_empty()); a.act(Act::Shut); a.act(Act::Quiet(2)); a.house.rooms[i].bond = Bond::Friend; a.house.rooms[i].asks_far = false; a.act(Act::Tab(Place::Chats)); rest(&mut a); assert!(cloth(&mut a, ZEBRA).is_empty(), "nobody's style was wanted");
}
#[test] fn the_cloth_hangs_still_while_the_list_goes_past_and_a_list_at_rest_is_the_same_picture() {
    let (mut a, _) = only("kittie", 390.0, 500.0); a.act(Act::Tab(Place::Chats)); rest(&mut a); let was = cloth(&mut a, ZEBRA)[0]; let one = a.frame(); for _ in 0..240 { a.tick(1.0 / 60.0); } assert_eq!(a.frame(), one, "nothing to paint again");
    let scroll = |a: &mut App| { a.wheel(200.0, 300.0, 0.0, -30.0, 0); rest(a); }; scroll(&mut a); let now = cloth(&mut a, ZEBRA)[0]; let went = was.0[1] - now.0[1]; assert!(went > 20.0, "the plate went {went}"); assert!((was.1[1] - now.1[1]).abs() < 0.6, "and its cloth did not: {was:?} {now:?}");
    // asked for less that moves, it lies on the plate and goes with it
    for calm in [true, false] { a.still(calm); a.house.quiet = u8::from(!calm); let was = cloth(&mut a, ZEBRA)[0]; scroll(&mut a); let now = cloth(&mut a, ZEBRA)[0]; assert!(was.0[1] - now.0[1] > 20.0 && ((was.0[1] - now.0[1]) - (was.1[1] - now.1[1])).abs() < 0.6, "{was:?} {now:?}"); }
}
#[test] fn a_group_is_the_people_in_it_whatever_its_conversation_wears_and_a_crew_is_square() {
    let mut a = phone(); a.act(Act::Tab(Place::Chats)); let g = a.house.groups.iter().position(|g| g.id == "show").expect("a group"); let row = |a: &mut App| { rest(a); let r = a.hits.iter().find(|h| h.act == Act::Open(To::Many(g))).map(|h| (h.c, h.half)).expect("its row"); cloth(a, ZEBRA).into_iter().filter(|c| (c.0[1] - r.0[1]).abs() < 1.0).count() };
    assert_eq!(row(&mut a), 3, "a piece of each of the three"); for look in ["2007", "1998", "@me", "plain"] { a.house.groups[g].look = look.into(); assert_eq!(row(&mut a), 3, "{look}"); }
    assert!(a.spoken().iter().any(|s| s.words.starts_with("โชว์วันเสาร์ 🎸, 4 คน, ")), "and how many they are"); let c = a.crew_room(0).expect("a crew"); assert!(a.round_of(c, 40.0) < 8.0 && a.round_of(1, 40.0) == 20.0);
}
#[test] fn nobody_is_said_twice_where_their_page_is_seen() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = open(sample(), w, h); let i = who(&a, "kittie"); a.act(Act::Tab(Place::People)); rest(&mut a); for _ in 0..8 { a.slide(Pane::People, [0.0, -200.0]); rest(&mut a); if spot(&a, Act::Card(i)).is_some_and(|p| p[1] < a.top + a.h * 0.7) { break; } } let face = a.face(i);
        let over = |a: &mut App, i: usize| { let s = a.frame(); let win = a.covers.iter().find(|c| c.0 == i).expect("her page").1; (win, s.iter().flat_map(|s| s.items.iter()).filter(|t| t.pic == face && t.quad.b[0] > 6.0 && t.quad.a[1] > win[0] - 8.0 && t.quad.a[1] < win[0] + win[2] + 8.0 && t.quad.a[2] > win[1] - 8.0 && t.quad.a[2] < win[1] + win[3] + 50.0).count()) };
        let (win, n) = over(&mut a, i); assert_eq!(n, 0, "on a card at {w}"); let said: Vec<[f32; 4]> = a.spoken().iter().filter(|s| s.id.starts_with("Card") && s.words.contains("xX kittie Xx")).map(|s| s.at).collect(); assert_eq!(said.len(), 1, "her name once: {said:?} {win:?}");
        a.act(Act::Who(i)); rest(&mut a); assert_eq!(over(&mut a, i).1, 0, "nor on the one that opens at {w}");
        // a page nobody dressed is only a film: there they stand before it
        a.act(Act::Leave); a.house.rooms[i].era = None; rest(&mut a); assert!(over(&mut a, i).1 > 0, "somebody without a year at {w}");
    }
}
#[test] fn nothing_that_is_written_on_a_plate_lies_under_its_end_or_on_loud_cloth() {
    // a name of forty letters, and somebody who writes a great deal, on every plate there is
    for (w, h) in [(1470.0, 849.0), (760.0, 640.0), (390.0, 844.0), (320.0, 568.0)] { for lang in ["th", "en"] {
        let mut a = open(sample(), w, h); a.manner(lang, true); let names = ["พลอยไพลิน ศรีสุวรรณวงศ์ไพบูลย์ผู้มีชื่อยาวมาก", "the_longest_username_anybody_could_ever_have", "さくらんぼちゃんねる公式アカウントです"]; for (n, r) in a.house.rooms.iter_mut().enumerate().skip(1).filter(|r| !r.1.crew) { r.name = names[n % 3].into(); r.line = "a line that goes on and on, about nothing much, until somebody stops it".into(); r.unread = 12; }
        a.den.waiting = Some(vec![1, 2, 3, 4, 5]); let g = a.house.groups.iter().position(|g| g.id == "show").expect("a group");
        for k in 0..5 { match k { 0 => a.act(Act::Tab(Place::Chats)), 1 => a.act(Act::NewChat), 2 => { a.act(Act::Shut); a.act(Act::Desk(Do::Open(Desk::Folk(g)))); } 3 => { a.act(Act::Shut); a.show(Place::Keep(0, Part::Asks)); } _ => a.show(Place::Keep(0, Part::People)) } shell(&mut a); rest(&mut a); SAID.take(); a.frame(); let said = SAID.take();
            assert!(!said.is_empty(), "list {k} at {w}"); for (r, end) in &said { assert!(*end <= r[0] + r[2] + 0.5, "list {k} at {w} {lang}: words go to {end}, and may to {}", r[0] + r[2]); assert!(r[2] > 60.0, "list {k} at {w}: {} is no room for a name", r[2]); } }
    } }
}
#[test] fn a_long_name_leaves_room_for_what_was_said() {
    let mut a = phone(); let g = a.house.groups.iter().position(|g| g.id == "show").expect("a group"); for (name, want) in [("!SCREAMO MEW!", "!SCREAMO: ยาย"), ("xX kittie Xx", "xX kittie Xx: ยาย"), ("พลอยไพลิน ศรีสุวรรณวงศ์", "พลอยไพลิน: ยาย"), ("さくらんぼちゃんねる公式アカウント", "さくらんぼちゃんねる公…: ยาย")] { let i = who(&a, "mew"); a.house.rooms[i].name = name.into(); assert_eq!(a.last(To::Many(g)).0, want); }
}
#[test] fn whoever_listens_hears_all_of_a_name_and_who_it_is_first() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] { let mut a = open(sample(), w, h); let i = who(&a, "max"); a.house.rooms[i].name = "the_longest_username_anybody_could_ever_have".into(); a.house.rooms[i].face = String::new(); a.house.rooms[i].bond = Bond::Friend; for (go, act) in [(Act::Tab(Place::Chats), Act::Open(To::One(i))), (Act::Tab(Place::People), Act::Card(i))] { a.act(go); rest(&mut a); /* (all of its row, and not the edge of it at the foot of the window) */ for _ in 0..12 { if a.spoken().iter().any(|s| s.id == format!("{act:?}") && s.at[3] > 40.0) { break; } a.wheel(a.w * 0.1, a.h * 0.6, 0.0, -120.0, 0); rest(&mut a); }
        let v = a.spoken(); let said = v.iter().find(|s| s.id == format!("{act:?}")).unwrap_or_else(|| panic!("{act:?} at {w}: {v:#?}")); assert!(["", "ห้องของ "].iter().any(|b| said.words.starts_with(&format!("{b}the_longest_username_anybody_could_ever_have"))), "{} at {w}", said.words); } }
}

// ---- names, wherever there is little room for one
const NAMES: [&str; 6] = ["DYL@N", "xX kittie Xx", "โชว์วันเสาร์", "คุณผู้ใหญ่ฐิติ บู๊", "ปุ้มปุ้ย", "ゆき さくら"];
/// Somebody of every year there is.
fn five() -> (App, Vec<usize>) { let a = mac(); let v = eras().iter().map(|e| who(&a, e.1)).collect(); (a, v) }
#[test] fn a_small_name_is_letters_and_little_else_whatever_year_it_is_from() {
    let (mut a, all) = five(); for i in all { for t in NAMES { for size in [14.0, 16.0, 18.0, 20.0, 24.0, 40.0] {
        let items = a.pen(|a, pen| { let s = a.suit(i); a.lettered(pen, &s, t, [40.0, 40.0, 600.0], size); }); let kind = |k: f32| items.iter().filter(|q| q.quad.a[0] == k).count(); let far = |n: usize| { let v = items.iter().filter(|q| matches!(q.quad.a[0], 15.0 | 16.0)).map(|q| q.quad.a[n]); v.clone().fold(f32::MIN, f32::max) - v.fold(f32::MAX, f32::min) }; let year = a.suit(i).year.id();
        if size > 30.0 { if year == "2007" || year == "2001" { assert_eq!(kind(15.0), 1, "{t} of {year} at {size} is cut out of something"); } continue; }
        assert_eq!(kind(15.0), 0, "{t} of {year} at {size}: a picture in letters that small"); assert!(far(1) <= size * 0.22 && far(2) <= size * 0.22, "{t} of {year} at {size}: {} and {} from one edge of its line to the other", far(1), far(2));
    } } }
}
#[test] fn a_name_that_has_to_fit_is_cut_before_it_is_too_small_to_read() {
    let (mut a, all) = five(); for i in all { for t in ["pale static forever", "พลอยไพลิน ศรีสุวรรณวงศ์"] { a.pen(|a, pen| { let s = a.suit(i); let was = a.lettered(pen, &s, "ab กก", [0.0, 0.0, 600.0], 12.0); let now = a.lettered(pen, &s, t, [0.0, 0.0, 60.0], 14.0); assert!(now[1] >= was[1] * 0.8 && now[0] <= 61.0, "{t} of {}: {now:?} by {was:?}", s.year.id()); }); } }
}
#[test] fn a_vowel_under_a_name_does_not_lie_on_the_line_below_it() {
    let (mut a, all) = five(); for i in all { for t in NAMES { for (y, size, under) in [(4.0, 17.0, 25.5), (5.0, 20.0, 31.5), (6.5, 18.0, 29.5), (11.0, 24.0, 45.0)] { a.pen(|a, pen| {
        let s = a.suit(i); let [_, line, foot] = a.titled(pen, &s, t, [20.0, y, 400.0], size, under); assert!(foot <= line, "{t} of {} at {size}: its ink ends at {foot}, the line begins at {line}", s.year.id()); assert!((under..under + 1.6).contains(&line), "{t} of {} at {size}: the line went down to {line} from {under}", s.year.id());
    }); } } }
}
#[test] fn what_glitters_on_a_frame_stays_on_it() {
    let mut a = mac(); let i = who(&a, "kittie"); let s = a.suit(i); for r in [[40.0, 60.0, 300.0, 417.0], [10.0, 20.0, 733.0, 90.0]] { for k in 0..8 { let items = a.pen(|a, pen| s.year.glints(a, pen, [1.0, 0.0, 0.5], r, 7, k as f32 * 0.21)); assert!(items.len() > 20);
        for q in &items { let (c, h) = ([q.quad.a[1], q.quad.a[2]], [q.quad.b[0], q.quad.b[1]]); assert!(c[0] - h[0] >= r[0] - 0.01 && c[1] - h[1] >= r[1] - 0.01 && c[0] + h[0] <= r[0] + r[2] + 0.01 && c[1] + h[1] <= r[1] + r[3] + 0.01, "{c:?} {h:?} leaves {r:?}"); } } }
}
#[test] fn at_night_what_only_had_white_is_black_and_everybody_else_is_who_they_were() {
    let light = |c: [f32; 3]| c.map(|v| if v <= 0.04 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }).iter().zip([0.2126, 0.7152, 0.0722]).map(|(v, k)| v * k).sum::<f32>(); let by = |a: [f32; 3], b: [f32; 4]| { let (a, b) = (light(a), light([b[0], b[1], b[2]])); (a.max(b) + 0.05) / (a.min(b) + 0.05) };
    let (mut a, all) = five(); for i in all { let s = a.suit(i); let mut seen = vec![]; for dark in [false, true] {
        a.dark = dark; let c = a.cloth(&s); let id = s.year.id(); assert!(by(c.tone.ink, c.tone.paper) > 7.0 && by(c.tone.soft, c.tone.paper) > 4.0 && by(c.tone.ink, c.tone.lift) > 6.0, "{id}, dark {dark}: cannot be read");
        seen.push(light([c.tone.paper[0], c.tone.paper[1], c.tone.paper[2]])); let name = a.pen(|a, pen| { a.lettered(pen, &s, "ab", [0.0, 0.0, 200.0], 18.0); }).last().unwrap().quad.tint; if id == "2014" { assert!(by([name[0], name[1], name[2]], c.tone.paper) > 10.0, "the name, dark {dark}"); }
    } if matches!(s.year.id(), "2014" | "2016") { assert!(seen[0] > 0.9 && seen[1] < 0.02, "{seen:?}"); } else { assert_eq!(seen[0], seen[1], "{}", s.year.id()); } }
}
#[test] fn a_vowel_sits_on_its_letter_in_the_largest_words_there_are() {
    let mut ty = crate::text::Type::new(); for f in ["charm", "kanit", "itim", "mali", "chonburi", "sarabun"] { ty.add(f, std::fs::read(format!("../fonts/{f}.ttf")).expect("a font")); }
    for f in ["charm", "kanit", "itim", "mali", "chonburi", "sarabun", "pirata", "unifraktur", "greatvibes", "creepster"] { for t in ["ฉัน", "กัน", "นี"] {
        let m = ty.mask(t, Some(f), 600.0, 0.0); let rows: Vec<bool> = m.a.chunks(m.w).map(|r| r.iter().any(|v| *v > 0.3)).collect(); let last = rows.iter().rposition(|v| *v).unwrap(); let top = (0..=last).rev().take_while(|y| rows[*y]).last().unwrap(); let gap = (0..top).rev().take_while(|y| !rows[*y]).count(); let letter = (last - top) as f32;
        assert!(gap as f32 <= letter * 0.2, "{t} in {f}: {gap} empty rows over a letter {letter} high"); assert!((top as f32) < letter * 1.15, "{t} in {f}: {top} rows of vowel over a letter {letter} high");
    } }
}

// ---- what a talk stands on
/// It moves while somebody is there, comes to rest without a jump, and what is asked for less of does not begin.
#[test] fn the_air_behind_a_talk_slows_down_and_stands_where_it_is() {
    let mut a = mac(); let i = who(&a, "oat"); a.act(Act::Open(To::One(i))); rest(&mut a); a.stir(); let (mut was, mut most) = (a.breath(), 0f32);
    for _ in 0..60 * 20 { a.tick(1.0 / 60.0); let now = a.breath(); assert!(now >= was, "it went back"); most = most.max(now - was); was = now; } assert!(most > 0.015 && most < 0.018, "a sixtieth of a second takes {most}");
    for _ in 0..60 * 20 { a.tick(1.0 / 60.0); let now = a.breath(); assert!(now >= was && now - was < 0.018); was = now; } for _ in 0..120 { a.tick(1.0 / 60.0); } assert_eq!(a.breath(), was, "nobody did anything: it stands");
    assert!(!a.tick(1.0 / 60.0), "and no shell is asked to hurry for it"); a.stir(); for _ in 0..60 { a.tick(1.0 / 60.0); } assert!(a.breath() > was + 0.1 && a.breath() < was + 1.0, "it goes on from there");
    let mut a = mac(); a.still = true; let i = who(&a, "oat"); a.act(Act::Open(To::One(i))); a.stir(); let was = a.breath(); for _ in 0..120 { a.tick(1.0 / 60.0); } assert_eq!(a.breath(), was);
}
/// A wall fills its talk on a phone as on a desk; what is read and pressed has the quiet paper of that year instead.
#[test] fn a_year_is_a_place_in_a_talk_and_paper_under_a_list() {
    let mut a = mac(); for (id, name) in eras() { let i = who(&a, name); let s = a.suit(i); assert!(!s.year.bare() && s.year.air(), "{id}: words on it need a plate, and something moves");
        for (w, h) in [(390.0, 700.0), (760.0, 800.0)] { let r = [0.0, 0.0, w, h]; let pics = |v: &[Item]| v.iter().filter(|q| matches!(q.pic, Pic::Photo(_))).map(|q| q.quad.b[0] * q.quad.b[1] * 4.0 /* (one of them stands on its end) */).sum::<f32>() / (w * h);
            let wall = a.pen(|a, pen| a.wall(pen, &s, r)); assert!(pics(&wall) > 0.7, "{id} at {w}: only {} of its wall is a picture", pics(&wall)); if w < 500.0 && !matches!(id, "1998" | "2020") { let paper = a.pen(|a, pen| a.paper(pen, &s, r)); assert_eq!(pics(&paper), 0.0, "{id}: a list lies on a picture"); } } }
}
