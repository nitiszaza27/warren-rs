//! The feed, the lists and the card about somebody, used by hand.
use super::*;
use super::super::{account::{About, Desk, Do, Last}, card};

fn tell(a: About) -> Act { Act::Desk(Do::Open(Desk::More(a))) }
/// The pointer comes to rest here for so many seconds.
fn point(a: &mut App, p: [f32; 2], secs: f32) { a.points(p[0], p[1]); for _ in 0..(secs * 60.0) as usize { a.tick(1.0 / 60.0); a.frame(); } }
fn alive(a: &mut App) -> usize { a.boards().len() }

#[test] fn whatever_others_make_can_be_reported_and_what_you_made_taken_away() {
    for (w, h) in [(1470.0, 849.0), (1100.0, 800.0), (390.0, 844.0)] { for quiet in [0, 2] {
        let mut a = open(sample(), w, h); a.act(Act::Quiet(quiet)); a.act(Act::Shut); let mine = |i: Option<usize>| i == Some(0);
        // every post in the feed, without opening it
        let k = a.house.posts.iter().position(|p| p.by == "kittie").expect("a post"); press(&mut a, tell(About::Post(k))); assert!(matches!(a.over, Some(over::Over::Desk(Desk::More(About::Post(x)))) if x == k)); assert!(spot(&a, Act::Desk(Do::Open(Desk::Tell(About::Post(k))))).is_some()); a.act(Act::Shut);
        // opened: the post, and everything said under it, however far down
        for k in 0..a.house.posts.len() { if !mine(a.house.find(&a.house.posts[k].by)) { a.act(Act::Post(k)); shell(&mut a); rest(&mut a); assert!(spot(&a, tell(About::Post(k))).is_some(), "post {k} at {w}"); }
            for n in 0..a.house.posts[k].notes.len() { a.act(Act::Post(k)); shell(&mut a); rest(&mut a); a.low = true; rest(&mut a); let to = a.whom("note").expect("open"); let whose = a.whose(About::Note(k, n)); a.act(Act::Menu(to, n)); rest(&mut a); shell(&mut a);
                // (one's own can be taken away from there, as in a chat, and it is asked first; so can anybody's under a post of one's own)
                assert_eq!(spot(&a, Act::Desk(Do::Open(Desk::Sure(Last::Delete(About::Note(k, n)))))).is_some(), mine(whose) || a.house.posts[k].by == "me", "note {n} of post {k} at {w}x{h}"); if mine(whose) { assert!(spot(&a, tell(About::Note(k, n))).is_none()); a.key("escape"); a.act(Act::Shut); continue; } press(&mut a, tell(About::Note(k, n)));
                let own = mine(a.whose(About::Note(k, n))); assert_eq!(spot(&a, Act::Desk(Do::Open(Desk::Tell(About::Note(k, n))))).is_some(), !own); assert_eq!(spot(&a, Act::Desk(Do::Delete(About::Note(k, n)))).is_some(), own || a.house.posts[k].by == "me"); a.act(Act::Shut); assert!(a.open_post().is_some(), "back where it was asked"); a.act(Act::Shut); }
        }
        for i in a.ring() { a.act(Act::Story(i)); shell(&mut a); rest(&mut a); let k = a.showing().expect("a story"); assert!(spot(&a, tell(About::Story(k))).is_some(), "the story of {i} at {w}"); a.act(Act::Shut); }
        // whoever made it: on their page, going past, and on the card about them
        let i = who(&a, "kittie"); a.act(Act::Who(i)); rest(&mut a); assert!(spot(&a, tell(About::Room(i))).is_some(), "the card at {w}"); a.act(Act::Leave); a.act(Act::Tab(Place::Swipe)); shell(&mut a); rest(&mut a); let i = a.cur(); assert!(spot(&a, tell(About::Room(i))).is_some(), "swiping at {w}"); a.enter("kittie"); rest(&mut a); let i = who(&a, "kittie"); assert!(spot(&a, tell(About::Room(i))).is_some(), "their page at {w}");
    } }
}
#[test] fn your_own_post_goes_when_you_say_so() {
    let mut a = inside(); a.house.posts.push(Post { id: "01b-0000000000000000000000000000-mine".into(), by: "01a-me".into(), text: "oops".into(), when: MS + 5, ..Post::default() }); a.frame(); a.asks(); let k = a.house.posts.len() - 1; press(&mut a, tell(About::Post(k))); assert!(spot(&a, Act::Desk(Do::Open(Desk::Block(0)))).is_none(), "nobody blocks themselves");
    press(&mut a, Act::Desk(Do::Open(Desk::Sure(Last::Delete(About::Post(k)))))); assert!(a.house.posts.iter().any(|p| p.text == "oops"), "it is asked first"); let c = calls(&press(&mut a, Act::Desk(Do::Send))); assert!(c.iter().any(|c| c.1 == "DELETE" && c.2 == "/api/posts/01b-0000000000000000000000000000-mine"), "{c:?}"); assert!(!a.house.posts.iter().any(|p| p.text == "oops") && a.over.is_none());
    // somebody else's post is not yours to take away
    let mut a = mac(); let k = a.house.posts.iter().position(|p| p.by == "kittie").expect("a post"); press(&mut a, tell(About::Post(k))); assert!(spot(&a, Act::Desk(Do::Open(Desk::Sure(Last::Delete(About::Post(k)))))).is_none());
}
#[test] fn nothing_anybody_posted_is_left_out_of_the_feed() {
    let mut h = sample(); let base = MS - 3_600_000; for (n, (text, photos)) in [("สองคำ", 0), ("", 1), ("", 1), ("มีรูปด้วย", 1), ("", 5), ("ยาวหน่อย ".repeat(40).as_str(), 0)].into_iter().enumerate() { h.posts.push(Post { id: format!("n{n}"), by: "luna".into(), text: text.into(), photos: (0..photos).map(|k| format!("x{n}-{k}")).collect(), when: base + n as i64 * 60_000, ..Post::default() }); }
    for (w, hh) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = open(h.clone(), w, hh); let mine: Vec<usize> = (0..a.house.posts.len()).filter(|k| { let by = a.house.posts[*k].by.clone(); a.mine(&by) }).collect(); let mut seen = HashSet::new();
        for _ in 0..900 { for h in &a.hits { if let Act::Post(k) = h.act { seen.insert(k); } } let was = a.rolled(Pane::Feed); a.slide(Pane::Feed, [0.0, -80.0]); a.frame(); if a.rolled(Pane::Feed) == was { break; } }
        for k in mine { assert!(seen.contains(&k), "{:?} is nowhere at {w}", a.house.posts[k].text); }
        assert_eq!(a.feed_stops().iter().map(|s| s.1).sum::<usize>(), a.house.posts.iter().filter(|p| a.mine(&p.by)).count());
    }
}
#[test] fn photos_put_up_together_fill_their_place_and_never_lie_on_each_other() {
    for full in [false, true] { for w in [340.0, 668.0] { for r in [&[0.4][..], &[3.0], &[1.0, 1.0], &[0.7, 1.9], &[0.7, 1.0, 1.5], &[1.8, 0.7, 1.0], &[1.0; 7]] { let ([aw, ah], v) = hang::lay(r, w, 470.0, full); assert_eq!(v.len(), r.len().min(3)); assert!(aw <= w && ah <= 470.0 && (!full || aw == w), "{r:?}: {aw}x{ah}");
        for (n, a) in v.iter().enumerate() { assert!(a[0] >= 0.0 && a[1] >= 0.0 && a[2] > 40.0 && a[3] > 40.0 && a[0] + a[2] <= aw + 0.01 && a[1] + a[3] <= ah + 0.01, "{r:?} {a:?}"); for b in &v[n + 1..] { assert!(a[0] + a[2] <= b[0] || b[0] + b[2] <= a[0] || a[1] + a[3] <= b[1] || b[1] + b[3] <= a[1], "{r:?} {a:?} {b:?}"); } } } } }
}
#[test] fn what_the_top_asks_you_can_be_read_whole_on_a_phone() {
    for lang in ["th", "en"] { for w in [320.0, 390.0] { let mut a = open(sample(), w, 700.0); a.manner(lang, true); a.frame(); let t = a.tr("วันนี้มีรูปอะไรมาอวด"); let (_, room) = a.measure(); let long = a.kit().ty.measure(t, None, Look { size: 15.0, ..Look::default() }).0; assert!(long <= room - 110.0, "{t} is {long} wide at {w}"); } }
}
// ---- the first evening
/// Signed in for the first time, in the year everybody starts in, on the second of three places if `who` says who else there is.
fn first(w: f32, h: f32, lang: &str, dark: bool, who: &[Bond]) -> App {
    let mut a = inside(); a.house.posts.clear(); a.house.stories.clear(); a.house.groups.clear(); a.house.rooms.truncate(1 + who.len()); for (i, b) in who.iter().enumerate() { a.house.rooms[i + 1].bond = *b; a.house.rooms[i + 1].why = "x".into(); a.house.rooms[i + 1].fresh = 0; }
    a.act(Act::Dress); a.act(Act::Era(nth("2007"))); a.act(Act::Done); a.manner(lang, dark); a.resize(w, h, 1.0, [0.0; 2]); a.act(Act::Tab(Place::Feed)); shell(&mut a); rest(&mut a); a.asks(); a
}
fn has(a: &mut App, pane: Pane, act: Act) -> bool { for _ in 0..40 { if spot(a, act).is_some() { return true; } a.slide(pane, [0.0, -60.0]); a.frame(); } false }
#[test] fn nobody_new_comes_to_an_empty_place() {
    for (w, h) in [(1470.0, 849.0), (1100.0, 800.0), (390.0, 844.0), (320.0, 568.0)] { for (lang, dark) in [("th", true), ("en", false)] { for (place, pane) in [(Place::Feed, Pane::Feed), (Place::Swipe, Pane::Page), (Place::People, Pane::People)] {
        let mut a = first(w, h, lang, dark, &[]); assert!(a.nobody()); if place != Place::Feed { press(&mut a, Act::Tab(place)); } let what = format!("{place:?} at {w}x{h} {lang}");
        // (a phone's card about nobody has room for a row of them: the ones to begin with come first)
        let small = place == Place::Swipe && w < 760.0; let one = if small { "2023" } else { "2014" };
        for k in (0..era::ERAS.len()).filter(|k| *k != nth("2007") && (!small || era::ERAS[*k].0 > "2020")) { assert!(has(&mut a, pane, Act::Year(k)), "year {k} on {what}"); a.rolls.remove(&pane); a.frame(); } assert!(!a.hits.iter().any(|h| h.act == Act::Year(nth("2007"))), "the one you wear is not offered: {what}");
        assert!(has(&mut a, pane, Act::Desk(Do::Pass(0))), "sending your page: {what}"); let p = spot(&a, Act::Desk(Do::Pass(0))).expect("there"); let asks = tap(&mut a, p[0], p[1]); assert!(asks.iter().any(|x| matches!(x, Ask::Share { url, .. } if url.ends_with("/@me/hi"))), "{asks:?}");
        // one press and it is on, with the rest of it at hand
        a.rolls.remove(&pane); a.frame(); assert!(has(&mut a, pane, Act::Year(nth(one))), "{what}"); let p = spot(&a, Act::Year(nth(one))).expect("there"); tap(&mut a, p[0], p[1]); assert_eq!((a.place, a.house.rooms[0].era.as_ref().map(|e| e.id.as_str()), a.dress.to), (Place::Page(0), Some(one), 1.0), "{what}");
    } } }
}
#[test] fn the_first_person_there_is_comes_before_the_years() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] { for bond in [Bond::None, Bond::Friend] {
        let mut a = first(w, h, "th", true, &[bond]); assert!(!a.nobody()); let y = |a: &App, act: Act| a.hits.iter().filter(|h| h.act == act).map(|h| h.c[1]).fold(f32::INFINITY, f32::min); let (them, year) = (y(&a, Act::Card(1)), y(&a, Act::Year(0))); assert!(them < year, "{bond:?} at {w}: {them} {year}");
        press(&mut a, Act::Tab(Place::Swipe)); assert_eq!(a.cur(), 1); assert!(!a.hits.iter().any(|h| matches!(h.act, Act::Year(_)))); press(&mut a, Act::Tab(Place::People)); let (them, year) = (y(&a, Act::Card(1)), y(&a, Act::Year(0))); assert!(them.is_finite() && them < year, "{bond:?} at {w}: {them} {year}"); if w > 500.0 || bond == Bond::Friend { assert_eq!(year.is_finite(), bond == Bond::None, "how the first friend comes, for as long as there is none"); } assert_eq!(has(&mut a, Pane::People, Act::Desk(Do::Pass(0))), bond == Bond::None, "{bond:?} at {w}");
    } }
}
#[test] fn while_you_are_alone_something_still_moves_and_only_one_thing() {
    let mut a = first(390.0, 844.0, "th", true, &[]); a.boards(); let mut seen = HashSet::new(); for _ in 0..30 { a.tick(1.0 / 60.0); a.frame(); let b = a.boards(); assert!(b.len() <= 1); } assert_eq!(a.near.main, Some(0), "your own page first"); for _ in 0..12 { a.slide(Pane::Feed, [0.0, -60.0]); a.frame(); seen.extend(a.near.main); } assert!(seen.iter().any(|i| *i >= era::TRIED), "then the year in front of you: {seen:?}");
    // with a mouse, the year that is pointed at
    let mut a = first(1470.0, 849.0, "th", true, &[]); a.boards(); let first = nth("2022"); let p = spot(&a, Act::Year(first)).expect("the first of them"); a.points(p[0], p[1]); for _ in 0..5 { a.tick(1.0 / 60.0); a.frame(); } assert_eq!(a.near.seen.as_ref().map(|s| s.0), Some(era::TRIED + first)); assert!(a.boards().iter().all(|b| b.0 == card::LIVE)); assert!(a.near.who.is_none(), "you are not somebody to get to know");
}
// ---- the card
#[test] fn resting_on_somebody_opens_their_card_and_going_away_closes_it() {
    let mut a = mac(); let i = who(&a, "luna"); let p = spot(&a, Act::Who(i)).expect("somebody in a list"); point(&mut a, p, 0.15); assert_eq!(a.near.who, None, "not by going past"); point(&mut a, p, 0.6); assert_eq!(a.near.who, Some(i)); assert!(!a.near.held);
    let r = a.near.at; assert!(r[0] >= 0.0 && r[1] >= a.top && r[0] + r[2] <= a.w && r[1] + r[3] <= a.top + a.h, "{r:?}"); point(&mut a, [r[0] + r[2] / 2.0, r[1] + r[3] - 90.0], 1.0); assert_eq!(a.near.who, Some(i), "it stays while it is used"); point(&mut a, [440.0, 48.0], 0.8); assert_eq!(a.near.who, None);
    // a finger rests on nothing
    let mut a = phone(); for _ in 0..200 { a.tick(1.0 / 60.0); a.frame(); } assert_eq!(a.near.who, None);
}
#[test] fn a_pressed_card_stays_and_leads_everywhere_in_one_press() {
    for (w, h) in [(1470.0, 849.0), (1100.0, 800.0), (390.0, 844.0), (320.0, 568.0)] { for id in ["kittie", "earn", "raven", "bam"] {
        let mut a = open(sample(), w, h); let i = who(&a, id); a.act(Act::Who(i)); rest(&mut a); assert!(a.near.held); let r = a.near.at; assert!(r[0] >= 0.0 && r[1] >= 0.0 && r[0] + r[2] <= w && r[1] + r[3] <= h + 0.5, "{id} at {w}x{h}: {r:?}"); let bond = a.bonding(i).2; for act in [Act::Card(i), tell(About::Room(i)), bond] { assert!(spot(&a, act).is_some(), "{act:?} for {id} at {w}x{h}"); }
        tap(&mut a, r[0] + 2.0, r[1] - 6.0); assert_eq!((a.near.who, a.place), (None, Place::Feed), "a press beside it only closes it"); a.act(Act::Who(i)); rest(&mut a); a.key("escape"); assert_eq!(a.near.who, None); a.act(Act::Who(i)); rest(&mut a);
        // how you stand with them changes on the card, everything else is done with it
        let stays = matches!(bond, Act::Add(_)); let p = spot(&a, bond).expect("it"); tap(&mut a, p[0], p[1]); assert_eq!(a.near.who.is_some(), stays); a.act(Act::Leave); a.act(Act::Who(i)); rest(&mut a); let p = spot(&a, Act::Card(i)).expect("the page"); a.down(p[0], p[1]); a.up(); a.frame(); assert_eq!(a.place, Place::Page(i)); assert_eq!(a.cover.x > 0.5, a.wide(), "it grows out of the card where there is room; on a phone it comes from the right"); rest(&mut a); assert_eq!(a.cover.x, 0.0);
    } }
}
#[test] fn on_a_phone_the_card_is_pulled_down_to_close_it() { let mut a = phone(); let i = who(&a, "kittie"); a.act(Act::Who(i)); rest(&mut a); let r = a.near.at; let c = [r[0] + r[2] / 2.0, r[1] + 20.0]; drag(&mut a, c, [c[0], c[1] + 30.0]); assert_eq!(a.near.who, Some(i), "a little is nothing"); assert_eq!(a.near.at, r); drag(&mut a, c, [c[0], c[1] + 200.0]); assert_eq!(a.near.who, None); }
#[test] fn one_page_is_alive_and_all_others_stand_still() {
    let mut a = mac(); assert_eq!(alive(&mut a), 0); let i = who(&a, "raven"); a.act(Act::Who(i)); a.tick(0.01); a.frame(); assert_eq!(alive(&mut a), 1); let mut n = 0; for _ in 0..60 { a.tick(1.0 / 60.0); a.frame(); let b = a.boards(); assert!(b.len() <= 1 && b.iter().all(|b| b.0 == card::LIVE)); n += b.len(); } assert!((5..=21).contains(&n), "her candles burn, no faster than they need to: {n}"); a.act(Act::Leave); rest(&mut a); a.boards(); for _ in 0..60 { a.tick(1.0 / 60.0); a.frame(); assert_eq!(alive(&mut a), 0); }
    // a page with nothing on it that moves is painted once
    let k = who(&a, "luna"); a.act(Act::Who(k)); a.frame(); a.boards(); let mut n = 0; for _ in 0..60 { a.tick(1.0 / 60.0); a.frame(); n += alive(&mut a); } assert!(n <= 1, "{n}"); a.act(Act::Leave);
    // among your friends it is the one that is pointed at
    a.act(Act::Tab(Place::People)); shell(&mut a); rest(&mut a); assert_eq!(alive(&mut a), 0); for _ in 0..8 { a.slide(Pane::People, [0.0, -200.0]); a.frame(); if spot(&a, Act::Card(i)).is_some_and(|p| p[1] < a.top + a.h * 0.7) { break; } } let p = spot(&a, Act::Card(i)).expect("her page"); a.points(p[0], p[1]); let mut n = 0; for _ in 0..60 { a.tick(1.0 / 60.0); a.frame(); n += alive(&mut a); } assert!(n > 4, "{n}"); a.points(2.0, a.top + 2.0); rest(&mut a); a.boards(); for _ in 0..30 { a.tick(1.0 / 60.0); a.frame(); assert_eq!(alive(&mut a), 0); }
}
#[test] fn a_card_never_looks_at_an_empty_part_of_the_page() {
    for id in ["raven", "bam", "luna", "kittie", "yuki", "earn"] { let mut a = mac(); let i = who(&a, id); a.act(Act::Who(i)); let mut seen = HashSet::new(); for _ in 0..1500 { a.tick(1.0 / 60.0); a.frame(); if a.near.t < 1.0 { continue; } let u = a.covers.iter().find(|c| c.0 == i).expect("a window").2; let (l, r) = (u[0] * 1440.0, (u[0] + u[2]) * 1440.0); seen.insert(l as i32); let s = a.near.span; assert!(l > -0.5 && r < 1440.5, "{id}: {l} {r}"); assert!(l > s[0] - 26.0 && r < s[1] + 26.0 || s[1] - s[0] < r - l, "{id}: {l} {r}, there is something from {s:?}"); } assert!(seen.len() > 20, "{id}: it wanders"); }
}
#[test] fn a_picture_that_comes_late_is_put_on_the_card() {
    let mut a = mac(); let i = who(&a, "bam"); a.act(Act::Who(i)); a.tick(0.01); a.frame(); let b = a.boards(); let pic = b[0].2.items.iter().map(|t| t.pic).find(|p| matches!(p, Pic::Photo(_))).expect("a photo on his page"); a.stand = Some(0.0); a.frame(); a.boards(); a.frame(); assert_eq!(alive(&mut a), 0, "nothing moves"); a.got(pic, 100.0, 80.0); a.frame(); assert_eq!(alive(&mut a), 1);
}
#[test] fn a_card_of_somebody_without_a_year_runs_their_film_and_no_other() {
    let mut h = sample(); let i = 1 + h.rooms.iter().skip(1).position(|r| r.id == "kittie").expect("her"); h.rooms[i].era = None; for quiet in [0, 2] { let mut a = open(h.clone(), 1470.0, 849.0); a.act(Act::Quiet(quiet)); a.act(Act::Shut); a.act(Act::Who(i)); rest(&mut a); let w = a.world(i); assert_eq!(a.films(), vec![w]); let v = a.frame(); let s = v.iter().find(|s| s.film == w as u32).expect("the film"); let (c, r) = (s.cut.expect("only in the window"), a.near.at); assert!(c[0] >= r[0] && c[1] >= r[1] && c[2] <= r[0] + r[2] && c[3] <= r[1] + r[3]); assert!(v.last().is_some_and(|s| s.film == DARK), "their sticker lies over it"); a.act(Act::Leave); rest(&mut a); assert!(a.films().is_empty()); }
}
#[test] fn nobody_is_shown_twice_on_one_window() {
    // the feed shows whom you could meet; the side does not name them again
    for (w, h) in [(1470.0, 849.0), (1100.0, 800.0), (390.0, 844.0)] { let mut a = first(w, h, "th", true, &[Bond::None, Bond::None]); a.frame(); assert!(a.feed_has_more()); let mut n: HashMap<usize, usize> = HashMap::new(); for h in &a.hits { if let Act::Who(i) | Act::Card(i) = h.act && i != 0 { *n.entry(i).or_default() += 1; } } assert!(n.len() == 2 && n.values().all(|k| *k == 1), "{w}: {n:?}"); }
    let mut a = mac(); a.frame(); assert!(!a.feed_has_more()); assert!(a.hits.iter().any(|h| matches!(h.act, Act::Add(_))), "beside a feed with something in it they are named");
}
#[test] fn those_you_asked_stand_among_your_friends() {
    for (w, h) in [(1470.0, 849.0), (1100.0, 800.0), (390.0, 844.0)] { for (lang, there, take) in [("th", "ส่งคำขอแล้ว", "ยกเลิกคำขอ"), ("en", "Requested", "Cancel request")] {
        // the first evening, and one request sent: that person first, then the years
        let mut a = first(w, h, lang, true, &[Bond::Asked]); a.house.rooms[1].why.clear(); press(&mut a, Act::Tab(Place::People)); a.frame(); assert!(a.nobody()); let y = |a: &App, act: Act| a.hits.iter().filter(|h| h.act == act).map(|h| h.c[1]).fold(f32::INFINITY, f32::min); assert!(y(&a, Act::Card(1)) < y(&a, Act::Year(0)), "{w}");
        let v = a.spoken(); let there = if w < 500.0 { a.tr("รอเขารับเป็นเพื่อน") } else { there }; for t in [there, take] { assert!(v.iter().any(|s| s.words.contains(t)), "{t} at {w}: {v:#?}"); } let asks = press(&mut a, Act::Refuse(1)); assert_eq!(a.house.rooms[1].bond, Bond::None); assert!(calls(&asks).iter().any(|c| c.1 == "DELETE" && c.2.starts_with("/api/relationships/"))); a.frame(); assert!(spot(&a, Act::Card(1)).is_none());
        // somebody you may like whom you asked stays where they are, and is there once
        let mut a = first(w, h, lang, true, &[Bond::Asked, Bond::Friend]); press(&mut a, Act::Tab(Place::People)); a.frame(); assert_eq!(a.hits.iter().filter(|h| h.act == Act::Card(1)).count(), 1, "{w}");
    } }
}
#[test] fn whoever_is_new_is_never_sent_where_nobody_is() {
    for (w, h) in [(1470.0, 849.0), (900.0, 600.0), (390.0, 844.0), (320.0, 568.0)] {
        let share = Act::Desk(Do::Pass(0)); let edge = |a: &App, act: Act, up: f32| a.hits.iter().filter(|h| h.act == act).map(|h| h.c[1] + h.half[1] * up).collect::<Vec<f32>>();
        // home: the way to other people's pages is the one in the bar, which says nothing about finding anybody
        let mut a = first(w, h, "th", true, &[]); a.frame(); assert_eq!(a.hits.iter().filter(|h| h.act == Act::Tab(Place::Swipe)).count(), 1, "{w}"); assert!(has(&mut a, Pane::Feed, share));
        for k in 0..5 { for y in edge(&a, Act::Year(k), -1.0) { assert!(edge(&a, share, 1.0)[0] + 20.0 < y, "at {w} the years stand under it"); } }
        // there: it says so, and both things it offers work
        press(&mut a, Act::Tab(Place::Swipe)); assert!(a.spoken().iter().any(|s| s.words.contains("ตอนนี้มีแค่คุณ"))); assert!(spot(&a, share).is_some()); press(&mut a, Act::Seek); assert_eq!((a.place, a.live), (Place::People, "find"));
    }
}
#[test] fn who_somebody_is_leaves_most_of_their_page_to_be_seen() {
    for (w, h) in [(1470.0, 849.0), (1100.0, 800.0), (900.0, 600.0), (1300.0, 600.0), (760.0, 640.0), (390.0, 844.0)] { for alone in [false, true] {
        let mut a = if alone { first(w, h, "th", true, &[]) } else { open(sample(), w, h) }; press(&mut a, Act::Tab(Place::Swipe)); a.frame(); let c = a.clear(); let left = c.right * (c.foot - c.top) / (a.w * a.view()[1]); assert!(left > if w < 500.0 { if alone { 0.5 } else { 0.7 } } else { 0.55 }, "{left} of the window is the page's at {w}x{h}, alone {alone}");
        if !alone && w > 500.0 { let at = a.cur(); press(&mut a, Act::Turn(1)); assert_ne!(a.cur(), at, "the next one is a press away at {w}"); }
    } }
}
#[test] fn why_somebody_is_shown_is_said_in_the_language_of_the_app() {
    let thai = |t: &str| t.chars().any(|c| ('\u{e01}'..='\u{e5b}').contains(&c)); let mut a = mac(); let v: Vec<usize> = (1..a.house.rooms.len()).filter(|i| !a.house.rooms[*i].why.is_empty()).collect(); assert!(v.len() > 4); assert!(v.iter().all(|i| thai(&a.reason(*i))));
    a.manner("en", true); for i in &v { assert!(!thai(&a.reason(*i)), "{}", a.reason(*i)); } assert_eq!(a.reason(who(&a, "bam")), "Friend of Raven"); for (n, t) in [(1, "1 friend in common"), (12, "12 friends in common")] { a.house.rooms[v[0]].why = swipe::WHY[1].replace("{}", &n.to_string()); assert_eq!(a.reason(v[0]), t); }
    a.house.rooms[v[0]].why = "something else".into(); assert_eq!(a.reason(v[0]), "something else");
}
#[test] fn everything_here_has_a_name_to_be_heard_by() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] { for alone in [false, true] { for (n, act) in [Act::Tab(Place::Feed), Act::Tab(Place::Swipe), Act::Tab(Place::People), Act::Who(1), Act::Post(0), Act::Story(1)].into_iter().enumerate() {
        if if alone { n > 2 } else { n == 1 } { continue; } /* what is written on an old page is the page's */ let mut a = if alone { first(w, h, "th", true, &[]) } else { open(sample(), w, h) }; if a.place != Place::Feed || n > 0 { a.act(act); } shell(&mut a); rest(&mut a); for (pane, by) in [(Pane::Feed, 0.0), (Pane::Feed, -37.0), (Pane::Feed, -61.0), (Pane::People, -45.0), (Pane::People, -23.0)] { a.slide(pane, [0.0, by]); a.frame(); let v = a.spoken(); assert!(v.len() > 3); for s in &v { assert!(!s.words.trim().is_empty() && s.words != "ปุ่ม" || s.kind == "field", "{act:?} at {w}, alone {alone}: {s:?}"); } }
    } } }
}

/// Every file the years were made with that has nobody in it. Whoever adds one looks at it first.
const NOBODY: &[&str] = &["a_bed.jpg", "a_bubble.png", "a_clock.png", "a_drops.png", "a_frost.jpg", "a_globe.png", "a_reef.png", "m_tile_note.png", "m_tile_say.png", "tw_sparkle.png", "tw_sparkle_pink.png", "v_links.png", "a_leaf.jpg", "a_play.png", "a_sheen.png", "a_tank.jpg", "a_top.jpg", "bow.png", "burn.png", "candle.png", "candles.jpg", "cd.png", "cells.jpg", "cells2.png", "chrome.jpg", "club.jpg", "crystal.jpg", "firebar.png", "flip.png", "fly1.png", "gargoyle.png", "gem.png", "iron.jpg", "lace.png", "lace2.png", "lace98.png", "lacedown.png", "laceleft.png", "laceright.png", "lamp.jpg", "leopard.jpg", "leopard2.jpg", "m_add.png", "m_book.png", "m_next.png", "m_note.png", "m_pass.png", "m_pause.png", "m_pen.png", "m_people.png", "m_pics.png", "m_play.png", "m_plus.png", "m_say.png", "m_shake.png", "moon.png", "parfait.jpg", "parfait.png", "pool.jpg", "rose.png", "rose98.png", "rosebullet.png", "roses.png", "salem.png", "satin.jpg", "silver.jpg", "sky16.jpg", "stars.png", "t_closet.jpg", "t_pine.jpg", "t_rain.png", "t_sky.jpg", "t_tapes.jpg", "tapes.png", "v_chain.png", "v_chain2.png", "v_dark.png", "v_heart.png", "v_keys.png", "v_keys2.png", "v_led.jpg", "v_led2.jpg", "v_lock.png", "v_play.png", "v_rain.jpg", "v_remote.png", "v_remote2.png", "v_room.jpg", "v_share.png", "v_talk.png", "v_tube.png", "velvet.jpg", "wave16.png", "wave16m.png", "wave16mo.png", "wave16o.png", "zebra.png", "zebra2.png", "shade16.png"];
/// The pictures the years were made with that are in these scenes.
fn stock(a: &App, s: &[Scene]) -> Vec<String> { s.iter().flat_map(|s| &s.items).filter_map(|t| if let Pic::Photo(k) = t.pic { a.photos.get(k as usize)?.strip_prefix("era/").map(String::from) } else { None }).collect() }
fn clean(a: &App, s: &[Scene], at: &str) { for f in stock(a, s) { assert!(NOBODY.contains(&f.as_str()), "{at}: {f} is a photo of somebody"); } }
/// Everybody in the house exists and wears year `y`. They have nothing of their own, or a face, or a photo they posted.
fn all_real(y: &str, with: &str) -> App {
    let mut a = inside(); a.house.posts.clear(); a.house.stories.clear();
    for i in 0..a.house.rooms.len() { let r = &mut a.house.rooms[i]; r.era = Some(Wear { id: y.into(), ..Wear::default() }); if with == "a face" { r.face = "/media/me.jpg".into(); } let by = r.id.clone(); a.house.posts.push(Post { id: format!("p{i}"), by, when: MS - 60_000, text: "ฝนตก".into(), photos: if with == "a post" { vec!["/media/rain.jpg".into()] } else { vec![] }, ..Post::default() }); }
    a.web.rev += 1; a
}
#[test] fn nobody_real_is_shown_as_somebody_else() {
    for (y, _) in eras() { for with in ["nothing", "a face", "a post"] {
        let mut a = all_real(y, with); let v = who(&a, "01a-vex"); let at = |w: &str| format!("{y}, {with}, {w}");
        for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] { a.resize(w, h, 1.0, [0.0; 2]);
            for p in [Place::Feed, Place::Swipe, Place::Chats, Place::People] { a.act(Act::Tab(p)); rest(&mut a); let s = a.frame(); clean(&a, &s, &at(&format!("{p:?}"))); }
            a.act(Act::Tab(Place::Chats)); a.act(Act::Open(To::One(v))); rest(&mut a); let s = a.frame(); clean(&a, &s, &at("a chat"));
            a.act(Act::Tab(Place::Feed)); for i in 0..a.house.rooms.len() { a.act(Act::Who(i)); rest(&mut a); let s = a.frame(); clean(&a, &s, &at("a card")); a.act(Act::Leave); rest(&mut a); }
        }
        // each piece by itself, small and large
        for i in 0..a.house.rooms.len() { for r in [[0.0, 0.0, 306.0, 128.0], [0.0, 0.0, 1200.0, 520.0], [0.0, 0.0, 380.0, 700.0]] {
            let items = a.pen(|a, pen| { let s = a.suit(i); a.ground(pen, &s, r); a.weave(pen, &s, r, r, 1.0, 0.0); a.charm(pen, &s, r); a.tab(pen, &s, r); a.mount(pen, &s, r, [58.0, 16.0, 16.0], 1.0); a.trim(pen, &s, r); a.wall(pen, &s, r); a.panel(pen, &s, r); a.frame_of(pen, &s, r); a.head_of(pen, &s, r); a.foot_of(pen, &s, r, r); a.stamp(pen, &s, [60.0, 60.0], 46.0, 0.0); a.bubble(pen, &s, [0.0, 0.0, 200.0, 40.0], true, true, true); a.lettered(pen, &s, "Vex", [0.0, 0.0, 200.0], 30.0); });
            clean(&a, &[Scene { film: DARK, at: [0.0; 2], size: [1200.0, 700.0], grade: [1.0; 4], focus: 0.5, cut: None, items }], &at("a piece"));
        } }
    } }
    // what somebody hung themselves is theirs, and the sample's people keep what is theirs
    let mut a = inside(); let v = who(&a, "01a-vex"); a.house.rooms[v].era = Some(Wear { id: "2007".into(), photos: [("big".to_string(), "/media/us.jpg".to_string())].into(), ..Wear::default() }); let s = a.suit(v); let p = a.hung(&s, &["big"], "era/bffs.jpg"); assert_eq!(p, a.pic("/media/us.jpg"));
    let mut a = mac(); let k = who(&a, "kittie"); let s = a.suit(k); let p = a.hung(&s, &["big"], "era/bffs.jpg"); assert_eq!(p, a.pic("era/bffs.jpg"));
}
#[test] fn nobody_real_is_shown_as_somebody_else_on_their_own_page() {
    for (y, _) in eras() { for with in ["nothing", "a face", "a post"] { let mut a = all_real(y, with); for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] { a.resize(w, h, 1.0, [0.0; 2]); for i in 0..a.house.rooms.len() { let id = a.house.rooms[i].id.clone(); a.enter(&id); a.web.rev += 1; rest(&mut a); let s = a.frame(); clean(&a, &s, &format!("{y}, {with}")); for b in a.boards() { clean(&a, std::slice::from_ref(&b.2), &format!("{y}, {with}, {w}")); } } } } }
}

#[test] fn an_open_card_comes_to_rest() {
    for (who_, size) in [("kittie", (1470.0, 849.0)), ("raven", (1470.0, 849.0)), ("luna", (390.0, 844.0)), ("", (1470.0, 849.0)), ("", (390.0, 844.0))] {
        let mut h = sample(); let i = 1 + h.rooms.iter().skip(1).position(|r| r.id == if who_.is_empty() { "kittie" } else { who_ }).expect("them"); if who_.is_empty() { h.rooms[i].era = None; } let mut a = open(h, size.0, size.1); a.act(Act::Who(i)); rest(&mut a); a.boards();
        // it moves, and shows more of the page than its corner; then nothing on the window changes and nothing asks for another frame
        let first = a.frame(); let mut moved = false; for _ in 0..60 * 4 { a.tick(1.0 / 60.0); moved |= a.frame() != first; } assert!(moved, "{who_}"); for _ in 0..60 * 5 { a.tick(1.0 / 60.0); a.frame(); } a.boards(); a.asks(); let was = a.frame();
        for _ in 0..60 * 3 { assert!(!a.tick(1.0 / 60.0), "{who_} at {size:?} asks for more"); assert_eq!(a.frame(), was, "{who_}"); assert!(a.boards().is_empty(), "{who_}: the page on it is painted"); } assert!(a.films().is_empty()); assert_eq!(a.near.who, Some(i), "it is still open");
        // opened again it moves again
        a.act(Act::Leave); rest(&mut a); a.act(Act::Who(i)); let mut moved = false; for _ in 0..60 * 3 { moved |= a.tick(1.0 / 60.0); } assert!(moved);
    }
}
/// A card about somebody is a window on their page, and where that has their name on it, it is not said again under it. Where it has not, the card says it.
#[test] fn a_card_says_somebodys_name_once() {
    let bare = |t: &str| t.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>(); let mut n = 0;
    for (w, h) in [(1470.0, 849.0), (402.0, 874.0)] { for id in ["kittie", "raven", "luna", "yuki", "earn", "max", "nina"] { let mut a = open(sample(), w, h); let i = who(&a, id); if a.worn(i).is_none() { continue; }
        let under = |a: &mut App| { a.card_up(i, true); rest(a); a.frame(); let [x, y, cw, ch] = a.near.at; let foot = y + if a.wide() { 172.0 } else { 196.0 } + 10.0; let name = bare(&a.name(i)); let v: Vec<String> = a.spoken().into_iter().filter(|s| s.at[0] >= x && s.at[0] < x + cw && s.at[1] > foot && s.at[1] < y + ch).map(|s| s.words).collect(); assert!(v.iter().any(|t| t == "เปิดห้อง" || t.contains("ห้อง")), "{id} {w}: {v:?}"); a.card_away(); v.iter().filter(|t| bare(t) == name).count() };
        if under(&mut a) == 0 { n += 1; }
        // they put it away, or wrote something else there: then it is said
        a.house.rooms[i].era.as_mut().unwrap().moved.insert("headline".into(), warren_page::Moved { off: true, ..Default::default() }); a.stale[i] = true; a.web.rev += 1; assert_eq!(under(&mut a), 1, "{id} {w}: nobody would know whose it is");
    } } assert!(n >= 12, "{n}");
}
