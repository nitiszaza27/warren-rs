//! The looks of a conversation: they are found by the word one would look for them by, they can be read, and two people see the same.
use super::*;
use super::super::{chats::contrast, suit::{found::{self, For, PARTS}, Year, LOOKS}};
use super::with_somebody::*;

fn first(q: &str) -> &'static str { let all: Vec<usize> = (0..LOOKS.len()).collect(); found::seek(q, &all, |k| LOOKS[k]).first().map_or("nothing", |k| LOOKS[*k]) }
#[test] fn a_look_is_found_by_the_word_one_would_type() {
    for y in Year::cores().chain(Year::all()) { let f = found::of(y.id()).unwrap_or_else(|| panic!("{} is not in found.rs", y.id())); assert_eq!(first(f.word), y.id(), "{}", f.word); assert!(!f.line.is_empty() && !f.whom.is_empty(), "{}", f.id); assert_ne!(crate::say::Lang::English.say(f.line), f.line, "{}: in English as well", f.line); }
    for (q, id) in [("weird core", "weirdcore"), ("WEIRD", "weirdcore"), ("wierdcore", "weirdcore"), ("ดวงตา", "weirdcore"), ("dream", "dreamcore"), ("พาสเทล", "dreamcore"), ("โบว์", "coquette"), ("ลูกไม้", "coquette"), ("พระจันทร์", "sunmoon"), ("Sun Moon", "sunmoon"), ("matching", "sunmoon"), ("กุญแจ", "lovelock"), ("เพื่อนซี้", "bff"), ("y2k", "2001"), ("โกธ", "2004"), ("scene", "2007"), ("aero", "2008"), ("แกล", "2009"), ("egirl", "2020"), ("e-girl", "2020"), ("tumblr", "2014"), ("2007", "2007")] { assert_eq!(first(q), id, "{q}"); }
    for q in ["zzzz", "ก๋วยเตี๋ยว"] { assert_eq!(first(q), "nothing", "{q}"); } let all: Vec<usize> = (0..LOOKS.len()).collect(); assert_eq!(found::seek("  ", &all, |_| ""), all); let couple = found::seek("แฟน", &all, |k| LOOKS[k]); assert!(couple.len() >= 2 && couple.iter().all(|k| found::of(LOOKS[*k]).unwrap().whom.contains(&For::Two)));
    for (p, t) in &PARTS[1..] { assert!(LOOKS.iter().filter_map(|l| found::of(l)).any(|f| f.whom.contains(p)), "nothing under {t}"); }
}
#[test] fn looking_for_one_and_wearing_it() {
    for size in BOTH {
        let (mut a, to) = with_vex(size); a.act(Act::Looks); rest(&mut a); assert!(spot(&a, Act::Looked(For::Two)).is_some() && spot(&a, Act::Looked(For::Crew)).is_none(), "two people are no crew"); press(&mut a, Act::Looked(For::Two)); assert!(a.dyes(to).iter().all(|k| found::of(LOOKS[*k]).unwrap().whom.contains(&For::Two)) && a.dyes(to).starts_with(&[look("sunmoon"), look("lovelock")]), "what was made for two comes first");
        press(&mut a, Act::Type("dye")); assert_eq!(a.live, "dye"); a.typed("ลูกไม้", false); rest(&mut a); assert_eq!(a.dyes(to), [look("coquette")], "whatever part was chosen"); assert!(spot(&a, Act::Dye(to, look("coquette"))).is_some() && spot(&a, Act::Dye(to, look("2007"))).is_none());
        a.typed("ลูกไม้", true); assert_eq!(a.look_of(to), "coquette"); assert!(a.dyeing, "the next can be tried"); assert!(a.house.talk(to).last().unwrap().text.ends_with("coquette"));
        a.typed("ก๋วยเตี๋ยว", false); rest(&mut a); assert!(a.dyes(to).is_empty()); assert!(spot(&a, Act::Own(own::Do::Open(to))).is_some(), "one can always make it oneself"); a.typed("ก๋วยเตี๋ยว", true); assert_eq!(a.look_of(to), "coquette", "nothing was found, nothing is changed");
        a.act(Act::Looks); rest(&mut a); assert!(!a.dyeing && a.text("dye").is_empty()); assert_eq!(a.live, "talk", "and one writes to them again"); a.act(Act::Looks); assert_eq!((a.dyes(to).len(), a.part), (LOOKS.len() - 1, For::All), "all but the rain");
    }
    // (a small window, a phone on its side and one with its keyboard up: whatever is given up, one can look for it and choose)
    for (w, h, keys) in [(390.0, 844.0, 336.0), (320.0, 568.0, 253.0), (844.0, 390.0, 0.0)] { let (mut a, to) = with_vex((w, h)); a.act(Act::Looks); a.keyboard(keys); rest(&mut a); a.frame(); assert!(spot(&a, Act::Type("dye")).is_some(), "{w} {h}"); let k = a.hits.iter().find(|h| matches!(h.act, Act::Dye(..))).unwrap_or_else(|| panic!("{w} {h}: nothing to choose")); assert!(k.c[1] - k.half[1] > 0.0 && k.c[1] + k.half[1] < h - keys, "{w} {h}: {:?} {:?}", k.c, k.half); let _ = to; }
}
#[test] fn what_is_made_for_two_is_not_offered_to_many() { let mut a = mac(); let g = To::Many(0); a.act(Act::Tab(Place::Chats)); press(&mut a, Act::Open(g)); press(&mut a, Act::Looks); let v = a.dyes(g); assert!(!v.contains(&look("sunmoon")) && !v.contains(&look("lovelock")) && v.contains(&look("bff")) && v.contains(&look("dreamcore"))); assert!(spot(&a, Act::Looked(For::Two)).is_none() && spot(&a, Act::Looked(For::Crew)).is_some()); }
#[test] fn the_line_in_the_talk_says_which() { let (a, _) = with_vex(BOTH[1]); for y in Year::cores() { let t = a.dyed("Vex", "01a-vex", &json!({ "preset": format!("era-{}", y.id()) })); assert!(t.ends_with(found::of(y.id()).unwrap().word), "{t}"); } assert!(a.dyed("Vex", "01a-vex", &json!({ "preset": "era-2009" })).ends_with("2009 gyaru")); }
#[test] fn a_card_is_called_what_stands_under_it() { let (mut a, _) = with_vex(BOTH[1]); a.act(Act::Looks); rest(&mut a); a.typed("", false); press(&mut a, Act::Type("dye")); a.typed("weird", false); rest(&mut a); let v: Vec<String> = a.spoken().into_iter().map(|s| s.words).collect(); assert!(v.iter().any(|w| w.starts_with("weirdcore")), "{v:?}"); assert!(!v.iter().any(|w| w.contains("ใกล้แล้ว")), "nobody said that: {v:?}"); }
#[test] fn none_of_them_is_a_page() { for y in Year::cores() { assert!(!Year::all().any(|x| x.id() == y.id()) && Year::like(y.id()).id() != y.id() && Year::of(y.id()) == Some(y)); assert!(!era::ERAS.iter().any(|e| e.0 == y.id())); } }
#[test] fn one_of_two_is_the_day_and_the_other_the_night() {
    let of = |me: &str, them: &str| { let (mut a, to) = with_vex(BOTH[0]); let To::One(i) = to else { panic!() }; a.house.rooms[0].id = me.into(); a.house.rooms[i].id = them.into(); a.house.rooms[i].look = "sunmoon".into(); let s = a.talk_suit(to).unwrap(); let c = a.cloth(&s); (c.mine, c.theirs, c.tone.paper) };
    let (x, y) = (of("01a-a", "01a-b"), of("01a-b", "01a-a")); assert_eq!((x.0, x.1), (y.1, y.0), "what is mine here is theirs there"); assert_ne!(x.2, y.2);
}
#[test] fn what_is_said_in_them_can_be_read() {
    for y in Year::cores() { for quiet in [0, 1] { for size in BOTH { let (mut a, to) = with_vex(size); a.house.quiet = quiet; let To::One(i) = to else { panic!() }; for id in ["01a-0", "01z-9"] { a.house.rooms[0].id = id.into(); a.house.rooms[i].look = y.id().into(); let s = a.talk_suit(to).unwrap(); let c = a.cloth(&s); let p = c.tone.paper; let p = [p[0], p[1], p[2]]; let l = [c.tone.lift[0], c.tone.lift[1], c.tone.lift[2]];
        assert!(contrast(c.tone.ink, p) > 7.0 && contrast(c.tone.soft, p) > 4.5 && contrast(c.tone.soft, l) > 4.0, "{}: {:.1} {:.1} {:.1}", y.id(), contrast(c.tone.ink, p), contrast(c.tone.soft, p), contrast(c.tone.soft, l));
        for me in [true, false] { let mut on = None; a.pen(|a, pen| { a.bubble(pen, &s, [50.0, 100.0, 200.0, 40.0], me, true, true); on = pen.lies([150.0, 120.0]); }); let on = on.expect("it lies on something"); let ink = if me { c.mine } else { c.theirs }; assert!(contrast(ink, on) > 4.5, "{} {me}: {:.1}", y.id(), contrast(ink, on)); }
        a.frame(); a.act(Act::Looks); rest(&mut a); let bad = super::a_year_that_brings_little::faint(&mut a); assert!(bad.is_empty(), "{} {size:?} {quiet}: {bad:?}", y.id()); a.act(Act::Looks);
        for (_, p) in a.wants() { if let Some(f) = p.strip_prefix("era/") { assert!(std::path::Path::new(&format!("../eras/art/{f}")).exists(), "{p}"); } }
    } } } }
}
/// What moves on them goes on evenly and stands when it has to.
#[test] fn they_move_only_for_whoever_lets_them() { let (mut a, to) = with_vex(BOTH[1]); let To::One(i) = to else { panic!() }; a.house.rooms[i].look = "coquette".into(); a.stir(); let t = a.breath(); for _ in 0..60 { a.tick(1.0 / 60.0); } assert!(a.breath() > t + 0.3); a.house.quiet = 1; for _ in 0..600 { a.tick(1.0 / 60.0); } let t = a.breath(); for _ in 0..60 { a.tick(1.0 / 60.0); } assert_eq!(a.breath(), t); }
