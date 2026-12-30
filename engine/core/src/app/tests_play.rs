//! Everything on a page of an older web that looks like something to press does something, on the desk and in the hand.
use super::{super::{over, play::Deed, shelf::Shelf, when}, *};

// opening the app is mostly reading letters: the next one gets them from the last
std::thread_local! { static KIT: std::cell::RefCell<Option<Box<Kit>>> = const { std::cell::RefCell::new(None) }; }
pub(super) fn again(mut a: App) { KIT.with(|k| *k.borrow_mut() = a.kit.take()); }
pub(super) fn fresh(w: f32, h: f32) -> App { match KIT.with(|k| k.borrow_mut().take()) { None => open(sample(), w, h), Some(kit) => { let mut a = App::new(sample()); a.around_in = true; a.kit = Some(kit); a.manner("th", true); a.resize(w, h, 1.0, [0.0; 2]); a.clock(MS, TZ); rest(&mut a); a } } }
/// A desk with the page's own window to talk in, one that is too narrow for it, a tablet, a phone.
pub(super) const SIZES: [[f32; 2]; 4] = [[1470.0, 849.0], [1240.0, 760.0], [820.0, 900.0], [390.0, 844.0]];
/// How you stand to whoever's page it is.
#[derive(Clone, Copy, Debug, PartialEq)] pub(super) enum As { Owner, Friend, Stranger }
pub(super) fn at(size: [f32; 2], y: &str, who_is: &str, stand: As, song: bool) -> (App, usize) {
    let mut a = fresh(size[0], size[1]); let i = if stand == As::Owner { 0 } else { who(&a, who_is) };
    { let r = &mut a.house.rooms[i]; r.era = Some(Wear { id: y.into(), ..Wear::default() }); r.bond = if stand == As::Stranger { Bond::None } else { Bond::Friend }; r.song = if song { crate::data::Song { title: "a song".into(), by: "somebody".into(), url: "song/test.m4a".into() } } else { Default::default() }; }
    let id = a.house.rooms[i].id.clone(); go(&mut a, &id); (a, i)
}
/// Where the middle of a rect of the page is in the window, after the page has been moved until it can be seen.
fn find(a: &mut App, i: usize, g: usize, r: [f32; 4]) -> [f32; 2] {
    let b = a.worn(i).expect("a page"); let z = a.zoom(); let [top, high] = a.view(); let see = |a: &App| { let size = [(a.w / z).round(), (high / z).round()]; let o = b.off(g, size, a.down_to(i).round(), &a.windows(i, b)); let r = a.web.flow[&i].at(g, r, true); [(r[0] + o[0] + r[2] / 2.0) * z, (r[1] + o[1] + r[3] / 2.0) * z + top] };
    let p = see(a); if g == 0 && (p[1] < top + 60.0 || p[1] > a.h - 110.0 || p[1] < a.top + 60.0) { let v = a.down_to(i); let first = -a.before(i); a.web.down.insert(i, (v + (p[1] - top - 340.0) / z).max(first)); a.frame(); } see(a)
}
/// All of it that a press could change.
fn state(a: &App) -> String { format!("{:?} {:?} {:?} {} {} {:?} {:?} {:?} {:?} {:?} {}", a.place, a.cur(), a.over.is_some(), a.cover.to, a.live, a.web.down, a.drafts, a.web.shut, a.tune, a.notice.as_ref().map(|n| &n.0), serde_json::to_string(&a.house).expect("json")) + &format!("{:?} {} {} {:?}", a.chat, a.dress.to, a.web.play.month, a.web.play.who) + &format!("{:?}", a.web.lamp) }

/// The journal of 2004 says what its owner has really posted, the newest on top, and opens it; whoever has posted nothing has one line there.
#[test] fn a_journal_is_what_somebody_posted() {
    for size in [SIZES[0], SIZES[3]] {
        let (mut a, i) = at(size, "2004", "vesper", As::Friend, false); let id = a.house.rooms[i].id.clone(); let mut all: Vec<(i64, String)> = a.house.posts.iter().filter(|p| p.by == id).map(|p| (-p.when, p.text.clone())).collect(); all.sort(); assert!(all.len() > 1);
        for (n, (_, t)) in all.iter().take(3).enumerate() { assert!(a.holds(i, &format!("entry:{n}"))); assert_eq!(a.entry(i, &n.to_string()).map(|p| &p.text), Some(t)); }
        let there = |a: &mut App| a.spoken().iter().any(|s| s.words.contains(&all[0].1)); for _ in 0..12 { if there(&mut a) { break; } a.turn_page(-160.0); a.frame(); } assert!(there(&mut a), "the newest is read there"); let k = a.posts_of(i)[0]; assert!(matches!(a.does(i, None, Some("entry:0")), Some(Act::Post(p)) if p == k));
        a.house.posts.retain(|p| p.by != id); a.frame(); assert!(!a.holds(i, "entry:0") && !a.holds(i, "entrypic:0") && a.does(i, None, Some("entry:0")).is_none()); assert!(!a.spoken().iter().any(|s| s.words.contains(&all[0].1))); again(a);
    }
}

#[test] fn everything_that_looks_pressable_does_something_in_1998() { press_all(era("1998")) }
#[test] fn everything_that_looks_pressable_does_something_in_2001() { press_all(era("2001")) }
#[test] fn everything_that_looks_pressable_does_something_in_2007() { press_all(era("2007")) }
#[test] fn everything_that_looks_pressable_does_something_in_2009() { press_all(era("2009")) }
#[test] fn everything_that_looks_pressable_does_something_in_2014() { press_all(era("2014")) }
#[test] fn everything_that_looks_pressable_does_something_in_all_the_others() { for y in eras() { if !["1998", "2001", "2007", "2009", "2014"].contains(&y.0) { press_all(y); } } }
pub(super) fn press_all((y, id): (&str, &str)) {
    let mut dead = vec![]; let mut many = 0;
    for size in [SIZES[0], SIZES[1], SIZES[3]] { for stand in [As::Friend, As::Stranger, As::Owner] { if stand == As::Stranger && size == SIZES[1] { continue; } for song in [true, false] {
        let (a, i) = at(size, y, id, stand, song); let b = a.worn(i).expect("a page"); let alone = !a.page_talks(i); again(a);
        // the song only changes the player
        for (n, (g, x, top, w, h, on)) in b.looks.iter().enumerate() {
            if !song && !on.contains("song") { continue; } let (mut a, i) = at(size, y, id, stand, song); if !on.is_empty() && !board::holds(&Some(on.clone()), &|c| a.holds(i, c)) { again(a); continue; }
            if *g > 0 && alone && b.groups[g - 1].chat { again(a); continue; } many += 1; let p = find(&mut a, i, *g, [*x, *top, *w, *h]); if p[0] < 0.0 || p[0] > a.w || p[1] > a.top + a.h + a.foot { dead.push(format!("{y} {size:?} {stand:?}: {n} at {x} {top} is out of the window {p:?}")); again(a); continue; }
            let hit = a.hit(p); if matches!(hit, Act::Nothing | Act::Pane(_) | Act::Panel) { dead.push(format!("{y} {size:?} {stand:?} song {song}: nothing under what stands at {x:.0} {top:.0}, {w:.0} by {h:.0} (group {g}, if \"{on}\"): {hit:?}")); again(a); continue; }
            let was = state(&a); let asks = tap(&mut a, p[0], p[1]); if asks.iter().all(|k| matches!(k, Ask::Tick | Ask::Save)) && state(&a) == was { dead.push(format!("{y} {size:?} {stand:?}: {hit:?} at {x:.0} {top:.0} changes nothing")); } again(a);
        }
    } } }
    assert!(dead.is_empty(), "{} of {many}:\n{}", dead.len(), dead.join("\n"));
}
/// The button that is about how a page looks. To a visitor it is this look for their own page, to whoever's page it is it is where they dress it, and it says which: nobody gets their own layout, and nobody edits somebody else's.
#[test] fn the_button_about_the_look_says_what_it_does_to_a_visitor_and_to_the_owner() {
    const TAKES: &[&str] = &["get ", "use this", "steal this", "install ", "ใช้หน้าตานี้", "เอาห้องแบบนี้"]; const DRESSES: &[&str] = &["edit ", "change my", "customize", "แต่งบล็อก", "แต่งหน้านี้", "แต่งห้อง", "edit this"]; let mut bad = vec![];
    for (y, id) in eras() { for size in [SIZES[0], SIZES[3]] { for stand in [As::Friend, As::Stranger, As::Owner] {
        let (a, i) = at(size, y, id, stand, false); let b = a.worn(i).expect("a page"); again(a); let all: Vec<_> = b.hits.iter().filter(|h| h.act.as_deref() == Some("wear")).map(|h| (h.g, h.at, h.on.clone())).collect(); assert!(!all.is_empty(), "{y} {size:?} has none"); let mut met = 0;
        for (g, r, on) in all {
            let (mut a, i) = at(size, y, id, stand, false); if !board::holds(&on, &|c| a.holds(i, c)) { again(a); continue; } met += 1; let own = stand == As::Owner; let name = format!("{y} {size:?} {stand:?} at {r:?}");
            let says = b.draw.iter().filter(|d| d.g == g && board::holds(&d.on, &|c| a.holds(i, c))).filter_map(|d| match &d.what { board::What::Word { t, x, y, w, .. } if x + w / 2.0 > r[0] && x + w / 2.0 < r[0] + r[2] && *y > r[1] && *y < r[1] + r[3] + 1.0 => Some(t.as_str()), _ => None }).collect::<Vec<_>>().join(" ").to_lowercase();
            let (has, not) = if own { (DRESSES, TAKES) } else { (TAKES, DRESSES) }; if !has.iter().any(|w| says.contains(w)) || not.iter().any(|w| says.contains(w)) { bad.push(format!("{name}: says \"{says}\"")); }
            let p = find(&mut a, i, g, r); let hit = a.hit(p); if hit != Act::Wear(i) { bad.push(format!("{name}: {hit:?} lies there")); again(a); continue; } /* (a visitor who has made a page: they try the look on it, and one step back has theirs again) */ if !own { a.house.rooms[0].era = Some(Wear { id: "2007".into(), hue: 40.0, ..Wear::default() }); } let mine = a.house.rooms[0].era.clone(); tap(&mut a, p[0], p[1]); shell(&mut a);
            let (dresses, tried) = (a.dressing(), a.can_undo()); if !dresses || own == tried || (a.house.rooms[0].era == mine) != own { bad.push(format!("{name}: dresses {dresses}, tried {tried}")); } if tried { a.dress_act(dress::Do::Undo); let (now, mine) = (a.house.rooms[0].era.as_ref().unwrap(), mine.as_ref().unwrap()); if (&now.id, now.hue) != (&mine.id, mine.hue) { bad.push(format!("{name}: a step back is not their own page")); } } again(a);
        }
        if met == 0 { bad.push(format!("{y} {size:?} {stand:?}: there is none to press")); }
    } } }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
#[test] fn what_can_be_pressed_on_a_phone_is_large_enough_for_a_thumb() {
    let mut small = vec![]; for (y, b) in board::phones() { for h in b.hits.iter().filter(|h| h.act.as_deref() != Some("grab")) { if h.at[2] < 43.5 || h.at[3] < 43.5 { small.push(format!("{y} {:?}{:?} {:?}", h.go, h.act, h.at)); } } }
    assert!(small.is_empty(), "{}", small.join("\n"));
}
#[test] fn words_on_a_phone_can_be_read() {
    let thai = |t: &str| t.chars().any(|c| ('\u{e01}'..='\u{e5b}').contains(&c)); let mut small = vec![];
    for (y, b) in board::phones() { for d in &b.draw { if let board::What::Word { t, style, .. } = &d.what { let least = if thai(t) { 13.0 } else { 12.0 }; if style.s < least && !(style.f.starts_with("silk") && style.s >= 8.0 && d.g == 0 && t.len() < 12) && t.chars().any(char::is_alphabetic) { small.push(format!("{y} {t:?} {}", style.s)); } } } for w in &b.words { if w.style.s < 13.0 && !w.id.starts_with('@') { small.push(format!("{y} {} {}", w.id, w.style.s)); } } }
    assert!(small.is_empty(), "{}", small.join("\n"));
}
#[test] fn both_layouts_of_a_year_have_the_same_places() {
    for (y, b) in board::all() { let s = board::small(y).expect("for a phone");
        let words = |b: &board::Board| b.words.iter().filter(|w| !w.id.starts_with('@')).map(|w| w.id.clone()).collect::<std::collections::BTreeSet<_>>(); let photos = |b: &board::Board| b.draw.iter().filter_map(|d| if let board::What::Art { id: Some(id), .. } = &d.what { Some(id.clone()) } else { None }).collect::<std::collections::BTreeSet<_>>();
        assert_eq!(words(b), words(s), "{y}"); assert_eq!(photos(b), photos(s), "{y}"); let parts = |b: &board::Board| b.parts.iter().map(|p| p.id.clone()).collect::<std::collections::BTreeSet<_>>(); let (d, p) = (parts(b), parts(s)); assert!(d.is_subset(&p), "{y}: a phone has no {:?}", d.difference(&p).collect::<Vec<_>>());
        for p in &b.parts { let q = s.parts.iter().find(|q| q.id == p.id).expect("the same part"); assert!(q.at[2] > 0.0 && q.at[3] > 0.0, "{y} {}", p.id); }
    }
}
#[test] fn the_window_decides_which_layout_it_is() {
    for (y, id) in eras() { let (mut a, i) = at([1470.0, 849.0], y, id, As::Friend, true); let (desk, hand) = (board::of(y).unwrap(), board::small(y).unwrap()); assert!(std::ptr::eq(a.worn(i).unwrap(), desk) && a.page_talks(i)); let from = if desk.finest().is_some_and(|f| f.0 < 12.0) { 1200.0 } else { desk.reach }; assert_eq!(desk.from, from, "{y}");
        for w in [1100.0, 1010.0, 900.0, 820.0, 600.0, 390.0, 360.0, from - 1.0, from, 1280.0, 2200.0] { a.resize(w, 800.0, 1.0, [0.0; 2]); rest(&mut a); let b = a.worn(i).unwrap(); let phone = w < from; assert!(std::ptr::eq(b, if phone { hand } else { desk }), "{y} {w}"); let z = a.zoom(); assert!((if phone { b.w } else { b.reach }) * z <= w + 1.0, "{y} {w}: cut off");
            // nothing is smaller than somebody can read, except on a real desk, where a year's letters are as small as they were
            let (s, t) = b.finest().unwrap(); assert!(w >= board::DESK || s * z >= if w < 390.0 { 11.0 } else { 11.99 }, "{y} {w}: {t:?} is {}", s * z); }
        again(a); }
}

#[test] fn a_song_plays_when_it_is_asked_to_and_stops_when_its_page_is_left() {
    for size in [SIZES[0], SIZES[3]] {
        let (mut a, i) = at(size, "2001", "luna", As::Friend, true); assert!(a.asks().iter().all(|k| !matches!(k, Ask::Song { .. })), "never by itself");
        a.act(Act::Do(Deed::Play)); let s = a.asks(); assert!(s.contains(&Ask::Song { url: "song/test.m4a".into(), play: true, at: 0.0 }), "{s:?}"); assert!(!a.holds(i, "playing"), "not before it can be heard"); let still = a.web.turn; rest(&mut a); assert_eq!(a.web.turn, still);
        a.song(30.0, 120.0, true); rest(&mut a); assert!(a.holds(i, "playing") && a.far(i, "song") > 0.2 && a.web.turn != still); assert_eq!(a.tells(i, "@at").as_deref(), Some("00:30")); assert_eq!(a.tells(i, "@length").as_deref(), Some("02:00"));
        a.act(Act::Do(Deed::Play)); assert!(a.asks().iter().any(|k| matches!(k, Ask::Song { play: false, .. }))); let still = a.web.turn; rest(&mut a); assert_eq!(a.web.turn, still, "it stands still");
        // once somebody pressed play, the next page is heard too, one song at a time
        a.act(Act::Do(Deed::Play)); a.asks(); a.song(1.0, 120.0, true); let k = who(&a, "raven"); a.house.rooms[k].song = crate::data::Song { title: "b".into(), url: "song/b.m4a".into(), ..Default::default() }; a.act(Act::Visit(k)); rest(&mut a); let s: Vec<Ask> = a.asks().into_iter().filter(|k| matches!(k, Ask::Song { .. })).collect(); assert!(matches!(&s[..], [Ask::Song { play: false, .. }, Ask::Song { play: true, url, .. }] if url == "song/b.m4a"), "{s:?}");
        a.song(1.0, 60.0, true); a.act(Act::Do(Deed::Play)); a.asks(); a.act(Act::Visit(i)); rest(&mut a); assert!(a.asks().iter().all(|k| !matches!(k, Ask::Song { play: true, .. })), "whoever stopped it wants it quiet");
        a.act(Act::Do(Deed::Play)); a.song(1.0, 60.0, true); a.asks(); a.act(Act::Tab(Place::Chats)); rest(&mut a); assert!(a.asks().iter().any(|k| matches!(k, Ask::Song { play: false, .. })), "leaving is quiet");
    }
}
#[test] fn a_vote_counts_once_and_a_guestbook_is_for_friends() {
    let (mut a, i) = at(SIZES[0], "2001", "luna", As::Friend, false); let ([x, y, z], mine) = a.votes(i); assert!(x + y + z > 0 && mine.is_none()); let shown = a.book(i).count(); a.act(Act::Do(Deed::Vote(1))); assert_eq!(a.votes(i), ([x, y + 1, z], Some(1))); a.act(Act::Do(Deed::Vote(0))); assert_eq!(a.votes(i), ([x + 1, y, z], Some(0)), "a mind can be changed"); assert_eq!(a.book(i).count(), shown, "votes are not in the guestbook"); a.act(Act::Do(Deed::Vote(0))); assert_eq!(a.votes(i).0, [x + 1, y, z]);
    a.act(Act::Do(Deed::Sign)); rest(&mut a); assert_eq!(a.live, "sign"); a.typed("สวัสดี", true); rest(&mut a); assert_eq!(a.book(i).next().map(|n| (n.text.as_str(), n.by.as_str())), Some(("สวัสดี", "me"))); let n = a.book(i).count(); press(&mut a, Act::Do(Deed::Unsign(0))); assert_eq!(a.book(i).count(), n - 1, "what you wrote can be taken back"); a.act(Act::Do(Deed::Unsign(0))); assert_eq!(a.book(i).count(), n - 1, "what somebody else wrote cannot"); assert!(matches!(a.over, Some(over::Over::Shelf(k, Shelf::Book)) if k == i));
    let (mut a, i) = at(SIZES[3], "2001", "luna", As::Stranger, false); let was = a.book(i).count(); a.act(Act::Do(Deed::Vote(1))); assert!(a.votes(i).1.is_none() && a.notice.is_some()); a.act(Act::Do(Deed::Sign)); rest(&mut a); a.typed("hi", true); assert_eq!(a.book(i).count(), was);
    // on the server it is a line in the guestbook, and it is taken back when it did not get there
    let mut a = inside(); let v = who(&a, "01a-vex"); a.house.rooms[v].era = Some(Wear { id: "2001".into(), ..Wear::default() }); go(&mut a, "01a-vex"); a.asks(); a.act(Act::Do(Deed::Vote(2))); let c = calls(&a.asks()); let c = c.iter().find(|c| c.2.ends_with("/guestbook")).expect("asked"); assert_eq!((c.1.as_str(), c.3["content"].as_str()), ("POST", Some("☑ none i hate being found"))); assert_eq!(a.votes(v).1, Some(2)); a.answer(c.0, 500, ""); assert_eq!(a.votes(v).1, None); assert!(a.notice.is_some());
}
#[test] fn the_calendar_is_this_month_and_a_day_shows_what_was_posted_on_it() {
    for size in [SIZES[0], SIZES[3]] {
        let (mut a, i) = at(size, "2009", "yuki", As::Friend, false); let b = a.worn(i).unwrap(); let days: std::collections::BTreeSet<i64> = a.posts_of(i).iter().map(|k| when::wall(a.house.posts[*k].when, a.tz).day).collect(); let today = when::wall(a.now(), a.tz); let c = b.cal.as_ref().expect("a calendar");
        a.frame(); let mut seen = 0; for d in days { let w = when::wall(d * 86_400_000 - a.tz as i64 * 60_000 + 3_600_000, a.tz); if (w.y, w.m) != (today.y, today.m) { continue; } let first = (w.wd + 35 - (w.d as usize - 1)) % 7; let n = first + w.d as usize - 1; let r = [c.x + (n % 7) as f32 * c.w, c.y + (n / 7) as f32 * c.h, c.w, c.h]; let p = find(&mut a, i, c.g, r); assert_eq!(a.hit(p), Act::Do(Deed::Shelf(Shelf::Day(d))), "{size:?} {}", w.d); tap(&mut a, p[0], p[1]); assert!(matches!(a.over, Some(over::Over::Shelf(_, Shelf::Day(x))) if x == d)); a.act(Act::Shut); rest(&mut a); seen += 1; }
        assert!(seen > 0); let m = a.tells(i, "@month"); a.act(Act::Do(Deed::Month(-1))); assert_ne!(a.tells(i, "@month"), m); rest(&mut a); a.act(Act::Do(Deed::Month(1))); a.act(Act::Do(Deed::Month(1))); assert_eq!(a.tells(i, "@month"), m, "not past today");
    }
}
#[test] fn the_keys_of_a_phone_write() {
    let (mut a, i) = at(SIZES[0], "2001", "luna", As::Friend, false); for k in ['4', '4', '4'] { a.act(Act::Do(Deed::Key(k))); } assert_eq!(a.drafts[&To::One(i)], "i"); a.act(Act::Do(Deed::Key('0'))); a.act(Act::Do(Deed::Key('6'))); assert_eq!(a.drafts[&To::One(i)], "i m"); rest(&mut a); a.act(Act::Do(Deed::Key('6'))); assert_eq!(a.drafts[&To::One(i)], "i mm", "after a while it is a new letter"); a.act(Act::Do(Deed::Key('#'))); assert_eq!(a.drafts[&To::One(i)], "i m"); assert_eq!(a.tells(i, "@sms").as_deref(), Some("157/160")); let n = a.house.rooms[i].talk.len(); a.act(Act::Send); assert_eq!(a.house.rooms[i].talk.len(), n + 1);
}
#[test] fn a_window_that_was_closed_opens_again_when_you_want_to_talk() {
    for (y, id) in eras() { let (mut a, i) = at(SIZES[0], y, id, As::Friend, true); let g = a.worn(i).unwrap().groups.iter().position(|g| g.chat).unwrap(); a.act(Act::Do(Deed::Close(g))); rest(&mut a); assert!(!a.page_talks(i) && a.shut_up(i), "{y}"); a.act(Act::Do(Deed::Talk)); rest(&mut a); assert!(a.page_talks(i) && a.live == "talk", "{y}"); }
}
#[test] fn a_page_grows_with_what_is_written_and_closes_up_where_something_is_missing() {
    for (y, id) in eras() { let (mut a, i) = at(SIZES[3], y, id, As::Friend, true); let end = a.web.flow[&i].end(); a.house.rooms[i].song = Default::default(); a.web.rev += 1; a.frame(); rest(&mut a); assert!(a.web.flow[&i].end() < end || matches!(y, "2009" | "2016"), "{y}: the player's place stays empty");
        let Some(w) = a.worn(i).unwrap().words.iter().find(|w| w.col.is_some() && w.most.is_none()) else { panic!("{y}: nothing grows") }; let end = a.web.flow[&i].end(); a.house.rooms[i].era.as_mut().unwrap().words.insert(w.id.clone(), "we sat on the steps until the last train had gone and nobody said a word ".repeat(12)); a.stale[i] = true; a.web.rev += 1; a.frame(); rest(&mut a); assert!(a.web.flow[&i].end() > end + 60.0, "{y} {}", w.id); }
}
#[test] fn on_a_desk_all_that_is_below_waits_for_the_longest_column() {
    for (y, id) in ["1998", "2007", "2009"].map(era) {
        let write = |t: &str| { let (mut a, i) = at(SIZES[0], y, id, As::Friend, true); a.house.rooms[i].era.as_mut().unwrap().words.insert("about".into(), t.into()); a.stale[i] = true; a.web.rev += 1; a.frame(); rest(&mut a); let b = a.worn(i).unwrap(); let f = a.web.flow[&i].clone(); let end = f.end(); again(a); (b, f, end) };
        let (b, f, end) = write(&"we sat on the steps until the last train had gone and nobody said a word ".repeat(16)); assert!(end > 100.0, "{y}: {end}"); let w = b.words.iter().find(|w| w.id == "about").unwrap(); let of = w.of.expect("in a column"); let band = &b.bands[of[0]];
        // the words are as long as they are, and what comes next in every column of that page is as much lower
        let down = f.by(0, w.x + 20.0, 40.0, w.at[1] + w.at[3]); assert!(down > 200.0, "{y}: {down}"); if let Some(whole) = b.bands.iter().find(|b| b.of.is_none() && b.x[1] - b.x[0] > 1000.0) { let d: Vec<f32> = [0.1, 0.4, 0.68].map(|k| f.by(0, b.reach * k, 40.0, whole.y + 4.0)).into(); assert!(d[0] > 100.0 && d.iter().all(|v| (v - d[0]).abs() < 0.1), "{y}: {d:?}"); }
        // a few words leave no hole, and nothing slides over the photo beside them
        let (_, f, end) = write("hi"); let up = f.by(0, w.x + 20.0, 40.0, band.y); let photo = band.ends.iter().enumerate().filter(|(n, _)| *n != of[1]).map(|(_, e)| *e).fold(0.0, f32::max).min(band.y); assert!(band.y + up >= photo - 0.1, "{y}: {up}"); assert!(b.h + end >= b.tall - 0.1, "{y}: {end}");
    }
}
#[test] fn a_box_beside_a_photo_ends_where_their_row_ends() {
    // 2007 in a hand: who she is stands in a box as high as her photo, and what comes next begins below both
    let (mut a, i) = at(SIZES[3], "2007", "kittie", As::Friend, true); let b = a.worn(i).unwrap(); let band = &b.bands[0]; let [l, r] = band.sides[1]; let row = [l, band.y - 200.0, r - l, 200.0]; let next = band.y + 9.0;
    for (n, long) in [(1, false), (6, false), (24, true)] { a.house.rooms[i].era.as_mut().unwrap().words.insert("who".into(), vec!["a line"; n].join("\n")); a.stale[i] = true; a.web.rev += 1; a.frame(); rest(&mut a); let f = &a.web.flow[&i]; let foot = { let r = f.at(0, row, true); r[1] + r[3] }; let down = f.by(0, l + 20.0, 40.0, next); assert!((foot - band.y - down).abs() < 0.1, "{n}: ends at {foot}, the next is {down} lower"); assert_eq!(down > 100.0, long, "{n}: {down}"); } again(a);
}
#[test] fn words_that_take_more_than_a_line_make_their_page_longer() {
    // a name is one line, and is set smaller when it is long; what somebody tells about themselves is not cut
    let mut cut = vec![]; for (y, b) in board::all().iter().chain(board::phones()) { for w in &b.words { if w.col.is_none() && !w.id.starts_with('@') && !["title", "hello"].contains(&w.id.as_str()) && w.at[3] / w.lead > 1.4 { cut.push(format!("{y} {} ({} wide)", w.id, b.w)); } } } assert!(cut.is_empty(), "{cut:?}");
}
#[test] fn what_somebody_writes_stays_inside_its_box() {
    // the letters of an old screen are wider than the ones a line is broken by (Bam's page ran out of a phone on the right)
    let mut a = fresh(390.0, 844.0); let said: Vec<String> = a.house.rooms.iter().filter_map(|r| r.era.as_ref()).flat_map(|e| e.words.values().cloned()).chain(["I'm Bam, 22. I fix old radios in a basement in Chiang Mai and wear goggles because of the soldering, not because it looks cool.".into(), "เมื่อคืนนั่งซ่อมวิทยุจนเกือบเช้า แล้วก็หลับไปบนโต๊ะ ตื่นมาหน้ามีรอยน็อตติดอยู่ 555".into()]).collect(); let mut many = 0; let mut out = vec![];
    let mut kit = a.kit.take().expect("letters");
    for (y, b) in crate::board::all().iter().chain(crate::board::phones()) { for w in b.words.iter().filter(|w| w.style.hard == 1 && w.style.walk.is_none() && w.w > 100.0) { for t in &said {
        let l = Look { size: w.style.s, track: w.style.track, lead: w.lead / w.style.s, max: w.w, hard: true, ..Look::default() }; let wide = kit.ty.measure(t, Some(&w.style.f), l).0; let free = Look { max: f32::INFINITY, ..l }; let gap = kit.ty.measure("n n", Some(&w.style.f), free).0 - kit.ty.measure("nn", Some(&w.style.f), free).0; many += 1; if wide > w.w + gap + 1.5 { out.push(format!("{y} {}: {wide} in {} \"{}\"", w.id, w.w, t.chars().take(40).collect::<String>())); }
    } } }
    a.kit = Some(kit); again(a); assert!(many > 500, "{many}"); assert!(out.is_empty(), "{} of {many}:\n{}", out.len(), out[..out.len().min(20)].join("\n"));
}

// ---- somebody who came by a link, without an account, on the page of a person who exists
use super::first_screen::{home, long, paths};
/// Everything the server tells a visitor of them: a friend, a photo, a poll and a guestbook.
pub(super) fn came(size: [f32; 2], y: &str, k: usize) -> (App, usize) {
    let mut a = fresh(size[0], size[1]); a.asks(); a.go("/@vex"); let c = paths(&mut a); assert_eq!(c[0].1, "/api/profiles/vex");
    a.answer(c[0].0, 200, &json!({ "user": person(&long(k), "Vex"), "profile": { "songUrl": "/media/s.m4a", "songTitle": "mine", "theme": { "era": { "id": y, "words": { "p1": "tea", "p2": "coffee", "p3": "neither" } } } }, "top8": [person(&long(7), "Mai")], "mutualFriends": [], "counts": { "friends": 12 } }).to_string());
    let i = who(&a, &long(k)); assert_eq!(a.place, Place::Page(i)); let c = paths(&mut a); let of = |p: &str| c.iter().find(|c| c.1 == p).unwrap_or_else(|| panic!("{p} is not asked for: {c:?}")).0; let (book, posts) = (of("/api/profiles/vex/guestbook"), of(&format!("/api/users/{}/posts", long(k))));
    a.answer(book, 200, &json!({ "entries": [{ "id": long(60), "author": person(&long(7), "Mai"), "content": "first!!", "createdAt": MS - 9_000 }, { "id": long(61), "author": person(&long(7), "Mai"), "content": "☑ tea", "createdAt": MS - 10_000 }] }).to_string()); a.answer(posts, 200, &posts_of(k).to_string()); rest(&mut a); a.asks(); assert!(!a.net.on() && a.visitor(i)); (a, i)
}
fn posts_of(k: usize) -> Value { json!({ "posts": [{ "id": long(50), "author": person(&long(k), "Vex"), "caption": "rain", "media": [{ "url": "/media/a.jpg", "width": 800, "height": 800 }], "likeCount": 3, "commentCount": 0, "likedByMe": false, "createdAt": MS - 60_000 }] }) }
/// All that is known of everybody who exists, what they would be told, and what you would believe you had told them.
fn theirs(a: &App) -> String { let h = &a.house; let real = |id: &str| super::super::net::theirs(id); format!("{} {} {:?} {:?} {:?}", serde_json::to_string(&h.rooms.iter().filter(|r| real(&r.id)).collect::<Vec<_>>()).expect("writes"), serde_json::to_string(&h.posts.iter().filter(|p| real(&p.by)).collect::<Vec<_>>()).expect("writes"), a.drafts, a.toast.is_some(), a.notice.as_ref().map(|n| &n.0)) }
fn told(asks: &[Ask]) -> Vec<String> { calls(asks).into_iter().filter(|c| c.1 != "GET").map(|c| format!("{} {}", c.1, c.2)).collect() }
fn write(a: &mut App, field: &'static str, t: &str) { a.live = field; rest(a); a.frame(); assert_eq!(a.field.as_ref().map(|f| f.id.as_str()), Some(field)); a.typed(t, true); }
fn at_the_door(a: &App) -> bool { matches!(a.over, Some(over::Over::Desk(super::super::account::Desk::Up))) }

#[test] fn a_visitor_sees_the_person_and_not_the_sample() {
    for (y, _) in eras() { for size in [SIZES[0], SIZES[3]] { let (mut a, i) = came(size, y, 4); let b = a.worn(i).unwrap(); assert_eq!(a.circle(i), [who(&a, &long(7))], "{y}"); assert!(a.holds(i, "real") && !a.holds(i, "friend:1") && !a.page_talks(i), "{y}"); assert_eq!(a.tells(i, "@friends").as_deref(), Some("12")); assert_eq!(a.tells(i, "@book").as_deref(), Some("1"));
        let faces = drawn(&mut a); for r in ["era/raven.png", "era/kittie.jpg", "era/yuki_face.jpg", "era/luna_face.jpg"] { let old: Vec<_> = b.friends.iter().flat_map(|f| f.faces.iter()).filter(|n| matches!(&b.draw[**n].what, crate::board::What::Art { a, .. } if format!("era/{}", b.art[*a].0) == r)).collect(); assert!(old.is_empty() || !faces.iter().any(|f| f == r) || y == a.house.rooms[i].id, "{y} {size:?}: {r} is not a friend of theirs"); }
        again(a); } }
}
/// Whoever comes from a link and is not signed in is told nothing about a real person that somebody made up for the sample.
#[test] fn a_visitor_is_told_nothing_that_was_made_up() {
    for (y, _) in eras() { for size in [SIZES[0], SIZES[3]] { let (mut a, i) = came(size, y, 4); let b = a.worn(i).unwrap(); let year = warren_page::year(y).unwrap(); let mut n = 0;
        for w in &b.words { if let Some(s) = year.slot(&w.id) { n += 1; assert_eq!(a.unwritten(i, &w.id), s.unwritten("Vex"), "{y} {size:?} {}", w.id); } } assert!(n > 3, "{y}: {n}");
        let c = a.cast_of(i, b, true).expect("a cast"); for (n, d) in b.draw.iter().enumerate() { match &d.what { crate::board::What::Art { a: k, .. } if b.art[*k].0 == "@me" => assert!(c.hide.contains(&n), "{y}: who looks is nobody yet"), _ if d.own == 1 => assert!(c.hide.contains(&n), "{y}: said about somebody else's photo"), _ => {} } } again(a); } }
}
#[test] fn nothing_on_a_page_is_done_for_a_visitor_except_the_sheet() {
    let (mut bad, mut doors, mut many) = (vec![], 0, 0);
    for (y, _) in eras() { for size in [SIZES[0], SIZES[1], SIZES[3]] {
        let (a, i) = came(size, y, 4); let b = a.worn(i).expect("a page"); again(a);
        for (n, (g, x, top, w, h, on)) in b.looks.iter().enumerate() {
            let (mut a, i) = came(size, y, 4); if !on.is_empty() && !board::holds(&Some(on.clone()), &|c| a.holds(i, c)) { again(a); continue; } if *g > 0 && b.groups[g - 1].chat { again(a); continue; }
            // the place kept for whoever looks is empty while nobody is signed in
            if b.hits.iter().any(|q| q.go.as_deref() == Some("you") && q.g == *g && x + w / 2.0 > q.at[0] && x + w / 2.0 < q.at[0] + q.at[2] && top + h / 2.0 > q.at[1] && top + h / 2.0 < q.at[1] + q.at[3]) { again(a); continue; }
            let p = find(&mut a, i, *g, [*x, *top, *w, *h]); let hit = a.hit(p); let (was, all) = (theirs(&a), state(&a)); many += 1; let asks = tap(&mut a, p[0], p[1]); let at = format!("{y} {size:?} {n}: {hit:?}");
            if theirs(&a) != was { bad.push(format!("{at} changed something of theirs")); } let t = told(&asks); if !t.is_empty() { bad.push(format!("{at} sent {t:?}")); } if state(&a) == all && asks.iter().all(|k| matches!(k, Ask::Tick | Ask::Save)) { bad.push(format!("{at} did nothing at all")); } if at_the_door(&a) { doors += 1; } again(a);
        }
        // and what stands on the sheets a page opens
        for open in [Act::Do(Deed::Shelf(Shelf::Pics)), Act::Do(Deed::Shelf(Shelf::Words)), Act::Do(Deed::Shelf(Shelf::Book)), Act::Do(Deed::Shelf(Shelf::Friends)), Act::Post(usize::MAX)] {
            let lift = |a: &mut App| { let k = a.house.posts.iter().position(|p| p.id == long(50)).expect("their photo"); a.act(if open == Act::Post(usize::MAX) { Act::Post(k) } else { open }); rest(a); a.asks(); };
            let (mut a, _) = came(size, y, 4); lift(&mut a); let from = a.hits.iter().rposition(|h| h.act == Act::Panel).unwrap_or(0); let acts: Vec<Act> = a.hits[from..].iter().map(|h| h.act).collect(); let acts = acts.iter().chain(a.hits.iter().map(|h| &h.act).filter(|x| matches!(x, Act::Like(_) | Act::Add(_)))).copied().collect::<Vec<_>>(); again(a);
            for act in acts { let (mut a, _) = came(size, y, 4); lift(&mut a); let was = theirs(&a); a.act(act); let t = told(&a.asks()); rest(&mut a); many += 1; let at = format!("{y} {size:?} on {open:?}: {act:?}"); if theirs(&a) != was { bad.push(format!("{at} changed something of theirs")); } if !t.is_empty() { bad.push(format!("{at} sent {t:?}")); } if at_the_door(&a) { doors += 1; } again(a); }
        }
        // what is typed: a comment, a note, and what a keyboard could still do
        let (mut a, i) = came(size, y, 4); let k = a.house.posts.iter().position(|p| p.id == long(50)).unwrap(); a.act(Act::Post(k)); let was = theirs(&a); write(&mut a, "note", "nice"); assert!(at_the_door(&a), "{y}"); let to = a.under_post(&long(50)); assert_eq!(a.drafts.remove(&to).as_deref(), Some("nice"), "it is not lost"); assert_eq!(theirs(&a), was); assert!(told(&a.asks()).is_empty()); a.act(Act::Shut);
        for d in [Deed::Sign, Deed::Vote(1), Deed::Talk, Deed::Key('4'), Deed::Attach] { a.act(Act::Do(d)); assert!(at_the_door(&a), "{y} {d:?}"); a.act(Act::Shut); assert!(a.mine.wish.is_none()); } a.act(Act::Nudge); assert!(at_the_door(&a)); a.act(Act::Shut); a.act(Act::Do(Deed::Shelf(Shelf::Book))); a.sign("hello".into()); assert_eq!(theirs(&a), was, "{y} {i}"); assert!(told(&a.asks()).is_empty()); again(a);
    } }
    assert!(bad.is_empty(), "{} of {many}:\n{}", bad.len(), bad[..bad.len().min(40)].join("\n")); assert!(many > 400 && doors > 60, "{many} pressed, {doors} led to the sheet");
}
#[test] fn whoever_joins_gets_what_they_pressed() {
    // 2 is a friend of theirs already, 4 is not: only friends write in a guestbook
    let join = |k: usize, press: &dyn Fn(&mut App)| { let (mut a, _) = came(SIZES[3], "2001", k); press(&mut a); assert!(at_the_door(&a)); a.asks(); a.move_in_as(&long(1)); a.clock(MS, 420); let c = paths(&mut a); let of = |p: &str| c.iter().find(|c| c.1 == p).unwrap_or_else(|| panic!("{p}: {c:?}")).0; let (mut sent, mut said) = (vec![], false);
        a.answer(of("/api/home"), 200, &home().to_string()); a.answer(of("/api/profiles/vex"), 200, &json!({ "user": person(&long(k), "Vex"), "profile": { "theme": { "era": { "id": "2001", "words": { "p1": "tea", "p2": "coffee", "p3": "neither" } } } } }).to_string()); said |= a.notice.is_some();
        for _ in 0..4 { rest(&mut a); let c = calls(&a.asks()); for (id, how, path, body) in c { if how != "GET" { sent.push((how, path, body)); } else if path.ends_with("/posts") { a.answer(id, 200, &posts_of(k).to_string()); } else if path.ends_with("/guestbook") { a.answer(id, 200, r#"{"entries":[]}"#); } } } let i = who(&a, &long(k)); assert!(a.place == Place::Page(i) || a.open_post().is_some() && a.trail.last().is_some_and(|w| w.place == Place::Page(i)), "{:?}", a.place); assert!(a.mine.wish.is_none(), "{:?}", a.mine.wish); (a, i, sent, said) };
    let (a, i, sent, _) = join(2, &|a| a.act(Act::Do(Deed::Vote(1)))); assert!(sent.iter().any(|s| s.0 == "POST" && s.1 == "/api/profiles/vex/guestbook" && s.2["content"] == "☑ coffee"), "{sent:?}"); assert_eq!(a.votes(i).1, Some(1), "the guestbook that came afterwards did not know of it yet"); again(a);
    let (a, _, sent, said) = join(4, &|a| a.act(Act::Do(Deed::Vote(1)))); assert!(sent.iter().all(|s| !s.1.contains("guestbook")), "{sent:?}"); assert!(said, "it is said why not"); again(a);
    let (a, i, sent, _) = join(4, &|a| a.act(Act::Do(Deed::Sign))); assert!(matches!(a.over, Some(over::Over::Shelf(k, Shelf::Book)) if k == i)); assert!(sent.iter().all(|s| !s.1.contains("guestbook") && !s.1.contains("relationships")), "nobody asked for more: {sent:?}"); again(a);
    let (a, _, sent, _) = join(4, &|a| { let k = a.house.posts.iter().position(|p| p.id == long(50)).unwrap(); a.act(Act::Like(k)); }); assert_eq!(sent.iter().filter(|s| s.0 == "PUT" && s.1 == format!("/api/posts/{}/like", long(50))).count(), 1, "{sent:?}"); assert!(a.house.posts.iter().any(|p| p.id == long(50) && p.liked)); again(a);
    let (a, _, sent, _) = join(4, &|a| { let k = a.house.posts.iter().position(|p| p.id == long(50)).unwrap(); a.act(Act::Post(k)); write(a, "note", "nice"); }); assert_eq!(a.open_post(), Some(long(50))); assert_eq!(a.text("note"), "nice", "still there to send"); assert!(sent.iter().all(|s| !s.1.contains("comments")), "{sent:?}"); again(a);
}
#[test] fn a_song_on_another_site_is_opened_there_and_never_handed_to_the_player() {
    for (y, id) in eras() { for size in [SIZES[0], SIZES[1], SIZES[3]] {
        let gone = |a: &mut App, i: usize| { a.house.rooms[i].song = crate::data::Song { title: "a video".into(), by: "somebody".into(), url: "https://www.youtube.com/watch?v=abc".into() }; a.web.rev += 1; a.frame(); rest(a); a.asks(); };
        let (mut a, i) = at(size, y, id, As::Friend, true); assert!(a.holds(i, "tape") && !a.holds(i, "away")); gone(&mut a, i); assert!(!a.holds(i, "tape") && a.holds(i, "away") && a.holds(i, "song"), "{y}"); assert_eq!(a.tells(i, "@where").as_deref(), Some("ฟังที่ youtube.com"));
        for d in [Deed::Play, Deed::Again, Deed::From(40)] { a.act(Act::Do(d)); rest(&mut a); assert!(!a.asks().iter().any(|k| matches!(k, Ask::Song { play: true, .. })), "{y} {d:?}"); }
        let b = a.worn(i).unwrap(); again(a); let mut found = 0;
        for (g, x, top, w, h, on) in b.looks.iter().filter(|l| l.5.contains("away") || l.5.contains("tape")) { let (mut a, i) = at(size, y, id, As::Friend, true); gone(&mut a, i); let there = on.split(' ').all(|c| match c.strip_prefix('!') { Some(c) => !a.holds(i, c), None => a.holds(i, c) }); assert!(!(there && on.contains("tape"))); if !there { again(a); continue; }
            let p = find(&mut a, i, *g, [*x, *top, *w, *h]); assert_eq!(a.hit(p), Act::Do(Deed::Listen), "{y} {size:?}"); let asks = tap(&mut a, p[0], p[1]); assert!(asks.contains(&Ask::Open { url: "https://www.youtube.com/watch?v=abc".into() }), "{y} {size:?} {asks:?}"); assert!(!asks.iter().any(|k| matches!(k, Ask::Song { .. }))); found += 1; again(a); }
        assert!(found > 0, "{y} {size:?}: nowhere to press");
    } }
    // which is which, and whose site it says
    let (mut a, i) = at(SIZES[0], "2001", "luna", As::Friend, true);
    for (url, tape, says) in [("/media/a.m4a", true, ""), ("/media/abc?w=1", true, ""), ("https://warren.watsocial.net/media/x", true, ""), ("song/king.m4a", true, ""), ("https://x.example/a.MP3?dl=1", true, ""), ("https://youtu.be/abc", false, "youtu.be"), ("https://open.spotify.com/track/1", false, "open.spotify.com"), ("https://soundcloud.com/a/b", false, "soundcloud.com"), ("https://youtube.com@evil.example/a", false, "evil.example"), ("https://evil.example/youtube.com/watch.mp3.html", false, "evil.example")] {
        a.house.rooms[i].song.url = url.into(); assert_eq!((a.holds(i, "tape"), a.holds(i, "away")), (tape, !tape), "{url}"); if !tape { assert_eq!(a.tells(i, "@where"), Some(format!("ฟังที่ {says}"))); } }
    for no in ["javascript:alert(1)", "file:///etc/passwd", "warren://x", "youtube", ""] { a.house.rooms[i].song.url = no.into(); assert!(!a.holds(i, "song"), "{no}"); } again(a);
}
#[test] fn nobody_can_put_words_in_somebody_elses_mouth() {
    for (y, _) in eras() { for size in [SIZES[0], SIZES[3]] {
        // what an owner can write on is theirs; what others said comes out of the guestbook only
        let (mut a, i) = came(size, y, 4); let b = a.worn(i).unwrap(); let guests: Vec<usize> = b.guests.iter().flat_map(|g| g.all.0..g.all.1).collect(); assert!(!guests.is_empty() || y == "2001", "{y}"); // that one only counts them for n in &guests { assert!(!matches!(&b.draw[*n].what, crate::board::What::Word { id: Some(id), .. } if !id.starts_with('@')), "{y}: an owner can write what a guest says"); }
        a.house.rooms[i].era.as_mut().unwrap().words.extend(["c1", "c2", "c3", "c4", "g1", "guest1"].map(|k| (k.to_string(), "i never said this".to_string()))); a.house.rooms[i].book.clear(); a.stale[i] = true; a.web.rev += 1; a.frame(); rest(&mut a);
        let c = a.cast(i, b).unwrap(); for n in &guests { assert!(c.hide.contains(n), "{y} {size:?}: somebody from the sample speaks on the page of a person who exists"); } assert_eq!((a.tells(i, "@book").as_deref(), a.tells(i, "@shown").as_deref()), (Some("0"), Some("0"))); let all = a.spoken(); assert!(!all.iter().any(|s| s.words.contains("i never said this")), "{y}"); again(a);
    } }
    // your own guestbook: what somebody wrote can go, and that is all
    let (mut a, _) = at(SIZES[0], "2007", "kittie", As::Owner, false); a.house.rooms[0].book = vec![Note { raw: String::new(), id: "b-1".into(), by: "kittie".into(), text: "hi".into(), when: MS, ago: 0 }]; a.act(Act::Do(Deed::Shelf(Shelf::Book))); a.act(Act::Do(Deed::Unsign(0))); assert!(a.house.rooms[0].book.is_empty()); again(a);
}
#[test] fn a_page_does_not_count_whoever_waits_quietly() {
    let (mut a, i) = at(SIZES[0], "2007", "kittie", As::Friend, false); let n = |a: &App, w: &str| a.tells(i, w).unwrap().parse::<u32>().unwrap(); let (asks, mail) = (n(&a, "@asks"), n(&a, "@mail")); let k = a.house.rooms.iter().position(|r| r.bond == Bond::Asks).expect("somebody asks");
    { let r = &mut a.house.rooms[k]; (r.asks_far, r.talks_far, r.unread) = (true, true, 3); r.talk.push(Msg { id: "m1".into(), text: "hi".into(), when: MS, ..Msg::default() }); } assert_eq!((n(&a, "@asks"), n(&a, "@mail")), (asks - 1, mail), "somebody nobody you know knows"); again(a);
}
#[test] fn however_much_waits_its_number_is_as_large_as_ever_and_on_one_line() {
    for size in SIZES.into_iter().chain([[402.0, 874.0], [440.0, 956.0], [360.0, 780.0]]) { for waits in [1, 10, 38, 128] {
        let (mut a, i) = at(size, "2007", "kittie", As::Friend, false); a.resize(size[0], size[1], 2.0, [0.0; 2]); for r in &mut a.house.rooms { r.unread = 0; } for g in &mut a.house.groups { g.unread = 0; } a.house.rooms[i].unread = waits; a.web.rev += 1; rest(&mut a); let n = a.tells(i, "@mail").expect("a number"); assert_eq!(n, waits.to_string());
        a.kit().heard = Some(vec![]); a.web.seen.remove(&i); a.compose(i); let all = a.kit().heard.take().unwrap_or_default(); let b = a.worn(i).expect("a page"); let lead = b.words.iter().find(|k| k.id == "@mail").expect("its place").lead;
        let said: Vec<&([f32; 4], String)> = all.iter().filter(|h| h.1 == n).collect(); assert!(said.iter().any(|h| (h.0[3] - lead).abs() < 1.0), "{n} at {size:?}: {said:?}, a line is {lead}");
    } }
}
#[test] fn all_friends_of_somebody_are_theirs_and_not_yours() {
    let cards = |a: &App| { let from = a.hits.iter().rposition(|h| h.act == Act::Panel).unwrap_or(0); a.hits[from..].iter().filter_map(|h| if let Act::Card(k) = h.act { Some(k) } else { None }).collect::<Vec<_>>() }; let says = |a: &mut App, t: &str| a.spoken().iter().any(|s| s.words.contains(t));
    for (y, id) in eras() { for size in [SIZES[0], SIZES[2], SIZES[3]] {
        // in the sample house: every place that promises all of them
        let (a, i) = at(size, y, id, As::Friend, true); let b = a.worn(i).unwrap(); again(a); let mut doors = 0;
        for h in b.hits.iter().filter(|h| h.go.as_deref() == Some("all")) { for stand in [As::Friend, As::Owner] {
            if stand == As::Owner && h.g > 0 && b.groups[h.g - 1].chat { continue; } let (mut a, i) = at(size, y, id, stand, true); if !board::holds(&h.on, &|c| a.holds(i, c)) { again(a); continue; } let p = find(&mut a, i, h.g, h.at); tap(&mut a, p[0], p[1]); rest(&mut a); doors += 1;
            if stand == As::Owner { assert_eq!(a.place, Place::People, "{y} {size:?}: your own are where all people are"); } else { assert!(matches!(a.over, Some(over::Over::Shelf(k, Shelf::Friends)) if k == i), "{y} {size:?}"); let all = a.mates(i); assert!(!all.is_empty()); let seen = cards(&a); assert!(!seen.is_empty() && all.starts_with(&seen), "{y} {size:?}: {seen:?} of {all:?}"); let k = seen[0]; press(&mut a, Act::Card(k)); rest(&mut a); assert_eq!(a.cur(), k, "{y} {size:?}: each leads to their page"); }
            again(a);
        } }
        assert!(doors > 0, "{y} {size:?}: no way to all of them");
        // of somebody who exists a visitor is told whom they chose to show, and how many there are
        let (mut a, i) = came(size, y, 4); a.act(Act::Do(Deed::Shelf(Shelf::Friends))); rest(&mut a); let mai = who(&a, &long(7)); assert_eq!(cards(&a), [mai]); assert!(says(&mut a, "เห็นได้เฉพาะเพื่อนที่เลือกโชว์ไว้") && says(&mut a, "12")); a.asks(); press(&mut a, Act::Card(mai)); rest(&mut a); assert_eq!(a.cur(), mai); assert!(told(&a.asks()).is_empty());
        go(&mut a, &long(4)); a.house.rooms[i].top.clear(); a.act(Act::Do(Deed::Shelf(Shelf::Friends))); rest(&mut a); assert!(cards(&a).is_empty() && says(&mut a, "ไม่ได้เลือกเพื่อนคนไหนมาโชว์")); a.house.rooms[i].many = 0; a.frame(); assert!(says(&mut a, "ยังไม่มีเพื่อน")); again(a);
    } }
    // as many as the page says, in the sample too
    let (mut a, i) = at(SIZES[0], "2007", "kittie", As::Friend, false); let n = a.tells(i, "@friends").unwrap(); a.act(Act::Do(Deed::Shelf(Shelf::Friends))); rest(&mut a); assert_eq!(cards(&a).len().to_string(), n); again(a);
    // whoever you blocked is not shown to you among somebody's friends
    let (mut a, i) = at(SIZES[0], "2007", "kittie", As::Friend, false); let k = a.circle(i)[0]; a.house.rooms[k].bond = Bond::Blocked; a.act(Act::Do(Deed::Shelf(Shelf::Friends))); rest(&mut a); assert!(!cards(&a).contains(&k)); again(a);
}
#[test] fn a_song_that_cannot_be_played_says_so_and_one_that_is_slow_says_that() {
    let say = |a: &App, t: &str| a.notice.as_ref().is_some_and(|n| n.0 == t); let asked = |a: &mut App| a.asks().into_iter().filter_map(|k| if let Ask::Song { play, .. } = k { Some(play) } else { None }).collect::<Vec<_>>();
    for size in [SIZES[0], SIZES[3]] {
        // the shell could not: the button is there to press again, and the next page does not try by itself
        let (mut a, i) = at(size, "2007", "kittie", As::Friend, true); a.act(Act::Do(Deed::Play)); assert_eq!(asked(&mut a), [true]); a.song(-1.0, 0.0, false); a.frame(); assert!(say(&a, "เปิดเพลงนี้ไม่ได้") && !a.holds(i, "playing")); let k = who(&a, "raven"); a.house.rooms[k].song = crate::data::Song { title: "b".into(), url: "song/b.m4a".into(), ..Default::default() }; a.act(Act::Visit(k)); rest(&mut a); assert!(!asked(&mut a).contains(&true)); a.song(-1.0, 0.0, false); a.act(Act::Visit(i)); rest(&mut a); a.notice = None; a.act(Act::Do(Deed::Play)); assert_eq!(asked(&mut a), [true]);
        // it is on its way: said after a while, and not any more once it is here
        for _ in 0..60 { assert!(a.tick(1.0 / 30.0), "the app stays awake for it"); } a.tick(0.05); assert!(say(&a, "กำลังโหลดเพลง")); a.song(0.0, 0.0, false); assert!(say(&a, "กำลังโหลดเพลง"), "what a shell says while it waits is no failure"); a.song(0.1, 60.0, true); assert!(a.notice.is_none() && a.holds(i, "playing"));
        // nobody ever answered
        a.act(Act::Do(Deed::Play)); a.act(Act::Do(Deed::Play)); asked(&mut a); for _ in 0..60 * 26 { a.tick(1.0 / 60.0); } assert!(say(&a, "เปิดเพลงนี้ไม่ได้")); assert_eq!(asked(&mut a), [false]); a.song(-1.0, 0.0, false); assert!(a.web.play.wait.is_none()); again(a);
    }
}
