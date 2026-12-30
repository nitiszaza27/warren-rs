//! What stands on the five keys, and the card.
use super::{super::{keys, member, pick, settings::Set}, *};

const BOTH: [(f32, f32); 2] = [(1470.0, 849.0), (402.0, 874.0)];
fn at((w, h): (f32, f32), s: Set) -> App { let mut a = inside(); a.resize(w, h, 2.0, if w < 760.0 { [62.0, 34.0] } else { [0.0; 2] }); a.clock(MS, TZ); a.toast = None; a.act(Act::Tab(Place::Feed)); a.act(Act::Set(Set::List)); if s != Set::List { a.act(Act::Set(s)); } rest(&mut a); a.frame(); a }
fn signs(a: &App) -> [String; 5] { std::array::from_fn(|n| match a.sign_of(n) { keys::Sign::Line => "-".into(), keys::Sign::Emoji(e) => e, keys::Sign::Art(p) => p.into() }) }
fn heard(a: &mut App) -> String { a.frame(); a.spoken().into_iter().map(|s| s.words).collect::<Vec<_>>().join(" | ") }

#[test] fn any_emoji_stands_on_any_of_them_and_the_words_stay() {
    for size in BOTH {
        let mut a = at(size, Set::Keys); assert_eq!(signs(&a), ["-"; 5]); press(&mut a, Act::Keyed(keys::Do::Of(0))); rest(&mut a); a.frame(); assert_eq!(a.pick.of, Some(pick::For::Key(0)));
        a.act(Act::Pick(pick::Do::Put(3))); let one = signs(&a); assert_ne!(one[0], "-", "{size:?}"); assert_eq!(&one[1..], ["-"; 4]); assert_eq!(a.pick.of, Some(pick::For::Key(0)), "another try is for the same one"); a.act(Act::Pick(pick::Do::Put(9))); assert_ne!(signs(&a)[0], one[0]); press(&mut a, Act::Keyed(keys::Do::Of(1))); a.act(Act::Pick(pick::Do::Put(9))); assert_ne!(signs(&a)[1], "-");
        a.act(Act::Tab(Place::Feed)); rest(&mut a); assert!(!a.picking()); let w = heard(&mut a); for t in ["หน้าแรก", "ปัดดู", "แก๊ง", "แชท", "เพื่อน"] { assert!(w.contains(t), "{size:?}: {t}"); }
        // a set is all five of them, and the first one is how it was
        a.act(Act::Set(Set::Keys)); rest(&mut a); a.frame(); press(&mut a, Act::Keyed(keys::Do::Set(2))); assert!(signs(&a).iter().all(|s| s != "-")); let kept: House = serde_json::from_str(&serde_json::to_string(&a.house).expect("written")).expect("read"); assert_eq!(kept.own, a.house.own); press(&mut a, Act::Keyed(keys::Do::Set(0))); assert_eq!(signs(&a), ["-"; 5]);
    }
}
#[test] fn holding_one_of_them_is_the_way_there() {
    for size in BOTH { let mut a = at(size, Set::List); a.act(Act::Tab(Place::Feed)); rest(&mut a); a.frame(); let k = a.hits.iter().rev().find(|h| h.act == Act::Tab(Place::Chats)).map(|h| h.c).expect("chats"); a.down(k[0], k[1]); for _ in 0..30 { a.tick(1.0 / 30.0); } a.up(); assert_eq!(a.place, Place::Settings(Set::Keys), "{size:?}"); }
}
#[test] fn the_card_is_taken_and_every_month_has_its_stamp() {
    for size in BOTH {
        let mut a = at(size, Set::Keys); a.act(Act::Keyed(keys::Do::Set(5))); assert_eq!(a.place, Place::Settings(Set::Card), "{size:?}: what comes with the card leads to it"); assert_eq!(signs(&a), ["-"; 5]); rest(&mut a); let mut w = heard(&mut a); for _ in 0..12 { a.slide(Pane::Settings, [0.0, -80.0]); w += &heard(&mut a); } assert!(w.contains("ตอนนี้ยังไม่ขาย") && w.contains("฿59") && w.contains("ยังไม่มีการเก็บเงิน"), "{w}"); for _ in 0..12 { a.slide(Pane::Settings, [0.0, 80.0]); } a.frame();
        press(&mut a, Act::Member(member::Do::Take)); rest(&mut a); assert_eq!(a.house.own.member.stamps.len(), 1); a.tick(0.03); assert_eq!(a.house.own.member.stamps.len(), 1, "once a month"); a.act(Act::Keyed(keys::Do::Set(5))); assert!(signs(&a)[0].starts_with("era/"));
        a.clock(MS + 40 * 86_400_000, TZ); a.tick(0.03); assert_eq!(a.house.own.member.stamps.len(), 2); a.act(Act::Set(Set::Card)); rest(&mut a); a.frame();
        // given back: what came with it goes, the stamps stay, and there is none for a month without it
        a.act(Act::Member(member::Do::Give)); assert_eq!(signs(&a), ["-"; 5]); a.clock(MS + 80 * 86_400_000, TZ); a.tick(0.03); assert_eq!(a.house.own.member.stamps.len(), 2); a.act(Act::Member(member::Do::Take)); assert_eq!(a.house.own.member.stamps.len(), 3); assert!(a.house.own.member.since < MS + 86_400_000, "since the first time");
    }
}
#[test] fn it_goes_with_whoever_it_belongs_to() {
    let mut a = at(BOTH[1], Set::Card); a.act(Act::Member(member::Do::Take)); a.act(Act::Keyed(keys::Do::Set(3))); let own = a.house.own.clone(); let id = a.house.rooms[0].id.clone(); a.leave(); assert_eq!(a.house.own, Default::default()); assert_eq!(a.house.owns.get(&id), Some(&own)); assert_eq!(signs(&a), ["-"; 5]);
}
#[test] fn nothing_on_the_two_pages_runs_out_of_the_window() {
    for (w, h) in [(1470.0, 849.0), (800.0, 600.0), (402.0, 874.0), (320.0, 568.0)] { for s in [Set::Keys, Set::Card] { for on in [false, true] { let mut a = at((w, h), s); if on { a.act(Act::Member(member::Do::Take)); rest(&mut a); } a.frame(); for t in a.spoken() { assert!(t.at[0] >= -1.0 && t.at[0] + t.at[2] <= w + 1.0, "{w}x{h} {s:?}: {t:?}"); } } } }
}
#[test] fn the_systems_own_glass_shows_them_where_nothing_lies_over_them() {
    let bars = |a: &mut App| a.asks().into_iter().filter_map(|k| if let Ask::Bar { bar } = k { Some(bar) } else { None }).collect::<Vec<_>>(); let mut a = at(BOTH[1], Set::Card); a.act(Act::Member(member::Do::Take)); a.act(Act::Keyed(keys::Do::Glass)); a.act(Act::Tab(Place::Feed)); rest(&mut a); a.frame(); assert!(bars(&mut a).is_empty(), "a system without it has the bar as ever"); assert!(!heard(&mut at(BOTH[1], Set::Keys)).contains("กระจก"));
    a.has_glass(true); rest(&mut a); a.frame(); let b = a.pill_told.clone().expect("its bar"); assert_eq!(b.keys.len(), 5); assert!(b.keys[0].on && b.keys[0].line && b.at[1] + b.at[3] < 874.0 && b.at[0] > 8.0); a.asks(); a.frame(); assert!(bars(&mut a).is_empty(), "said once");
    let k = a.hits.iter().rev().find(|h| h.act == Act::Tab(Place::Chats)).map(|h| h.c).expect("chats"); assert!(k[1] > b.at[1] && k[1] < b.at[1] + b.at[3]); tap(&mut a, k[0], k[1]); rest(&mut a); a.frame(); assert_eq!(a.place, Place::Chats); assert!(a.pill_told.as_ref().is_some_and(|b| b.keys[3].on));
    // a sheet lies over it: then it is painted here, under the sheet
    a.act(Act::Plus); a.frame(); assert_eq!(bars(&mut a).pop(), Some(None)); a.act(Act::Shut); rest(&mut a); a.frame(); assert!(a.pill_told.is_some()); a.act(Act::Member(member::Do::Give)); a.frame(); assert_eq!(bars(&mut a).pop(), Some(None));
}
#[test] fn the_app_stands_under_the_picture_they_chose_as_long_as_they_have_the_card() {
    let said = |a: &mut App| a.asks().into_iter().filter_map(|k| if let Ask::Icon { name } = k { Some(name) } else { None }).collect::<Vec<_>>(); let mut a = at(BOTH[1], Set::Keys); assert!(said(&mut a).is_empty(), "a machine without pictures is asked nothing"); a.has_icons(true); a.tick(0.03); assert_eq!(said(&mut a), [""]);
    a.act(Act::Keyed(keys::Do::Icon(2))); assert_eq!(a.place, Place::Settings(Set::Card)); a.act(Act::Member(member::Do::Take)); a.act(Act::Keyed(keys::Do::Icon(2))); assert_eq!(said(&mut a), ["satin"]); a.tick(0.03); assert!(said(&mut a).is_empty()); a.act(Act::Set(Set::Keys)); rest(&mut a); let w = heard(&mut a); assert!(w.contains("มือถือฝาพับ"), "{w}");
    a.leave(); a.tick(0.03); assert_eq!(said(&mut a), [""]);
}
/// What came with the card goes with it, and what one had before is there again: a set, or five emoji of one's own.
#[test] fn the_keys_from_before_the_card_come_back_with_it() {
    let mut a = at(BOTH[1], Set::Keys); a.act(Act::Keyed(keys::Do::Set(4))); let was = signs(&a); a.act(Act::Member(member::Do::Take)); a.act(Act::Keyed(keys::Do::Set(5))); assert!(signs(&a)[0].starts_with("era/")); a.act(Act::Member(member::Do::Give)); assert_eq!(signs(&a), was);
    a.house.own.keys.own[2] = "🐸".into(); let was = signs(&a); a.act(Act::Member(member::Do::Take)); a.act(Act::Keyed(keys::Do::Set(5))); let kept: House = serde_json::from_str(&serde_json::to_string(&a.house).expect("written")).expect("read"); a.house = kept; a.act(Act::Member(member::Do::Give)); assert_eq!(signs(&a), was);
    // whoever chose another set meanwhile keeps that one
    a.act(Act::Member(member::Do::Take)); a.act(Act::Keyed(keys::Do::Set(5))); a.act(Act::Keyed(keys::Do::Set(1))); let was = signs(&a); a.act(Act::Member(member::Do::Give)); assert_eq!(signs(&a), was);
}
#[test] fn the_list_of_the_settings_lies_as_it_was_left() {
    let mut a = at((402.0, 700.0), Set::List); for _ in 0..6 { a.slide(Pane::Settings, [0.0, -60.0]); a.frame(); } let lay = a.rolls[&Pane::Settings][0]; assert!(lay > 100.0, "{lay}"); press(&mut a, Act::Set(Set::Warren)); rest(&mut a); a.frame(); assert_eq!(a.rolls.get(&Pane::Settings).map_or(0.0, |r| r[0]), 0.0, "each of them begins at its top"); a.act(Act::Back); rest(&mut a); a.frame(); assert_eq!(a.place, Place::Settings(Set::List)); assert!((a.rolls[&Pane::Settings][0] - lay).abs() < 1.0); a.act(Act::Back); a.act(Act::Set(Set::List)); rest(&mut a); a.frame(); assert_eq!(a.rolls.get(&Pane::Settings).map_or(0.0, |r| r[0]), 0.0, "come to anew, it begins at its own");
}
/// What the others see of the card: a stamp stands on one's page with the month on it, and one of each is all there is.
#[test] fn a_stamp_of_the_card_stands_on_their_page() {
    use super::super::dress; let put = |a: &App| a.house.rooms[0].era.as_ref().map(|e| e.things.iter().filter_map(|t| t.stamped()).collect::<Vec<_>>()).unwrap_or_default();
    for size in BOTH {
        let mut a = at(size, Set::Card); a.house.rooms[0].era = Some(warren_page::Page { id: "2007".into(), ..Default::default() }); rest(&mut a); a.frame(); assert!(!a.hits.iter().any(|h| h.act == Act::Dressing(dress::Do::Stamps)), "{size:?}: nothing to stick on yet"); a.act(Act::Member(member::Do::Take)); a.clock(MS + 40 * 86_400_000, TZ); a.tick(0.03); rest(&mut a); let had = put(&a).len();
        a.act(Act::Dressing(dress::Do::Stamps)); rest(&mut a); a.frame(); assert!(a.dressing(), "{size:?}"); let w = heard(&mut a); assert!(w.contains("สแตมป์"), "{w}"); press(&mut a, Act::Dressing(dress::Do::Stamp(0))); rest(&mut a); let one = put(&a); assert_eq!(one.len(), had + 1); a.act(Act::Dressing(dress::Do::Stamp(0))); rest(&mut a); assert_eq!(put(&a), one, "there is one of each"); a.act(Act::Dressing(dress::Do::Stamp(1))); rest(&mut a); assert_eq!(put(&a).len(), had + 2);
        // the card given back: they stay on the page, and are there to be stuck on again
        a.act(Act::Done); rest(&mut a); a.act(Act::Member(member::Do::Give)); rest(&mut a); assert_eq!(put(&a).len(), had + 2); assert_eq!(a.stamps().len(), 2);
    }
}
/// What falls over a page: chosen among the stickers, seen when one arrives, and over after a moment.
#[test] fn what_falls_over_a_page_is_over_after_a_moment() {
    use super::super::dress; let k = warren_page::stickers().iter().position(|s| s.id == "rose").expect("rose");
    for size in BOTH {
        let mut a = at(size, Set::List); a.house.rooms[0].era = Some(warren_page::Page { id: "2007".into(), ..Default::default() }); a.act(Act::Dressing(dress::Do::Stamps)); rest(&mut a); a.frame(); a.tick(0.03); assert!(!a.falls_on(), "{size:?}: nothing falls yet");
        press(&mut a, Act::Dressing(dress::Do::Rains(true))); a.tick(0.03); a.frame(); assert!(!a.hits.iter().any(|h| matches!(h.act, Act::Dressing(dress::Do::Sticker(_)))));
        let lace = warren_page::stickers().iter().position(|s| s.id == "lace").expect("lace"); assert!(!a.hits.iter().any(|h| h.act == Act::Dressing(dress::Do::Fall(lace))));
        a.act(Act::Dressing(dress::Do::Fall(k))); assert_eq!(a.house.rooms[0].era.as_ref().expect("a page").fall, "rose"); let mut left = 0; a.tick(0.05); while a.falls_on() && left < 1000 { a.tick(0.05); a.frame(); left += 1; } assert!((200..500).contains(&left), "{size:?}: it goes on for {left} steps");
        // anew for whoever comes by later, and not at all for whoever asked for less that moves
        a.act(Act::Done); a.act(Act::Tab(Place::Feed)); for _ in 0..40 { a.tick(0.05); } a.enter(&a.house.rooms[0].id.clone()); for _ in 0..30 { a.tick(0.05); } assert!(a.falls_on()); a.still(true); a.tick(0.05); assert!(!a.falls_on());
        // the same again: nothing falls any more
        a.still(false); a.act(Act::Dress); a.act(Act::Dressing(dress::Do::Fall(k))); assert!(a.house.rooms[0].era.as_ref().expect("a page").fall.is_empty());
    }
}
