//! What makes a page theirs more than anything stuck on it (dress/theirs.rs, behind.rs): by hand, in every year there is and in two nobody ships.
use super::*;
use super::super::super::{behind::CLOTHS, dress::Inner, play, trial};
use crate::board::veil;

/// Every year there is, and the two that bring as little as a year can.
fn every_year(mut see: impl FnMut(&str)) { struct Off; impl Drop for Off { fn drop(&mut self) { trial::put(false); } } trial::put(true); let _off = Off; for y in super::super::super::suit::Year::all().map(|y| y.id()).collect::<Vec<_>>() { see(y); } }
/// Friends enough for a Top 8 and two more, and a page of one's own to put them on.
fn with_friends(year: &str, w: f32, h: f32) -> (App, There) {
    let mut a = inside(); let ids: Vec<String> = (0..10).map(|n| format!("01a-f{n}")).collect(); let v: Vec<Value> = ids.iter().map(|i| json!({ "type": "friend", "user": person(i, &i[4..]) })).collect();
    say(&mut a, "READY", json!({ "me": person("01a-me", "Me"), "profile": {}, "ops": [], "relationships": v, "presences": [], "channels": [] })); rest(&mut a);
    a.resize(w, h, 1.0, [0.0; 2]); a.house.rooms[0].era = Some(Page { id: year.into(), ..Page::default() }); a.web.rev += 1; a.show(Place::Page(0)); rest(&mut a); a.act(Act::Dress); shell(&mut a); let mut t = There::new(&mine(&a)); t.serve(&mut a); assert!(a.dressing()); (a, t)
}
fn named(a: &App, v: &[&str]) -> Vec<usize> { v.iter().map(|n| who(a, &format!("01a-{n}"))).collect() }

#[test] fn whom_a_page_shows_is_chosen_by_touching_them() { every_year(|year| for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] {
    let (mut a, mut t) = with_friends(year, w, h); let why = format!("{year} at {w}"); does(&mut a, Do::Open(Tray::Friends)); assert!(mine(&a).friends.is_none(), "{why}: nobody chose yet");
    for i in named(&a, &["f3", "f1", "f7"]) { let p = (0..12).find_map(|_| { let p = spot(&a, Act::Dressing(Do::Friend(i))).filter(|p| p[0] < a.w - 20.0); if p.is_none() { let foot = [a.w / 2.0, a.h + a.top - 90.0]; a.wheel(foot[0], foot[1], -120.0, 0.0, 0); rest(&mut a); } p }).unwrap_or_else(|| panic!("{why}: {i} can be reached")); tap(&mut a, p[0], p[1]); }
    assert_eq!(mine(&a).friends, Some(["01a-f3", "01a-f1", "01a-f7"].map(String::from).to_vec()), "{why}: in the order they were touched"); t.serve(&mut a); same(&a, &t, &why);
    // what others see on it is those three and nobody else, and whoever stands there is who was chosen
    if let Some(b) = a.worn(0) && !b.friends.is_empty() { let (has, lacks): (Vec<bool>, Vec<bool>) = ((0..3).map(|n| a.holds_for_others(0, &format!("friend:{n}"))).collect(), (3..8).map(|n| a.holds_for_others(0, &format!("friend:{n}"))).collect()); assert!(has.iter().all(|v| *v) && !lacks.iter().any(|v| *v), "{why}: {has:?} {lacks:?}"); }
    let i = named(&a, &["f3"])[0]; does(&mut a, Do::Friend(i)); assert_eq!(mine(&a).friends, Some(["01a-f1", "01a-f7"].map(String::from).to_vec())); for i in named(&a, &["f0", "f2", "f4", "f5", "f6", "f8"]) { does(&mut a, Do::Friend(i)); }
    let full = mine(&a).friends.expect("eight"); assert_eq!(full.len(), 8); let i = named(&a, &["f9"])[0]; does(&mut a, Do::Friend(i)); assert_eq!(mine(&a).friends, Some(full), "{why}: a ninth takes nobody's place"); assert!(a.notice.is_some(), "and it says why");
}); }

/// What a friend sees: whom they chose and nobody else, all who are there side by side, and themselves in the next place where the year keeps one. The list behind it has the friends they share too.
#[test] fn a_friend_sees_whom_they_chose_and_no_empty_place_between() { every_year(|year| for (chose, own) in [(1, false), (3, false), (0, false), (2, true)] {
    let mut a = inside(); a.resize(402.0, 874.0, 1.0, [0.0; 2]); let v = who(&a, "01a-vex"); let all: Vec<Value> = (0..5).map(|n| person(&format!("01a-g{n}"), &format!("G{n}"))).collect(); let mut top: Vec<Value> = all[..chose].to_vec(); if own { top.push(person("01a-me", "Me")); }
    a.act(Act::Visit(v)); rest(&mut a);
    a.dress_up(&json!({ "user": person("01a-vex", "Vex"), "profile": { "theme": { "era": { "id": year } } }, "top8": top, "mutualFriends": all, "counts": { "friends": 9 } })); rest(&mut a); let why = format!("{year}, {chose} chosen, {own}");
    let first = if chose == 0 { 5 } else { chose }; let shown: Vec<String> = a.circle(v).iter().filter(|k| **k != 0).map(|k| a.house.rooms[*k].id.clone()).collect(); assert_eq!(shown, (0..first).map(|n| format!("01a-g{n}")).collect::<Vec<_>>(), "{why}"); assert_eq!(a.mates(v).len(), 5, "{why}: the list has everybody");
    let Some(b) = a.worn(v).filter(|b| !b.friends.is_empty()) else { return }; let keeps = b.hits.iter().any(|h| h.go.as_deref() == Some("you")); let room = b.friends.len(); let n = first + (keeps || own) as usize; let seats: Vec<bool> = (0..room).map(|n| a.holds(v, &format!("friend:{n}"))).collect();
    assert_eq!(seats, (0..room).map(|k| k < n).collect::<Vec<_>>(), "{why}"); if keeps { assert_eq!(a.holds(v, "you"), n > room, "{why}: once, and only at the end when all the others are taken"); assert_eq!(a.seats(v).iter().filter(|k| **k == 0).count(), (n <= room) as usize, "{why}"); }
}); }

/// A song and nothing else on the page: what it is called can be read, also where the row above it is gone.
#[test] fn a_line_is_seen_when_the_row_above_it_is_gone() { let mut some = 0; every_year(|year| for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] {
    let mut a = inside(); a.resize(w, h, 1.0, [0.0; 2]); a.house.rooms[0].era = Some(Page { id: year.into(), song: Some(warren_page::Song { title: "a song with rather a long name to it".into(), by: "somebody".into(), url: "/media/u/me/a.m4a".into(), cover: String::new(), rest: Default::default() }), ..Page::default() }); a.web.rev += 1; a.show(Place::Page(0)); rest(&mut a);
    let b = a.worn(0).expect("a page"); let flow = a.web.flow[&0].clone(); for d in &b.draw { let (crate::board::What::Word { x, y, w: wide, style, id: Some(id), .. }, Some(c)) = (&d.what, d.clip) else { continue }; if !matches!(id.as_str(), "@song" | "@by" | "@at") || d.on.as_deref().is_some_and(|on| !on.split(' ').all(|o| o.split('|').any(|o| match o.strip_prefix('!') { Some(o) => !a.holds(0, o), None => a.holds(0, o) }))) { continue; }
        let r = crate::board::Board::cut_to(d, c, &flow); let line = y + flow.by(d.g, x + wide / 2.0, *wide, y - style.s); assert!(r[1] < line - style.s * 0.6 && r[1] + r[3] >= line - 1.0, "{year} at {w}: {id} stands on {line} and is cut to {r:?}"); some += 1; }
}); assert!(some > 6, "{some}"); }

/// Somebody who is no friend any more is not shown, whatever is written down.
#[test] fn who_is_no_friend_any_more_is_not_on_it() {
    let (mut a, _) = with_friends("2007", 1470.0, 849.0); for i in named(&a, &["f3", "f1"]) { does(&mut a, Do::Friend(i)); } let i = named(&a, &["f3"])[0]; a.house.rooms[i].bond = Bond::None; assert_eq!(a.chosen(), Some(named(&a, &["f1"])));
}

#[test] fn whatever_lies_behind_a_page_its_words_are_read() {
    // the arithmetic: nothing between the darkest and the lightest of a picture takes a word away
    let shine = |c: [f32; 3]| { let v = c.map(|v| if v <= 0.04 { v / 12.92 } else { ((v + 0.055) / 1.055f32).powf(2.4) }); 0.2126 * v[0] + 0.7152 * v[1] + 0.0722 * v[2] }; let apart = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
    for paper in [[0.0; 3], [1.0; 3], [0.1, 0.05, 0.2], [0.9, 0.95, 1.0]] { for (word, size) in [([0.0; 3], 13.0), ([1.0; 3], 13.0), ([1.0, 0.1, 0.55], 24.0), ([0.4; 3], 12.0)] { for ends in [[[0.0; 3], [1.0; 3]], [[0.0; 3], [0.2; 3]], [[0.7; 3], [1.0; 3]]] {
        let k = veil(paper, [(word, size)].into_iter(), ends); let alone = apart(shine(word), shine(paper)) * 0.9; let need = alone.min(if size >= 21.0 { 3.0 } else { 4.5 }); for n in 0..=10 { let e: [f32; 3] = std::array::from_fn(|c| ends[0][c] + (ends[1][c] - ends[0][c]) * n as f32 / 10.0); let seen = std::array::from_fn(|c| e[c] + (paper[c] - e[c]) * k); let got = apart(shine(word), shine(seen)); if (shine(word) - shine(paper)).abs() > 0.02 { assert!(got >= need * 0.93 || k >= 1.0, "{word:?} on {paper:?} over {e:?}: {got} of {need}, {k}"); } }
    } } }
    // and on the pages: every kind of thing lies behind every year, on both sizes, and is the same thing for the server
    every_year(|year| for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] {
        let (mut a, mut t) = dressed(year, w, h); let why = format!("{year} at {w}"); does(&mut a, Do::Open(Tray::Ground)); let own = mine(&a); assert!(a.ground_on(0), "{why}: the year's own to begin with");
        let mut had = 0; for k in 1..80 { does(&mut a, Do::Ground(k)); if !a.ground_on(k) { break; } had = k; let e = mine(&a); assert!(!e.ground.is_empty() && warren_page::picture(&e.ground, false), "{why}: {}", e.ground); let b = a.worn(0).expect("a page"); let l = a.laid_behind(&e, b, true).unwrap_or_else(|| panic!("{why}: {} lies there", e.ground)); assert!(l.sheet >= 0.3 && (b.base.bare.is_empty() || l.veil >= 0.3), "{why}: {l:?}"); assert!(a.ground_name(k).len() > 1); }
        assert!(had >= CLOTHS.len() - 1 + PLACES - 1, "{why}: only {had} of them"); a.ground_photo("/media/b.jpg"); rest(&mut a); assert_eq!(mine(&a).ground, "/media/b.jpg", "{why}"); does(&mut a, Do::Ground(0)); assert_eq!(look(&mine(&a)), look(&own), "{why}: and back to the year's own"); does(&mut a, Do::Ground(2)); t.serve(&mut a); same(&a, &t, &why);
    });
}

/// Somebody else sees at once that it is another page: the year's own cloth is nowhere any more, also not where it lies between the boxes.
#[test] fn what_lies_behind_takes_the_place_of_the_cloth_everywhere() { every_year(|year| for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] {
    let (mut a, _) = dressed(year, w, h); let b = a.worn(0).expect("a page"); let Some(cloth) = b.ground.a.map(|k| format!("era/{}", b.art[k].0)) else { return }; let pic = a.pic(&cloth); a.got(pic, 256.0, 256.0); rest(&mut a);
    let lies = |a: &mut App| { a.frame(); a.web.seen[&0].1.iter().filter(|i| i.pic == pic && i.quad.b[0].min(i.quad.b[1]) > 40.0).count() }; /* (a ribbon of it over a box is the box's) */ assert!(lies(&mut a) > 0, "{year} at {w}: it lies there to begin with");
    let k = (1..40).find(|k| a.ground_name(*k) == a.tr(WORLDS[0].name)).expect("a film"); does(&mut a, Do::Ground(k)); for _ in 0..30 { rest(&mut a); } assert_eq!(lies(&mut a), 0, "{year} at {w}");
}); }

/// Words that lie on nothing get paper of their own when the picture asks for much of it, wherever they stand: also in a column that does not go along with the page.
#[test] fn words_on_nothing_get_a_slip_of_paper() { let mut some = 0; every_year(|year| for small in [false, true] {
    let Some(b) = (if small { crate::board::small(year) } else { crate::board::of(year) }) else { return }; let on: usize = b.base.slips.iter().map(|s| s.2.len()).sum(); assert_eq!(on > 0, !b.base.bare.is_empty(), "{year}"); some += on; assert!(b.base.slips.iter().all(|s| !b.talks(s.0)), "{year}: not under a conversation");
}); assert!(some > 0);
    // 2004 has its links over the part of a photo that is cut off, and nothing is there
    let b = crate::board::small("2004").expect("a page"); let n = b.draw.iter().position(|d| matches!(&d.what, crate::board::What::Word { t, .. } if t == "journal")).expect("a link"); assert!(b.base.slips.iter().any(|s| s.2.contains(&n)), "{:?}", b.base.slips);
    // 2014 has its name and its links in a column that stays where it is
    let b = crate::board::of("2014").expect("a page"); assert!(b.base.slips.iter().any(|s| s.0 > 0), "{:?}", b.base.slips);
    // (a label is the paper of what is written on it: 2016)
    let b = crate::board::of("2016").expect("a page"); let plate = |n: &usize| matches!(&b.draw[*n].what, crate::board::What::Word { style, .. } if style.plate.is_some()); assert!((0..b.draw.len()).any(|n| plate(&n)) && !b.base.slips.iter().any(|s| s.2.iter().any(plate)));
}

/// What lies bare can be touched: the page itself says what it is for, and in a year with no player and no friends of its own it is what lies behind.
#[test] fn pressing_nothing_is_pressing_what_lies_behind() { every_year(|year| { let (mut a, _) = dressed(year, 1470.0, 849.0); a.web.dress.at = [6.0, a.view()[0] + a.h * 0.5]; a.bare_pressed(); rest(&mut a); assert_eq!(a.web.dress.tray, Tray::Ground, "{year}"); }); }

#[test] fn a_photo_is_moved_in_its_place_and_never_out_of_it() { every_year(|year| for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] {
    let (mut a, mut t) = dressed(year, w, h); let why = format!("{year} at {w}"); let b = a.worn(0).expect("a page"); let Some((part, slot)) = b.parts.iter().enumerate().find_map(|(k, p)| a.inners(k).into_iter().find_map(|i| if let Inner::Photo(id) = i.0 { Some((p.id.clone(), id)) } else { None })) else { panic!("{why}: no place for a photo") };
    a.does_to_page(vec![Op::Hang { slot: slot.clone(), photo: Some("/media/a.jpg".into()) }]); rest(&mut a); let pic = a.pic("/media/a.jpg"); a.ratios.insert(pic, 1.6); a.here.insert(pic); rest(&mut a);
    a.as_if_pressed(&part, Inner::Photo(slot.clone())); rest(&mut a); assert!(a.part_tools().iter().any(|t| t.0 == Do::Lay), "{why}"); does(&mut a, Do::Lay); assert!(a.lays_photo());
    a.lay_photo([0.0; 2], 2.0); for _ in 0..12 { a.lay_photo([-60.0, 25.0], 1.0); } rest(&mut a); let f = mine(&a).fit.get(&slot).cloned().unwrap_or_else(|| panic!("{why}: it lies some way")); assert!((f.s - 2.0).abs() < 0.01 && (0.0..=1.0).contains(&f.x) && (0.0..=1.0).contains(&f.y) && f.x > 0.9 && f.y < 0.1, "{why}: {f:?}");
    let p = f.piece(1.6, 1.0); assert!(p[0] >= -1e-4 && p[1] >= -1e-4 && p[0] + p[2] <= 1.0001 && p[1] + p[3] <= 1.0001, "{why}: nothing but the photo is seen {p:?}"); a.lay_photo([0.0; 2], 99.0); assert!(mine(&a).fit[&slot].s <= warren_page::CLOSER); does(&mut a, Do::Laid); assert!(!a.lays_photo());
    t.serve(&mut a); same(&a, &t, &why); assert!(!t.sent.is_empty()); let n = t.was.len(); step(&mut a, &mut t, Do::Undo); assert!(t.was.len() <= n, "{why}: it can be taken back");
    // another photo there lies as photos do
    a.does_to_page(vec![Op::Hang { slot: slot.clone(), photo: Some("/media/b.jpg".into()) }]); assert!(!mine(&a).fit.contains_key(&slot), "{why}");
}); }

#[test] fn words_of_the_year_are_set_in_other_letters_and_back() { every_year(|year| {
    let (mut a, mut t) = dressed(year, 402.0, 874.0); let b = a.worn(0).expect("a page"); let k = b.parts.iter().position(|p| p.id == "headline").expect("a headline"); let Some(Inner::Words(slot)) = a.inners(k).into_iter().map(|i| i.0).find(|i| matches!(i, Inner::Words(_))) else { panic!("{year}: words") };
    a.as_if_pressed("headline", Inner::Words(slot.clone())); rest(&mut a); assert_eq!(a.words_picked(), Some(slot.clone())); does(&mut a, Do::Set(3)); let f = mine(&a).letters.get(&slot).cloned().expect("other letters"); assert!(warren_page::faces().iter().any(|o| o.id == f)); t.serve(&mut a); same(&a, &t, year);
    a.as_if_pressed("headline", Inner::Words(slot.clone())); does(&mut a, Do::Set(0)); assert!(mine(&a).letters.is_empty(), "{year}: the year's own again");
}); }

#[test] fn a_song_is_a_file_or_a_link_and_nobody_has_to_type_its_name() {
    for (year, _) in eras() { let (mut a, mut t) = dressed(year, 402.0, 874.0); a.own_song("my-01.m4a", "คืนนี้", "nina"); rest(&mut a); let s = mine(&a).song.expect("a song"); assert_eq!((s.title.as_str(), s.by.as_str(), s.url.as_str()), ("คืนนี้", "nina", "my-01.m4a"), "{year}"); assert!(play::plays(&s.url));
        // where it lies is nobody's to read; its name can be changed and it stays the same song
        does(&mut a, Do::Open(Tray::Song)); assert_eq!((a.text("tune").as_str(), a.text("tunename").as_str()), ("", "คืนนี้")); a.texts.insert("tunename", "คืนนั้น".into()); does(&mut a, Do::Play); assert_eq!(mine(&a).song.map(|s| (s.title, s.url)), Some(("คืนนั้น".into(), "my-01.m4a".into())), "{year}"); does(&mut a, Do::Silent); assert!(mine(&a).song.is_none(), "{year}"); let _ = &mut t; }
    // a link says what it is called: while it is typed, or when it is on the page already
    let url = "https://youtu.be/abcdefghijk"; let said = json!({ "preview": { "url": url, "title": "  Fade Into You ", "author": { "name": "Mazzy Star" } } }); let (mut a, _) = dressed("2007", 402.0, 874.0); a.asks(); does(&mut a, Do::Open(Tray::Song)); shell(&mut a); a.act(Act::Type("tune")); shell(&mut a); assert_eq!(a.field().map(|f| f.id), Some("tune".into())); a.asks(); a.typed("youtu.be/abcdefghijk", false); let c = calls(&a.asks()); let q = c.iter().find(|c| c.2.starts_with("/api/links?url=https%3A%2F%2Fyoutu.be%2F")).unwrap_or_else(|| panic!("{c:?}"));
    a.answer(q.0, 200, &said.to_string()); assert_eq!(a.text("tunename"), "Fade Into You"); does(&mut a, Do::Play); assert_eq!(mine(&a).song.map(|s| (s.title, s.url)), Some(("Fade Into You".into(), url.into())));
    let (mut a, _) = dressed("2007", 402.0, 874.0); does(&mut a, Do::Open(Tray::Song)); a.texts.insert("tune", url.into()); a.asks(); does(&mut a, Do::Play); let c = calls(&a.asks()); let q = c.iter().find(|c| c.2.starts_with("/api/links")).expect("asked"); a.answer(q.0, 200, &said.to_string()); assert_eq!(mine(&a).song.map(|s| (s.title, s.by)), Some(("Fade Into You".into(), "Mazzy Star".into())));
}
/// The photo of a page is what somebody presses first of all: it is theirs to change in every year, before they have an account too.
#[test] fn the_photo_of_a_page_can_be_changed_by_pressing_it() {
    let mut bad = vec![]; for (w, h) in [(402.0, 874.0), (1470.0, 849.0)] { for (year, _) in eras() { for signed in [true, false] {
        let mut a = if signed { dressed(year, w, h).0 } else { let mut a = open(sample(), w, h); a.house.rooms[0].era = Some(Wear { id: year.into(), ..Wear::default() }); a.show(Place::Page(0)); rest(&mut a); a.act(Act::Dress); rest(&mut a); a };
        a.frame(); let Some(b) = a.worn(0) else { bad.push(format!("{year} {w} {signed}: no page")); continue }; let Some(k) = b.draw.iter().filter(|d| d.g == 0).filter_map(|d| if let crate::board::What::Art { id: Some(id), .. } = &d.what && id == "me" { d.p.checked_sub(1) } else { None }).next() else { continue };
        let Some(s) = a.inners(k).into_iter().find(|i| i.0 == Inner::Photo("me".into())).map(|i| i.1) else { bad.push(format!("{year} {w} {signed}: not there")); continue }; let top = if a.wide() { bar::TOP } else { a.top };
        // (somebody's name may lie over the middle of it: a little above that is the photo)
        let y = s.c[1] - if year == "2009" && !a.wide() { s.half[1] * 0.5 } else { 0.0 }; tap(&mut a, s.c[0], y + top); rest(&mut a); let t = a.part_tools(); if !t.iter().any(|t| t.1 == "เปลี่ยนรูป" || t.1 == "ใส่รูป") { bad.push(format!("{year} {w} {signed}: {t:?} on {:?} at {:?}", a.web.dress.pick, s.c)); }
    } } } assert!(bad.is_empty(), "{}", bad.join("\n"));
}
