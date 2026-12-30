//! A rest from somebody: what comes by itself does not come, what one goes to is there, it ends, it can be found and taken back. And the
//! three dots, one sheet wherever they stand.
use super::*;
use super::first_screen::{home, long as id, paths};
use super::super::{account::{About, Desk, Do, Last}, over::Over, rest::UNDO, settings::Set};
use crate::data::Rest;

const DAY: i64 = 24 * 3_600_000;
fn dots(a: About) -> Act { Act::Desk(Do::Open(Desk::More(a))) }
fn post_of(a: &App, by: &str) -> usize { a.house.posts.iter().position(|p| p.by == by).unwrap_or_else(|| panic!("no post of {by}")) }
/// Does somebody come up by themselves anywhere?
fn comes(a: &App, i: usize) -> [bool; 4] { let id = &a.house.rooms[i].id; let feed = a.feed_posts().iter().any(|k| &a.house.posts[*k].by == id); [feed, a.ring().contains(&i), a.strangers_and_friends(0).contains(&i), a.strangers().contains(&i)] }
fn said(a: &App) -> String { a.notice.as_ref().map_or(String::new(), |n| n.0.clone()) }
fn hover(a: &mut App, secs: f32) { for _ in 0..(secs * 60.0) as usize { a.tick(1.0 / 60.0); } a.frame(); }

#[test] fn whoever_you_rest_from_does_not_come_up_but_is_where_you_go() {
    for (w, h) in [(1470.0, 849.0), (402.0, 874.0), (320.0, 568.0)] { let mut a = open(sample(), w, h); a.clock(MS, 420); rest(&mut a); let i = who(&a, "kittie"); let had = comes(&a, i); assert!(had[0] && had[1] && had[2], "{had:?}");
        // from the dots on one of their posts, for a day
        a.act(dots(About::Post(post_of(&a, "kittie")))); rest(&mut a); press(&mut a, Act::Desk(Do::Open(Desk::Rest(i)))); rest(&mut a); assert!(a.spoken().iter().any(|s| s.words.contains("เขาจะไม่รู้")), "it says what it means"); press(&mut a, Act::Desk(Do::Rest(i, 24))); assert!(a.over.is_none());
        assert_eq!(comes(&a, i), [false; 4]); let r = a.house.rests[0].clone(); assert!(r.who == "kittie" && (a.now() + DAY - r.until).abs() < 5_000); assert!(said(&a).contains(&a.name(i)) && said(&a).contains("ถึงพรุ่งนี้"), "{}", said(&a));
        // where you go to they are: their page with their posts, the opened post, the chat, your friends
        assert!(a.talks().contains(&To::One(i))); a.act(Act::Tab(Place::People)); rest(&mut a); let n = a.name(i); assert!(a.spoken().iter().any(|s| s.words.contains(&n)), "among your friends"); a.act(Act::Visit(i)); rest(&mut a); assert_eq!(a.place, Place::Page(i)); assert!(!a.posts_of(i).is_empty()); assert!(!a.stories_of(i).is_empty()); a.act(Act::Story(i)); rest(&mut a); assert!(a.showing().is_some_and(|k| a.house.stories[k].by == "kittie"), "going to look at a story is going there"); a.act(Act::Shut); a.act(Act::Tab(Place::Feed)); rest(&mut a);
        // the dots say how long it still is, and end it
        a.act(dots(About::Room(i))); rest(&mut a); assert!(spot(&a, Act::Desk(Do::Open(Desk::Rest(i)))).is_none()); assert!(a.spoken().iter().any(|s| s.words.contains("เลิกพักจาก"))); press(&mut a, Act::Desk(Do::Wake(i))); assert_eq!(comes(&a, i), had); assert!(a.house.rests.is_empty());
    }
}
#[test] fn it_is_taken_back_with_one_press_and_ends_by_itself() {
    let mut a = phone(); a.clock(MS, 420); rest(&mut a); let i = who(&a, "raven"); let had = comes(&a, i); let undo = Act::Desk(Do::Undo);
    a.act(Act::Desk(Do::Rest(i, 168))); hover(&mut a, 1.0); assert!(!comes(&a, i)[0]); press(&mut a, undo); assert_eq!(comes(&a, i), had); assert!(a.notice.is_none());
    // the way back stands there longer than a line that only says something, and goes with it
    a.act(Act::Desk(Do::Rest(i, 168))); hover(&mut a, 5.0); assert!(spot(&a, undo).is_some()); hover(&mut a, UNDO); assert!(spot(&a, undo).is_none() && a.notice.is_none()); assert!(!comes(&a, i)[0]);
    // another line is not a way back for this one
    a.act(Act::Desk(Do::Rest(i, 24))); a.tell("คัดลอกลิงก์แล้ว"); a.frame(); assert!(spot(&a, undo).is_none());
    // a day later they are back, without anybody doing anything
    a.clock(MS + DAY - 60_000, 420); a.tick(0.02); assert!(!comes(&a, i)[0]); a.clock(MS + DAY + 60_000, 420); a.tick(0.02); assert_eq!(comes(&a, i), had); assert!(a.house.rests.is_empty());
    // until it is ended: a year later still
    a.act(Act::Desk(Do::Rest(i, 0))); a.clock(MS + 400 * DAY, 420); a.tick(0.02); assert!(!comes(&a, i)[0]); assert!(!said(&a).contains("ถึง"));
    let kept: House = serde_json::from_str(&a.saved()).expect("reads"); assert_eq!(kept.rests.len(), 1, "it is kept over closing the app");
}
#[test] fn everybody_at_rest_is_in_the_settings() {
    for lang in ["th", "en"] { let mut a = open(sample(), 320.0, 568.0); a.manner(lang, true); a.clock(MS, 420); let (i, j) = (who(&a, "kittie"), who(&a, "raven")); a.act(Act::Desk(Do::Rest(i, 0))); a.act(Act::Desk(Do::Rest(j, 24))); assert_eq!(a.resting(), [j, i], "whoever is back first is first");
        press(&mut a, Act::Card(0)); press(&mut a, Act::Set(Set::List)); rest(&mut a); press(&mut a, Act::Set(Set::Blocked)); rest(&mut a); press(&mut a, Act::Desk(Do::Wake(i))); rest(&mut a); assert_eq!(a.resting(), [j]); assert!(spot(&a, Act::Desk(Do::Wake(j))).is_some()); }
}
#[test] fn a_post_you_hid_stays_where_it_hangs() {
    let mut a = phone(); a.clock(MS, 420); rest(&mut a); let k = post_of(&a, "kittie"); let i = who(&a, "kittie"); a.act(dots(About::Post(k))); rest(&mut a); press(&mut a, Act::Desk(Do::Hide(k, true))); assert!(!a.feed_posts().contains(&k) && a.posts_of(i).contains(&k)); press(&mut a, Act::Desk(Do::Undo)); assert!(a.feed_posts().contains(&k));
    a.act(Act::Desk(Do::Hide(k, true))); a.act(dots(About::Post(k))); rest(&mut a); press(&mut a, Act::Desk(Do::Hide(k, false))); assert!(a.feed_posts().contains(&k));
}

// ---- with the server
/// Signed in, and the server knows of rests.
fn at_home(rests: Value) -> App { let mut a = phone(); a.asks(); a.move_in_as(&id(1)); a.clock(MS, 420); let h = paths(&mut a).into_iter().find(|c| c.1 == "/api/home").expect("asked").0; let mut v = home(); if !rests.is_null() { v["rests"] = rests; } a.answer(h, 200, &v.to_string()); rest(&mut a); a.asks(); a }
fn told(a: &mut App, method: &str, start: &str) -> Vec<(u32, String, String, Value)> { calls(&a.asks()).into_iter().filter(|c| c.1 == method && c.2.starts_with(start)).collect() }

#[test] fn the_server_is_told_and_what_it_says_counts() {
    let mut a = at_home(json!([])); let v = who(&a, &id(2)); let until = MS + DAY; assert!(comes(&a, v)[0]);
    a.act(Act::Desk(Do::Rest(v, 24))); let c = told(&mut a, "PUT", "/api/rests/"); assert_eq!((c.len(), c[0].2.as_str(), &c[0].3), (1, format!("/api/rests/{}", id(2)).as_str(), &json!({ "hours": 24 }))); assert!(!comes(&a, v)[0], "at once, before the answer");
    a.answer(c[0].0, 200, &json!({ "rests": [{ "user": person(&id(2), "Vex"), "until": until, "at": MS }] }).to_string()); assert_eq!(a.house.rests, [Rest { who: id(2), until }]); let c = paths(&mut a); assert!(c.iter().any(|c| c.1.starts_with("/api/feed")) && c.iter().any(|c| c.1 == "/api/notes"), "the feed is asked for again, and what happened, for its number: {c:?}");
    a.act(Act::Desk(Do::Rest(v, 0))); let c = told(&mut a, "PUT", "/api/rests/"); assert_eq!(c[0].3, json!({ "hours": null })); a.answer(c[0].0, 500, "{}"); assert_eq!(a.house.rests, [Rest { who: id(2), until }], "it did not work: as it was"); assert_eq!(said(&a), "ทำไม่สำเร็จ ลองอีกครั้ง");
    a.act(Act::Desk(Do::Wake(v))); let c = told(&mut a, "DELETE", "/api/rests/"); assert!(comes(&a, v)[0]); a.answer(c[0].0, 200, r#"{"rests":[]}"#); assert!(a.house.rests.is_empty());
    // done on another machine
    say(&mut a, "RESTS", json!({ "rests": [{ "user": person(&id(2), "Vex"), "until": null, "at": MS }] })); assert!(!comes(&a, v)[0]); say(&mut a, "RESTS", json!({ "rests": [] })); assert!(comes(&a, v)[0]);
    // one post
    let k = post_of(&a, &id(2)); a.act(Act::Desk(Do::Hide(k, true))); let c = told(&mut a, "PUT", "/api/posts/"); assert_eq!(c[0].2, format!("/api/posts/{}/hide", id(50))); assert!(a.feed_posts().is_empty()); a.answer(c[0].0, 0, ""); assert!(!a.feed_posts().is_empty(), "it did not get there");
}
#[test] fn the_first_screen_says_who_rests_and_going_there_brings_their_stories() {
    let mut a = at_home(json!([{ "user": person(&id(2), "Vex"), "until": null, "at": MS }, { "user": person(&id(7), "Elsewhere"), "until": MS + DAY, "at": MS }])); let v = who(&a, &id(2)); assert!(a.rests(v) && a.rests(who(&a, &id(7)))); assert_eq!(comes(&a, v), [false; 4]);
    a.act(Act::Visit(v)); a.tick(0.02); let c = calls(&a.asks()).into_iter().find(|c| c.2 == format!("/api/users/{}/stories", id(2))).expect("their stories, which did not come by"); let story = json!({ "id": id(60), "userId": id(2), "mediaUrl": "/media/s.jpg", "mediaType": "image", "createdAt": MS - 1000, "expiresAt": MS + DAY });
    a.answer(c.0, 200, &json!({ "stories": [story] }).to_string()); assert_eq!(a.stories_of(v).len(), 1); assert!(!a.ring().contains(&v)); a.act(Act::Story(v)); rest(&mut a); assert!(a.showing().is_some());
}
#[test] fn in_a_crew_their_stories_do_not_come_up_either() {
    use super::super::crews::Do as Crew; let tale = |n: usize, by: &str, name: &str| json!({ "id": id(700 + n), "userId": by, "kind": "image", "media": { "url": format!("/media/{n}.jpg"), "contentType": "image/jpeg", "width": 900, "height": 1600 }, "overlay": { "layers": [] }, "background": null, "createdAt": MS - 60_000 + n as i64, "expiresAt": MS + DAY, "seen": false, "by": person(by, name) });
    let asked = |a: &mut App| { rest(a); let c = calls(&a.asks()); (c.iter().find(|c| c.2 == "/api/crews/cr-1/stories").map(|c| c.0), c.iter().any(|c| c.2 == "/api/crews")) };
    let mut a = at_home(json!([])); a.socket(true); say(&mut a, "READY", json!({ "channels": [], "relationships": [{ "type": "friend", "user": person(&id(2), "Vex") }] })); say(&mut a, "CREW", json!({ "crew": super::crews_by_hand::crew(json!(["post"]), false) })); a.show(Place::Crew(0)); let c = asked(&mut a).0.expect("its stories are asked for"); a.answer(c, 200, &json!({ "stories": [tale(1, &id(2), "Vex"), tale(2, &id(8), "Ann")] }).to_string()); rest(&mut a); a.asks(); assert_eq!((a.tales(0).len(), a.tale_count(0)), (2, [2, 2]));
    // gone from the row, from how many there are, and from what one goes through
    let v = who(&a, &id(2)); a.act(Act::Desk(Do::Rest(v, 24))); rest(&mut a); let all = a.tales(0); assert_eq!((all.len(), a.tale_count(0)), (1, [1, 1])); a.act(Act::Crew(Crew::Tale(0, usize::MAX))); assert_eq!(a.showing(), Some(all[0])); a.act(Act::Step(1)); assert!(a.over.is_none(), "hers is the only one"); a.asks();
    // when it is over they are asked for again: what they put up meanwhile was told to nobody who rested from them
    a.clock(MS + 20_000, 420); say(&mut a, "RESTS", json!({ "rests": [] })); let (c, crews) = asked(&mut a); assert!(c.is_some() && crews, "all of them, and how many");
}
#[test] fn a_server_that_does_not_know_it_is_not_asked() {
    let mut a = at_home(Value::Null); let v = who(&a, &id(2)); for x in [About::Room(v), About::Post(0)] { a.act(dots(x)); rest(&mut a); assert!(spot(&a, Act::Desk(Do::Open(Desk::Rest(v)))).is_none()); assert!(spot(&a, Act::Desk(Do::Hide(0, true))).is_none()); assert!(spot(&a, Act::Desk(Do::Open(Desk::Block(v)))).is_some()); a.act(Act::Shut); }
}

// ---- the dots
#[test] fn the_dots_are_one_sheet_wherever_they_stand() {
    for (w, h) in [(1470.0, 849.0), (402.0, 874.0), (320.0, 568.0), (740.0, 360.0)] { for lang in ["th", "en"] { let mut a = open(sample(), w, h); a.manner(lang, true); a.clock(MS, 420); let i = who(&a, "kittie"); let story = a.house.stories.iter().position(|s| s.by == "kittie").expect("a story"); let (p, n) = a.house.posts.iter().enumerate().find_map(|(p, x)| x.notes.iter().position(|n| n.by != "me").map(|n| (p, n))).expect("a note"); let g = (0..a.house.groups.len()).find(|g| a.house.groups[*g].crew.is_empty()).expect("a group"); let m = a.house.talk(To::One(i)).iter().position(|m| !m.me && !m.note).expect("something said");
        for x in [About::Post(post_of(&a, "kittie")), About::Story(story), About::Note(p, n), About::Said(To::One(i), m), About::Room(i), About::Crowd(g)] { a.act(dots(x)); rest(&mut a); let by = a.whose(x).expect("somebody"); let many = x.many();
            // the same things in the same order: rest, tell, block
            let mut acts: Vec<Act> = a.hits.iter().map(|h| h.act).collect(); for _ in 0..8 { a.slide(Pane::Over, [0.0, -60.0]); a.frame(); acts.extend(a.hits.iter().map(|h| h.act)); } let at = |k: Act| acts.iter().position(|x| *x == k); let (r, t, b) = (at(Act::Desk(Do::Open(Desk::Rest(by)))), at(Act::Desk(Do::Open(Desk::Tell(x)))), at(if let About::Crowd(g) = x { Act::Desk(Do::Open(Desk::Sure(Last::Quit(g)))) } else { Act::Desk(Do::Open(Desk::Block(by))) }));
            assert_eq!(r.is_some(), !many, "{x:?}"); assert!(t.is_some() && b.is_some() && r.unwrap_or(0) < t.unwrap() && t < b, "{x:?} at {w}: {r:?} {t:?} {b:?}");
            // each has a name, and lies in the window
            for hit in &a.hits { if let Act::Desk(d) = hit.act && !matches!(d, Do::Send) { assert!(hit.c[0] - hit.half[0] >= -0.5 && hit.c[0] + hit.half[0] <= w + 0.5); } } let named = a.spoken(); assert!(named.iter().all(|s| !s.words.trim().is_empty())); a.act(Act::Shut); rest(&mut a); } } }
    // what is yours is not anybody to have a rest from
    let mut a = mac(); a.clock(MS, 420); let mut p = a.house.posts[0].clone(); (p.id, p.by) = ("mine".into(), "me".into()); a.house.posts.push(p); let k = post_of(&a, "me"); a.act(dots(About::Post(k))); rest(&mut a); assert!(spot(&a, Act::Desk(Do::Open(Desk::Sure(Last::Delete(About::Post(k)))))).is_some()); assert!(spot(&a, Act::Write(super::super::write::Do::Edit(k))).is_some()); assert!(!a.hits.iter().any(|h| matches!(h.act, Act::Desk(Do::Open(Desk::Rest(_) | Desk::Tell(_) | Desk::Block(_))) | Act::Desk(Do::Hide(..)))));
}
#[test] fn something_is_sent_on_with_one_press_and_once() {
    let mut a = at_home(json!([])); let v = who(&a, &id(2)); let mut p = a.house.posts[0].clone(); (p.id, p.by) = (id(51), id(1)); a.house.posts.push(p); let k = post_of(&a, &id(1)); a.act(dots(About::Post(k))); rest(&mut a); press(&mut a, Act::Desk(Do::Open(Desk::On(About::Post(k))))); rest(&mut a); a.asks();
    let give = Act::Desk(Do::Give(About::Post(k), To::One(v))); press(&mut a, give); let to = To::One(v); let last = a.house.talk(to).last().expect("sent"); assert!(last.me && last.card.as_ref().is_some_and(|c| c.kind == "post" && c.id == id(51))); let n = a.house.talk(to).len(); assert!(matches!(a.over, Some(Over::Desk(Desk::On(_)))), "it stays open for the next one"); assert!(spot(&a, give).is_none()); a.act(give); assert_eq!(a.house.talk(to).len(), n, "once");
    let asks = press(&mut a, Act::Desk(Do::Link(About::Post(k)))); assert!(asks.iter().any(|x| matches!(x, Ask::Copy { text } if text.ends_with(&format!("/u/me/p/{}", id(51))))), "{asks:?}"); assert!(a.over.is_none());
    // a page goes as its address, and nothing goes to whoever it is from
    a.act(Act::Desk(Do::Open(Desk::On(About::Room(0))))); rest(&mut a); a.act(Act::Desk(Do::Give(About::Room(0), to))); assert!(a.house.talk(to).last().expect("sent").text.ends_with("/@me")); a.act(Act::Shut); a.act(Act::Desk(Do::Open(Desk::On(About::Room(v))))); rest(&mut a); assert!(!a.hits.iter().any(|h| matches!(h.act, Act::Desk(Do::Give(..)))));
}
#[test] fn whatever_is_sent_goes_to_somebody_here_first_and_other_apps_are_one_of_the_ways() {
    use super::super::crews::Do as Crew; let link = "https://warren.watsocial.net/crew/AbC123"; let mut a = at_home(json!([])); say(&mut a, "CREW", json!({ "crew": super::crews_by_hand::crew(json!(["post", "invite"]), false) })); rest(&mut a); let v = To::One(who(&a, &id(2))); let ear = a.talk_of(0, 0).expect("its first talk");
    let to = |a: &App| a.hits.iter().filter_map(|h| if let Act::Desk(Do::Give(_, t)) = h.act { Some(t) } else { None }).collect::<HashSet<_>>(); let shared = |asks: &[Ask]| asks.iter().find_map(|x| if let Ask::Share { url, .. } = x { Some(url.clone()) } else { None });
    // the way into a crew: to friends, not into the crew itself
    a.show(Place::Crew(0)); a.den.link = Some((0, link.into())); assert_eq!(shared(&press_act(&mut a, Act::Crew(Crew::Share))), None, "not at once the system's own"); rest(&mut a); assert_eq!(to(&a), HashSet::from([v])); press(&mut a, Act::Desk(Do::Give(About::Crew(0), v))); assert_eq!(a.house.talk(v).last().map(|m| m.text.as_str()), Some(link)); assert_eq!(shared(&press(&mut a, Act::Desk(Do::Share(About::Crew(0))))).as_deref(), Some(link));
    // your page, and somebody else's from what is on it: to friends and crews, and a crew says in which talk
    for (i, act) in [(0, Act::Desk(Do::Pass(0))), (0, Act::Do(super::super::play::Deed::Share))] { a.act(Act::Card(i)); rest(&mut a); assert_eq!(shared(&press_act(&mut a, act)), None); rest(&mut a); assert_eq!(to(&a), HashSet::from([v, ear]), "{act:?}"); let v: Vec<String> = a.spoken().into_iter().map(|s| s.words).collect(); assert!(v.iter().any(|s| s.contains("นกฮูก") && s.contains("คุยเล่น")), "{v:?}"); a.act(Act::Desk(Do::Give(About::Room(0), ear))); assert!(a.house.talk(ear).last().is_some_and(|m| m.me && m.text.ends_with("/@me"))); a.act(Act::Shut); }
    // sent to the last of them, everybody stays where they stood, for the next one
    let rows = |a: &App| { let mut v: Vec<(To, i32)> = a.hits.iter().filter_map(|h| if let Act::Desk(Do::Give(_, t)) = h.act { Some((t, h.c[1] as i32)) } else { None }).collect(); v.sort_by_key(|r| r.1); v.dedup_by_key(|r| r.0); v }; a.act(Act::Desk(Do::Pass(0))); rest(&mut a); let was = rows(&a); assert_eq!(was.len(), 2); let (first, last) = (was[0], was[1]); press(&mut a, Act::Desk(Do::Give(About::Room(0), last.0))); rest(&mut a); let now = rows(&a); assert_eq!(now.iter().map(|r| r.0).collect::<Vec<_>>(), vec![first.0]); assert!((now[0].1 - first.1).abs() <= 1, "{was:?} {now:?}"); a.act(Act::Shut); rest(&mut a);
    // where one may not write nothing is sent; and with nobody here there is only the system's way
    for t in &mut a.house.crews[0].talks { t.mine = false; } a.act(Act::Desk(Do::Pass(0))); rest(&mut a); assert_eq!(to(&a), HashSet::from([v])); a.act(Act::Shut); let To::One(i) = v else { panic!() }; a.house.rooms[i].bond = Bond::None; assert!(shared(&press_act(&mut a, Act::Desk(Do::Pass(0)))).is_some_and(|u| u.ends_with("/@me/hi")), "and then it asks whoever gets it to be friends"); assert!(a.over.is_none());
}
/// Does it, and gives what the app asks for.
fn press_act(a: &mut App, act: Act) -> Vec<Ask> { a.asks(); a.act(act); a.asks() }
#[test] fn how_long_it_is_said_the_way_people_say_it() {
    use crate::{say::Lang::{English, Thai}, when::until}; let t = |ms: i64, l| until(MS + ms, MS, 420, l); let hm = crate::when::hm(MS, 420);
    assert_eq!((t(DAY, Thai), t(DAY, English)), (format!("ถึงพรุ่งนี้ {hm}"), format!("until tomorrow {hm}"))); for d in [7, 30, 365] { let v = t(d * DAY, Thai); assert!(v.starts_with("ถึง ") && !v.contains(':'), "{v}"); } assert!(t(3 * DAY, Thai).starts_with("ถึงวัน")); assert!(t(3 * DAY, English).starts_with("until "));
}
/// Whom one came by, or asked already, is not first again: not the next time either.
#[test] fn who_has_not_been_met_comes_first() {
    let mut a = mac(); let all = a.strangers_and_friends(0); let first = all[0]; assert!(all.len() > 6); a.act(Act::Tab(Place::Swipe)); rest(&mut a); assert_eq!(a.cur(), first); for _ in 0..2 { a.act(Act::Turn(1)); rest(&mut a); } let past = [all[0], all[1], all[2]]; assert_eq!(a.cur(), past[2], "nothing changes its place while one looks");
    let again = |a: &App| { let mut b = App::new(serde_json::from_str(&a.saved()).expect("reads")); b.resize(1470.0, 849.0, 1.0, [0.0; 2]); b.clock(MS, 420); b }; let mut b = again(&a); b.act(Act::Tab(Place::Swipe)); rest(&mut b); assert!(!past.contains(&b.cur()), "somebody else"); let now = b.deck.clone(); assert_eq!(now.len(), all.len(), "and nobody is lost"); let at = |i: &usize| now.iter().position(|k| k == i).unwrap(); let new = now.iter().filter(|i| !past.contains(i) && b.house.rooms[**i].bond != Bond::Asked).map(at).max(); assert!(past.iter().filter(|i| b.house.rooms[**i].bond != Bond::Asked).all(|i| Some(at(i)) > new), "{past:?} {now:?}");
    // a friend who dressed their page since is somebody to see; whom you asked comes last
    let f = *past.iter().find(|i| b.house.rooms[**i].bond == Bond::Friend).expect("a friend"); b.house.rooms[f].fresh = b.now() + 60_000; assert!(b.strangers_and_friends(0).iter().position(|i| *i == f) < Some(3)); let s = *now.iter().find(|i| b.house.rooms[**i].bond == Bond::None).expect("a stranger"); b.house.rooms[s].bond = Bond::Asked; assert_eq!(b.strangers_and_friends(0).last(), Some(&s));
    // back to it a moment later one is where one was
    a.act(Act::Tab(Place::Feed)); rest(&mut a); a.act(Act::Tab(Place::Swipe)); assert_eq!(a.cur(), past[2]);
}
#[test] fn the_next_page_is_laid_out_while_one_looks_at_this_one() {
    let mut a = mac(); a.act(Act::Tab(Place::Swipe)); rest(&mut a); let baked = |a: &mut App| { let n = a.kit().puts.iter().filter(|p| matches!(p, crate::pen::Put::Form { .. })).count(); a.kit().puts.clear(); n };
    // one whose name is of gold, and one with a page of a year
    let all: Vec<usize> = (1..a.house.rooms.len()).filter(|i| a.worn(*i).is_some()).collect(); let (here, next) = (all[0], all[1]); a.house.rooms[next].era = None; a.house.rooms[next].page = serde_json::from_str(r#"{ "world": "snow-city", "things": [{ "id": 1, "kind": "word", "text": "gold", "font": "anton", "of": "gold", "tall": { "x": 195, "y": 300, "w": 260 } }] }"#).expect("a page");
    a.kit().clear(); a.deck = vec![next]; a.go.set(0.0); a.frame(); assert!(baked(&mut a) > 0);
    a.deck = vec![here, next]; a.go.set(0.0); a.kit().clear(); a.ahead = (None, a.time); a.frame(); assert_eq!(baked(&mut a), 0); let doors = a.hits.len(); for _ in 0..60 { a.tick(1.0 / 60.0); a.frame(); } assert_eq!((a.ahead.0, a.hits.len()), (Some(next), doors), "nobody sees it"); assert!(baked(&mut a) > 0);
    // it is painted with what was made for it: nothing is baked while it flies in
    a.act(Act::Turn(1)); let mut n = 0; for _ in 0..240 { a.tick(1.0 / 60.0); a.frame(); n += baked(&mut a); if a.go.x == 1.0 { break; } } assert_eq!((a.cur(), n), (next, 0));
}
/// On the web letters come when somebody needs them. A name with a body waits for its own, and what has them already is not made again when others come.
#[test] fn a_name_is_given_its_body_once_and_in_its_own_letters() {
    let gold = |font: &str| serde_json::from_str::<crate::page::Page>(&format!(r#"{{ "world": "snow-city", "things": [{{ "id": 1, "kind": "word", "text": "gold", "font": "{font}", "of": "gold", "tall": {{ "x": 195, "y": 300, "w": 260 }} }}] }}"#)).expect("a page");
    let mut a = mac(); a.kit().ty.known = Some((' '..='~').collect()); a.kit().ty.add("anton", std::fs::read("../fonts/anton.ttf").expect("it is there")); a.act(Act::Tab(Place::Swipe)); rest(&mut a); let i = a.cur(); a.house.rooms[i].era = None; a.deck = vec![i]; a.go.set(0.0);
    let made = |a: &mut App, frames: usize| { let mut n = 0; for _ in 0..frames { a.kit().puts.clear(); a.tick(1.0 / 60.0); a.frame(); n += a.kit().puts.iter().filter(|p| matches!(p, crate::pen::Put::Form { .. })).count(); } n };
    a.house.rooms[i].page = gold("anton"); assert!(made(&mut a, 2) > 0); a.came(); assert_eq!(made(&mut a, 3), 0, "it has its letters"); a.afresh(); assert!(made(&mut a, 1) > 0);
    // not here yet: its place is kept. If they never come it is made in what there is, and anew when they do
    a.house.rooms[i].page = gold("still-on-its-way"); assert_eq!(made(&mut a, 40), 0); assert!(made(&mut a, 300) > 0); assert_eq!(made(&mut a, 5), 0); a.came(); assert_eq!(made(&mut a, 40), 0); assert!(made(&mut a, 300) > 0);
}
