//! The stories of a crew, by hand and with a pretend server.
use super::*;
use super::super::{account::{self, About}, crews::Do};
use super::{crews_by_hand::{crew, sent, with}, made_things::uploads};

fn tale(n: usize, by: &str, name: &str, seen: bool) -> Value { json!({ "id": long(700 + n as u32), "userId": by, "kind": "image", "media": { "url": format!("/media/u/{by}/{n}.jpg"), "contentType": "image/jpeg", "width": 900, "height": 1600 }, "overlay": { "layers": [] }, "background": null, "createdAt": now_ms() - 3_600_000 + n as i64 * 1000, "expiresAt": now_ms() + 80_000_000, "seen": seen, "by": person(by, name) }) }
fn now_ms() -> i64 { inside().now() }
fn mine(a: &App, c: usize) -> Vec<String> { a.tales(c).into_iter().map(|k| a.house.stories[k].id.clone()).collect() }
/// The crew is opened, and what is up in it came.
fn front(can: Value, list: Vec<Value>) -> App {
    let mut a = with(can, false); a.show(Place::Crew(0)); shell(&mut a); rest(&mut a); let c = calls(&a.asks()); let c = c.iter().find(|c| c.2 == "/api/crews/cr-1/stories").unwrap_or_else(|| panic!("its stories are asked for: {c:?}")).0; a.answer(c, 200, &json!({ "stories": list }).to_string()); rest(&mut a); a.asks(); a
}

#[test] fn the_samples_crew_stories_are_gone_through_as_one() {
    for (w, h) in [(1470.0, 849.0), (900.0, 700.0), (390.0, 844.0), (320.0, 568.0)] {
        let mut a = open(sample(), w, h); a.show(Place::Crew(0)); rest(&mut a); let v = a.tales(0); assert_eq!(v.len(), 5, "{w}"); assert!(spot(&a, Act::Crew(Do::Tale(0, usize::MAX))).is_some(), "{w}: they are at the front");
        press(&mut a, Act::Crew(Do::Tale(0, v[0]))); let mut met = vec![]; while let Some(k) = a.showing() { met.push(k); rest(&mut a); a.act(Act::Step(1)); shell(&mut a); } assert_eq!(met, v, "{w}: everybody's, in the order they came"); assert!(a.over.is_none() && v.iter().all(|k| a.house.stories[*k].seen));
        // and what friends put up is not among them, nor theirs among what friends put up
        assert!(v.iter().all(|k| a.house.stories[*k].apart)); for i in 0..a.house.rooms.len() { assert!(a.stories_of(i).iter().all(|k| !v.contains(k))); }
    }
}
#[test] fn it_begins_at_the_first_new_one_and_a_swipe_goes_to_the_next_person() {
    let mut a = front(json!(["post"]), vec![tale(1, "01a-vex", "Vex", true), tale(2, "01a-ann", "Ann", false), tale(3, "01a-ann", "Ann", false), tale(4, "01a-vex", "Vex", false)]); assert_eq!(a.tale_count(0), [4, 3]); let at = |a: &App| a.house.stories[a.showing().expect("one is open")].id.clone();
    a.act(Act::Crew(Do::Tale(0, usize::MAX))); assert_eq!(at(&a), long(702)); assert!(sent(&mut a).iter().any(|c| c.0 == "POST" && c.1 == format!("/api/stories/{}/view", long(702)))); assert_eq!(a.tale_count(0), [4, 2]);
    a.hop(1); assert_eq!(at(&a), long(704)); a.hop(-1); assert_eq!(at(&a), long(702), "the first of what she put up"); a.step(1); assert_eq!(at(&a), long(703)); a.hop(-1); assert_eq!(at(&a), long(701)); a.hop(-1); assert_eq!(at(&a), long(701)); a.step(-1); assert_eq!(at(&a), long(701));
    // somebody puts one up meanwhile: it is the last one, and nobody loses their place
    a.act(Act::Step(1)); say(&mut a, "CREW_STORY", json!({ "crewId": "cr-1", "story": tale(5, "01a-bo", "Bo", false) })); rest(&mut a); assert_eq!((at(&a), a.tales(0).len()), (long(702), 5));
    // and the one that is open is taken away: the next one stands in its place, and then there is one less
    say(&mut a, "CREW_STORY_GONE", json!({ "crewId": "cr-1", "storyId": long(702) })); rest(&mut a); assert_eq!(at(&a), long(703)); a.step(1); assert_eq!(at(&a), long(704)); a.hop(1); assert_eq!(at(&a), long(705)); a.hop(1); assert!(a.over.is_none());
}
#[test] fn nobody_you_are_having_a_rest_from_comes_by_in_a_crew_either() {
    let list = || vec![tale(1, "01a-vex", "Vex", false), tale(2, "01a-ann", "Ann", false), tale(3, "01a-vex", "Vex", false)]; let mut a = front(json!(["post"]), list()); a.net.rests = true; let v = a.house.find("01a-vex").expect("met");
    // begun at one of theirs that is open: it is put away, and none of theirs is counted
    a.act(Act::Crew(Do::Tale(0, usize::MAX))); rest(&mut a); let k = a.showing().expect("open"); assert_eq!(a.house.stories[k].id, long(701)); press(&mut a, Act::Desk(account::Do::Open(account::Desk::More(About::Story(k))))); a.act(Act::Desk(account::Do::Rest(v, 24))); rest(&mut a); assert!(a.over.is_none()); assert_eq!(mine(&a, 0), [long(702)]); assert_eq!(a.tale_count(0), [1, 1]);
    say(&mut a, "CREW_STORY", json!({ "crewId": "cr-1", "story": tale(4, "01a-vex", "Vex", false) })); rest(&mut a); assert_eq!(mine(&a, 0), [long(702)]);
    // it is over: they are asked for again, and are there
    a.wake("01a-vex"); a.asks(); say(&mut a, "RESTS", json!({ "rests": [] })); a.show(Place::Crew(0)); rest(&mut a); assert_eq!(mine(&a, 0).len(), 4);
}
#[test] fn an_answer_goes_to_the_talk_everybody_sees_and_says_so() {
    let list = || vec![tale(1, "01a-vex", "Vex", false)]; let mut a = front(json!(["post"]), list()); let to = a.where_is("0190cccc-0000-7000-8000-000000000001").expect("known"); a.act(Act::Crew(Do::Tale(0, usize::MAX))); rest(&mut a); assert!(!a.hits.iter().any(|h| matches!(h.act, Act::Quick(_))), "one press on a face would be in front of everybody");
    a.act(Act::Type("reply")); a.typed("ไปด้วย", true); let c = sent(&mut a); let m = c.iter().find(|c| c.1.ends_with("/messages") && c.0 == "POST").expect("said"); assert_eq!((m.1.as_str(), &m.2["embed"]), ("/api/channels/0190cccc-0000-7000-8000-000000000001/messages", &json!({ "type": "story_reply", "storyId": long(701) }))); assert_eq!(a.house.talk(to).last().map(|m| m.text.as_str()), Some("ไปด้วย"));
    // whoever has to be quiet is told, and has nowhere to write
    let mut a = front(json!(["post"]), list()); let i = who(&a, "01a-vex"); a.house.rooms[i].bond = Bond::None; let now = a.now(); a.house.crews[0].me.as_mut().expect("in").hushed = now + 600_000; a.act(Act::Crew(Do::Tale(0, usize::MAX))); rest(&mut a); assert!(spot(&a, Act::Type("reply")).is_none());
}
#[test] fn what_is_begun_at_a_crew_is_for_the_crew_and_says_so() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = front(json!(["post"]), vec![]); a.resize(w, h, 2.0, [0.0; 2]); rest(&mut a); let at = spot(&a, Act::Crew(Do::Tell(0))); assert!(at.is_some(), "{w}: with none up yet there is still where one begins"); press(&mut a, Act::Crew(Do::Tell(0))); a.typed("สองทุ่มนะ", false); a.asks();
        let u = uploads(&press(&mut a, Act::Publish)); assert_eq!(u.len(), 1); let n = a.tales(0); assert_eq!(n.len(), 1, "it is there at once"); assert!(a.stories_of(0).is_empty() && a.ring().is_empty(), "and not among what friends see"); assert_eq!(a.place, Place::Crew(0), "{w}: one stays where one put it");
        a.answer(u[0].0, 200, r#"{"upload":{"id":"up-1"}}"#); let c = calls(&a.asks()); let p = c.iter().find(|c| c.2 == "/api/stories").expect("it goes out"); assert_eq!((&p.3["crews"], &p.3["friends"]), (&json!(["cr-1"]), &json!(false)));
        // the line says it before the answer does: it is not there twice
        let mut s = tale(9, "x", "x", true); s["userId"] = json!(a.house.rooms[0].id); s["by"] = person(&a.house.rooms[0].id.clone(), "me"); s["crews"] = json!(["cr-1"]); s["friends"] = json!(false); say(&mut a, "CREW_STORY", json!({ "crewId": "cr-1", "story": s.clone() })); assert_eq!(a.tales(0).len(), 1);
        a.answer(p.0, 200, &json!({ "story": s }).to_string()); rest(&mut a); assert_eq!(mine(&a, 0), [long(709)]); a.act(Act::Crew(Do::Tale(0, usize::MAX))); rest(&mut a); let s = a.house.stories[a.showing().expect("open")].clone(); let t = a.told_to(!s.apart, &s.crews); assert_eq!(t, "คนใน นกฮูก เห็น หายไปเองใน 24 ชั่วโมง");
    }
}
#[test] fn a_story_for_friends_says_nothing_of_crews_and_what_was_begun_stays_where_it_was() {
    let mut a = front(json!(["post"]), vec![]); a.act(Act::Crew(Do::Tell(0))); rest(&mut a); a.typed("ให้แก๊ง", false); a.act(Act::Shut); a.act(Act::NewStory); rest(&mut a); assert_eq!(a.text("story"), "", "what is for a crew does not turn up in what is for friends"); a.typed("ให้เพื่อน", false); a.asks(); let u = uploads(&press(&mut a, Act::Publish)); a.answer(u[0].0, 200, r#"{"upload":{"id":"up-1"}}"#); let c = calls(&a.asks()); let p = c.iter().find(|c| c.2 == "/api/stories").expect("it goes out"); assert!(p.3.get("crews").is_none() && p.3.get("friends").is_none()); assert!(a.tales(0).is_empty());
    a.show(Place::Crew(0)); a.act(Act::Crew(Do::Tell(0))); assert_eq!(a.text("story"), "ให้แก๊ง");
}
#[test] fn who_may_put_one_up_and_who_may_take_one_down() {
    let v = || vec![tale(1, "01a-vex", "Vex", false)]; let tell = Act::Crew(Do::Tell(0));
    let mut a = front(json!([]), v()); rest(&mut a); assert!(spot(&a, tell).is_none() && spot(&a, Act::Crew(Do::Tale(0, usize::MAX))).is_some(), "seen by everybody there, put up by whoever may post"); a.house.stories.clear(); rest(&mut a); assert!(spot(&a, tell).is_none());
    let open = |a: &mut App| { a.act(Act::Crew(Do::Tale(0, usize::MAX))); rest(a); let k = a.showing().expect("open"); press(a, Act::Desk(account::Do::Open(account::Desk::More(About::Story(k))))); rest(a); let out = Act::Desk(account::Do::Open(account::Desk::Sure(account::Last::Delete(About::Story(k))))); (k, out) };
    let mut a = front(json!(["post"]), v()); let (_, out) = open(&mut a); assert!(spot(&a, out).is_none());
    let mut a = front(json!(["post", "tidy"]), v()); let (k, out) = open(&mut a); press(&mut a, out); rest(&mut a); a.asks(); assert!(a.house.stories.get(k).is_some(), "it is asked first"); let c = calls(&press(&mut a, Act::Desk(account::Do::Send))); assert!(c.iter().any(|c| c.1 == "DELETE" && c.2 == format!("/api/crews/cr-1/stories/{}", long(701))), "{c:?}"); assert!(a.tales(0).is_empty());
}
#[test] fn yours_goes_out_of_a_crew_and_stays_with_friends() {
    let mut a = inside(); let me = a.house.rooms[0].id.clone(); drop(a); let mut s = tale(1, &me, "me", true); s["crews"] = json!(["cr-1"]); s["friends"] = json!(true); a = front(json!(["post"]), vec![s]); assert_eq!((a.tales(0).len(), a.stories_of(0).len()), (1, 1));
    a.act(Act::Crew(Do::Tale(0, usize::MAX))); rest(&mut a); let k = a.showing().expect("open"); press(&mut a, Act::Desk(account::Do::Open(account::Desk::More(About::Story(k))))); rest(&mut a); a.asks(); let c = calls(&press(&mut a, Act::Crew(Do::Untell(k)))); assert!(c.iter().any(|c| c.1 == "DELETE" && c.2 == format!("/api/crews/cr-1/stories/{}", long(701))), "{c:?}"); assert_eq!((a.tales(0).len(), a.stories_of(0).len()), (0, 1));
}
#[test] fn a_crew_with_something_new_comes_by_at_home_until_it_is_seen_or_not_wanted() {
    let mut c = crew(json!(["post"]), false); c["stories"] = json!({ "n": 7, "new": 3, "at": now_ms(), "first": tale(1, "01a-vex", "Vex", false) }); let mut a = inside(); say(&mut a, "CREW", json!({ "crew": c.clone() })); a.show(Place::Feed); rest(&mut a); let all = Act::Crew(Do::Tale(0, usize::MAX)); assert_eq!(a.tale_count(0), [7, 3]); assert!(spot(&a, all).is_some());
    // where open crews are looked through nothing is said of its stories, and that takes nothing away
    a.act(Act::Tab(Place::Crews)); rest(&mut a); let found = calls(&a.asks()).into_iter().find(|c| c.2.starts_with("/api/crews/find") || c.2.starts_with("/api/crews?")).map(|x| x.0); if let Some(f) = found { let mut card = c.clone(); card.as_object_mut().expect("a crew").remove("stories"); a.answer(f, 200, &json!({ "crews": [card] }).to_string()); } assert_eq!(a.tale_count(0), [7, 3]); a.show(Place::Feed); rest(&mut a);
    // pressed it plays at once, and the others are asked for meanwhile
    press(&mut a, all); assert!(a.showing().is_some()); a.frame(); rest(&mut a); let v: Vec<Value> = (1..=7).map(|n| tale(n, "01a-vex", "Vex", n > 3)).collect(); let c2 = calls(&a.asks()); let q = c2.iter().find(|c| c.2.ends_with("/stories")).map(|c| c.0); if let Some(q) = q { a.answer(q, 200, &json!({ "stories": v }).to_string()); assert_eq!(a.tales(0).len(), 7); } else { panic!("not asked for: {c2:?}"); }
    a.act(Act::Shut); c["me"]["notify"] = json!("none"); let mut a = inside(); say(&mut a, "CREW", json!({ "crew": c })); a.show(Place::Feed); rest(&mut a); assert!(spot(&a, all).is_none(), "not of one that one does not want to hear");
}
#[test] fn nothing_of_a_crew_stays_when_one_is_out_of_it_or_somebody_is_blocked() {
    let v = || vec![tale(1, "01a-vex", "Vex", false), tale(2, "01a-ann", "Ann", false)]; let mut a = front(json!(["post"]), v()); let i = who(&a, "01a-ann"); a.house.rooms[i].bond = Bond::Blocked; assert_eq!(mine(&a, 0), [long(701)]); say(&mut a, "CREW_GONE", json!({ "id": "cr-1" })); assert!(a.house.stories.iter().all(|s| s.crews.is_empty() && !s.apart), "what was there for its people alone is not kept");
    // and with none, nothing hollow stands at its front
    let mut a = front(json!(["post"]), vec![]); rest(&mut a); assert!(spot(&a, Act::Crew(Do::Tale(0, usize::MAX))).is_none());
}
#[test] fn forty_are_a_row_that_fits() {
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0), (320.0, 568.0)] {
        let mut a = front(json!(["post"]), (1..=40).map(|n| tale(n, &format!("01a-p{}", n % 9), "คนชื่อยาวมากๆ จนไม่รู้จะตัดตรงไหน", n < 12)).collect()); a.resize(w, h, 2.0, [0.0; 2]); rest(&mut a); let k = a.tales(0)[11]; assert!(spot(&a, Act::Crew(Do::Tale(0, k))).is_some(), "{w}: the first new one is in it"); let out = a.hits.iter().filter(|h| matches!(h.act, Act::Crew(Do::Tale(0, _)))).any(|h| h.c[0] + h.half[0] > a.w + 0.5); assert!(!out, "{w}");
        press(&mut a, Act::Crew(Do::Tale(0, k))); for _ in 0..28 { assert!(a.showing().is_some()); a.step(1); } rest(&mut a); a.step(1); assert!(a.over.is_none());
    }
}
#[test] fn whom_a_story_is_for_is_chosen_in_its_window_and_goes_out_so() {
    let mut a = front(json!(["post"]), vec![]); a.act(Act::Crew(Do::Tell(0))); rest(&mut a); a.typed("ทั้งสองที่", false); press(&mut a, Act::Write(write::Do::Who)); rest(&mut a); press(&mut a, Act::Write(write::Do::Friends)); rest(&mut a); assert!(spot(&a, Act::Write(write::Do::All)).is_none(), "a story is never for everybody"); press(&mut a, Act::Write(write::Do::Who)); rest(&mut a); a.asks();
    let u = uploads(&press(&mut a, Act::Publish)); assert_eq!((a.tales(0).len(), a.stories_of(0).len()), (1, 1), "one story, in both places"); assert!(!a.house.stories[a.tales(0)[0]].apart); a.answer(u[0].0, 200, r#"{"upload":{"id":"up-1"}}"#); let c = calls(&a.asks()); let p = c.iter().find(|c| c.2 == "/api/stories").expect("it goes out"); assert_eq!((&p.3["crews"], &p.3["friends"]), (&json!(["cr-1"]), &json!(true)));
    // it was refused: everything is there again, and whom it was for
    a.act(Act::Tab(Place::Feed)); a.answer(p.0, 403, r#"{"error":{"code":"crew_may_not","message":"no"}}"#); rest(&mut a); let Some(over::Over::Make(m)) = &a.over else { panic!("its window opens again") }; assert!(m.story && m.why.is_some() && m.seen.friends && m.seen.crews == ["cr-1"]); assert_eq!(a.text("story"), "ทั้งสองที่"); assert!(a.tales(0).is_empty());
}
#[test] fn who_is_together_right_now_stands_over_the_stories_and_both_over_the_talks() {
    let mut a = front(json!(["post"]), vec![tale(1, "01a-vex", "Vex", false)]); a.resize(390.0, 844.0, 2.0, [0.0; 2]); say(&mut a, "CREW_CALL", json!({ "crewId": "cr-1", "roomId": "0190cccc-0000-7000-8000-000000000001", "call": { "n": 1, "since": now_ms() - 60_000, "who": [person("01a-vex", "Vex")] } })); rest(&mut a);
    // (the strip leads into the talk, as the talk's own row does)
    let tell = a.hits.iter().filter(|h| matches!(h.act, Act::Crew(Do::Tale(..)))).map(|h| h.c[1]).fold(f32::MAX, f32::min); let to: Vec<f32> = a.hits.iter().filter(|h| matches!(h.act, Act::Open(To::Many(_)))).map(|h| h.c[1]).collect(); assert!(to.iter().any(|y| *y < tell) && to.iter().any(|y| *y > tell), "{to:?} {tell}");
    say(&mut a, "CREW_CALL", json!({ "crewId": "cr-1", "roomId": "0190cccc-0000-7000-8000-000000000001", "call": null })); rest(&mut a); let tell = a.hits.iter().filter(|h| matches!(h.act, Act::Crew(Do::Tale(..)))).map(|h| h.c[1]).fold(f32::MAX, f32::min); assert!(a.hits.iter().filter(|h| matches!(h.act, Act::Open(To::Many(_)))).all(|h| h.c[1] > tell), "nobody is: they begin under who the crew is");
}
#[test] fn what_is_opened_from_a_story_leaves_it_standing_there() {
    use account::{Desk, Do as D}; for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        let mut a = front(json!(["post"]), vec![tale(1, "01a-vex", "Vex", false), tale(2, "01a-ann", "Ann", false)]); a.resize(w, h, 1.0, [0.0; 2]); rest(&mut a); let whose = |s: &[Scene]| s.iter().flat_map(|s| &s.items).filter(|i| matches!(i.pic, Pic::Photo(_)) && i.quad.b[1] > h * 0.3).count(); let bare = whose(&a.frame()); a.act(Act::Crew(Do::Tale(0, usize::MAX))); rest(&mut a); let k = a.showing().expect("open"); let t = |a: &App| { let r = match (&a.over, a.mine.from.as_deref()) { (Some(super::super::over::Over::Story(r)), _) | (_, Some(super::super::over::Over::Story(r))) => r, o => panic!("no story: {o:?}") }; r.t }; let was = t(&a); assert!(was > 0.1);
        let own = whose(&a.frame()); assert!(own > 0, "{w}: its picture is large");
        // the three dots, and from there on to telling Warren about it
        press(&mut a, Act::Desk(D::Open(Desk::More(About::Story(k))))); for _ in 0..8 { rest(&mut a); } let held = t(&a); assert!(held - was < 0.02, "{w}: it holds still, however long it takes"); assert_eq!(whose(&a.frame()), own, "{w}: and it is there");
        for h in &a.hits { assert!(!matches!(h.act, Act::Step(_) | Act::Type("reply") | Act::Quick(_)), "{w}: nothing in it can be pressed"); } assert!(a.spoken().iter().all(|s| s.id != "field-reply")); assert!(a.field().is_none_or(|f| f.id != "reply"));
        a.act(Act::Desk(D::Open(Desk::Tell(About::Story(k))))); shell(&mut a); rest(&mut a); assert_eq!(whose(&a.frame()), own, "{w}: under the next sheet too"); a.act(Act::Shut); shell(&mut a);
        // closed, it is there at once and goes on from where it was
        for _ in 0..3 { if !matches!(a.over, Some(super::super::over::Over::Story(_))) { a.act(Act::Shut); shell(&mut a); } } a.frame(); assert_eq!(a.lift.x, 1.0, "{w}: it does not come up a second time"); assert_eq!(a.showing(), Some(k)); assert!((t(&a) - held).abs() < 0.02, "{w}: {held} {}", t(&a)); rest(&mut a); assert!(t(&a) > held + 0.1, "{w}: and goes on");
        // the card of whoever it is by lies over it as well
        let v = a.house.find("01a-vex").expect("met"); let at = t(&a); a.act(Act::Who(v)); rest(&mut a); assert!((t(&a) - at).abs() < 0.02, "{w}: it waits for the card"); a.act(Act::Leave); a.card_away(); rest(&mut a); assert!(t(&a) > at);
        // and when it is taken away meanwhile there is no story behind the sheet, and nothing falls over
        let k = a.showing().expect("open"); press(&mut a, Act::Desk(D::Open(Desk::More(About::Story(k))))); for n in [1, 2] { say(&mut a, "CREW_STORY_GONE", json!({ "crewId": "cr-1", "storyId": long(700 + n) })); } rest(&mut a); assert_eq!(whose(&a.frame()), bare, "{w}"); a.act(Act::Shut); rest(&mut a); assert!(a.over.is_none(), "{w}");
    }
}
#[test] fn the_way_back_from_somebodys_page_leads_into_the_story_it_was_opened_from() {
    use super::super::over::Over; let on = |a: &App| if let Some(Over::Story(r)) = &a.over { Some(r.t) } else { None };
    for (w, h) in [(1470.0, 849.0), (390.0, 844.0)] {
        // a friend's, from wherever it was opened; and one of a crew, over the front of the crew
        for crew in [false, true] {
            let mut a = open(sample(), w, h); if crew { a.show(Place::Crew(0)); rest(&mut a); let v = a.tales(0); let k = v.iter().copied().find(|k| a.house.stories[*k].by != a.house.rooms[0].id).expect("somebody's"); a.act(Act::Crew(Do::Tale(0, k))); } else { let i = a.ring().into_iter().find(|i| *i != 0).expect("a friend"); a.act(Act::Story(i)); } rest(&mut a);
            let (place, k, t) = (a.place, a.showing().expect("open"), on(&a).expect("open")); let i = a.house.find(&a.house.stories[k].by.clone()).expect("somebody"); a.act(Act::Card(i)); rest(&mut a); assert!(a.place == Place::Page(i) && a.over.is_none(), "{w} {crew}: on their page");
            // further on, and back by the same steps: the story is not in the way of any other step
            a.show(Place::Notes); rest(&mut a); assert!(a.over.is_none()); a.act(Act::Back); rest(&mut a); assert!(a.place == Place::Page(i) && a.over.is_none(), "{w} {crew}: this step was not from a story");
            a.act(Act::Back); a.frame(); assert_eq!((a.place, a.showing()), (place, Some(k)), "{w} {crew}: in the story again"); assert!((on(&a).expect("open") - t).abs() < 0.05, "{w} {crew}: where it was left"); rest(&mut a); assert!(on(&a).expect("open") > t + 0.1, "{w} {crew}: and it goes on");
            // closed, it is over: nothing brings it up again
            a.act(Act::Shut); rest(&mut a); a.show(Place::Page(i)); rest(&mut a); a.act(Act::Back); rest(&mut a); assert!(a.over.is_none() && a.place == place, "{w} {crew}: a page that was not opened from a story leads to none");
            // home by the bar: no story waits behind a step taken later
            a.act(Act::Crew(Do::Tale(0, a.tales(0)[0]))); rest(&mut a); a.act(Act::Card(i)); rest(&mut a); a.act(Act::Tab(Place::People)); rest(&mut a); a.show(Place::Page(i)); rest(&mut a); a.act(Act::Back); rest(&mut a); assert!(a.over.is_none(), "{w} {crew}");
        }
        // whoever was blocked on their page is not met again on the way back
        let mut a = open(sample(), w, h); let i = a.ring().into_iter().find(|i| *i != 0).expect("a friend"); a.act(Act::Story(i)); rest(&mut a); a.act(Act::Card(i)); rest(&mut a); a.house.rooms[i].bond = Bond::Blocked; a.act(Act::Back); rest(&mut a); assert!(a.over.is_none(), "{w}");
    }
    // under a finger the page is drawn off the story, and not off what lies under that
    let mut a = open(sample(), 390.0, 844.0); a.touch.on = true; let i = a.ring().into_iter().find(|i| *i != 0).expect("a friend"); a.act(Act::Story(i)); rest(&mut a); let large = |s: &[Scene]| s.iter().flat_map(|s| &s.items).filter(|i| matches!(i.pic, Pic::Photo(_) | Pic::Poster(_)) && i.quad.b[1] > 300.0 && i.quad.b[0] > 150.0).count(); assert!(large(&a.frame()) > 0);
    a.act(Act::Card(i)); rest(&mut a); let v = a.behind(); assert!(large(&v) > 0, "the story is what one sees behind it"); assert!(a.over.is_none() && a.place == Place::Page(i), "and nobody went there yet");
    a.step_into(Act::Back); assert!(a.slides().is_some() && a.showing().is_some(), "with the button it slides as well"); rest(&mut a); assert!(a.slides().is_none() && a.showing().is_some());
}
#[test] fn a_post_stays_behind_what_is_opened_from_its_sheet() {
    use account::{Desk, Do as D}; use super::super::over::Over; let mut a = open(sample(), 1470.0, 849.0); let k = (0..a.house.posts.len()).max_by_key(|k| a.house.posts[*k].notes.len()).expect("posts"); let id = a.house.posts[k].id.clone(); a.act(Act::Post(k)); rest(&mut a); assert!(matches!(a.over, Some(Over::Post(_))));
    // scrolled up a little, with words begun: that is how it stands there, and how one finds it again
    a.rolls.insert(Pane::Over, [40.0, 400.0]); a.low = false; a.frame(); let at = a.rolls[&Pane::Over][0]; let to = a.under_post(&id); a.drafts.insert(to, "ยังพิมพ์ไม่จบ".into()); rest(&mut a);
    let words = |a: &mut App| { let mut v: Vec<[i32; 4]> = vec![]; for s in a.frame() { for i in &s.items { if i.quad.a[0] != 11.0 && i.quad.b[1] > 60.0 { v.push([i.quad.a[1] as i32, i.quad.a[2] as i32, i.quad.b[0] as i32, i.quad.b[1] as i32]); } } } v }; let large = words(&mut a); assert!(!large.is_empty() || a.house.posts[k].photos.is_empty());
    press(&mut a, Act::Desk(D::Open(Desk::More(About::Post(k))))); rest(&mut a); assert!(matches!(a.over, Some(Over::Desk(_)))); let now = words(&mut a); for r in &large { assert!(now.contains(r), "it is still there: {r:?} in {now:?}"); }
    for h in &a.hits { assert!(!matches!(h.act, Act::Like(_) | Act::Type("note") | Act::Send), "nothing in it can be pressed: {:?}", h.act); } assert!(a.rows.iter().all(|r| r.0 != to), "nor held"); assert!(a.field().is_none_or(|f| f.id != "note"));
    // the sheet is scrolled by itself
    a.rolls.insert(Pane::Over, [17.0, 400.0]); a.frame(); assert_eq!(a.mine.down.map(|r| r[0]), Some(at)); let v = a.spoken(); assert!(!v.iter().any(|s| s.id == "field-note"));
    a.act(Act::Shut); a.frame(); assert!(matches!(&a.over, Some(Over::Post(p)) if *p == id)); assert_eq!((a.lift.x, a.rolls[&Pane::Over][0], a.drafts.get(&to).map(String::as_str)), (1.0, at, Some("ยังพิมพ์ไม่จบ")), "as it was left");
    // the window became narrow meanwhile: there a post is a place, and that is where one comes back to. And one that is gone is not behind anything
    a.act(Act::Desk(D::Open(Desk::More(About::Post(k))))); rest(&mut a); a.resize(390.0, 844.0, 1.0, [0.0; 2]); rest(&mut a); a.act(Act::Shut); rest(&mut a); assert!(a.over.is_none() && matches!(a.place, Place::Post(_)), "{:?}", a.place);
    let mut a = open(sample(), 1470.0, 849.0); a.act(Act::Post(k)); rest(&mut a); a.act(Act::Desk(D::Open(Desk::More(About::Post(k))))); a.house.posts.remove(k); rest(&mut a); a.act(Act::Shut); rest(&mut a); a.act(Act::Shut); rest(&mut a); assert!(a.over.is_none());
}
/// A year has a photograph at the two sides of its sheet: what hangs on the board lies on the sheet between them, all of it, and in the middle.
#[test] fn nothing_on_the_board_goes_over_the_edge_of_its_sheet() {
    let list = |n: usize| (0..n).map(|k| tale(k + 1, "01a-vex", "Vex", false)).collect::<Vec<_>>(); let mut a = front(json!(["post"]), list(5)); let i = a.crew_room(0).expect("its page"); let mut some = 0;
    for year in eras().into_iter().map(|e| e.0) { for (w, h) in [(2000.0, 1000.0), (1440.0, 860.0), (1100.0, 760.0), (820.0, 700.0), (700.0, 700.0), (390.0, 844.0)] {
        a.house.rooms[i].era = Some(Wear { id: year.into(), ..Wear::default() }); a.resize(w, h, 2.0, [0.0; 2]); a.show(Place::Crew(0)); rest(&mut a); let s = a.dressy(i).expect("worn"); let from = if a.wide() { super::super::crews::BESIDE + 1.0 } else { 0.0 }; let edge = a.edge(&s, w - from);
        let mut seen = [false; 2]; a.rolls.clear(); for _ in 0..12 { a.frame(); for h in &a.hits {
            let n = match h.act { Act::Crew(Do::Tale(0, usize::MAX)) => 0, Act::Crew(Do::Post(0)) => 1, _ => continue }; let (l, r) = (h.c[0] - h.half[0], h.c[0] + h.half[0]); seen[n] = true; some += 1;
            assert!(l >= from + edge && r <= w - edge, "{year} at {w}: {:?} from {l} to {r}, the sheet from {} to {}", h.act, from + edge, w - edge); assert!((l - from - (w - r)).abs() < 2.0 || n == 0, "{year} at {w}: in the middle, not from {l} to {r}");
        } if seen == [true; 2] { break; } a.slide(Pane::Crew(0), [0.0, -120.0]); } assert_eq!(seen, [true; 2], "{year} {w}");
    } } assert!(some > 60, "{some}");
}
