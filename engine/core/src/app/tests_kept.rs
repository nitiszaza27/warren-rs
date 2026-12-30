//! Stories after their day: who saw one, all of them, putting one up again, and the albums on a page of any year.
use super::{play_tests::fresh, *};
use super::super::{account, account::{About, Desk}, kept::Do, over::Over, tale_lay::lays_in};

const PEOPLE: [&str; 5] = ["kittie", "raven", "luna", "yuki", "earn"];
fn mine(n: u32, days: i64, a: &App) -> Value { json!({ "id": long(n), "userId": a.house.rooms[0].id, "kind": "image", "media": { "url": format!("/media/u/me/{n}.jpg"), "contentType": "image/jpeg", "width": 900, "height": 1600 }, "text": null, "overlay": { "layers": [{ "id": "l", "type": "text", "x": 0.3, "y": 0.2, "scale": 1.5, "rotation": 10, "text": format!("วันที่ {n}"), "color": "#ffffff", "font": "system" }] }, "createdAt": a.now() - days * 86_400_000, "expiresAt": a.now() - (days - 1) * 86_400_000, "viewCount": 3, "viewed": true }) }
fn ask(asks: &[Ask], how: &str, path: &str) -> (u32, Value) { let c = calls(asks); let c = c.iter().find(|c| c.1 == how && c.2.starts_with(path)).unwrap_or_else(|| panic!("no {how} {path} in {c:?}")); (c.0, c.3.clone()) }
/// In the window with everything you ever put up: two of them, and one album with the second in it.
fn past(w: f32, h: f32) -> App {
    let mut a = inside(); a.resize(w, h, 2.0, [0.0; 2]); a.asks(); a.kept.asked.clear(); a.act(Act::Kept(Do::Past)); let asks = a.asks(); let (one, two) = (mine(801, 3, &a), mine(802, 40, &a));
    a.answer(ask(&asks, "GET", "/api/me/stories/archive").0, 200, &json!({ "stories": [one, two.clone()] }).to_string()); let c = ask(&asks, "GET", "/api/users/").0; a.answer(c, 200, &json!({ "highlights": [{ "id": "h1", "userId": "01a-me", "title": "ทะเล", "coverUrl": "/media/u/me/802.jpg", "position": 0, "stories": [two], "createdAt": 1 }] }).to_string()); rest(&mut a); a
}
#[test] fn what_was_up_can_be_looked_at_and_goes_up_once_more_as_it_was() {
    for (w, h) in [(402.0, 874.0), (1440.0, 860.0)] {
        let mut a = past(w, h); assert!(spot(&a, Act::Kept(Do::Old(0))).is_some() && spot(&a, Act::Kept(Do::Album(0, 0))).is_some()); assert_eq!(a.stories_of(0).len(), 0, "none of them is up now");
        press(&mut a, Act::Kept(Do::Old(1))); let k = a.showing().expect("open"); assert_eq!(a.house.stories[k].id, long(802)); assert_eq!(a.stories_of(0).len(), 0); assert!(a.spoken().iter().any(|s| s.words.contains("ลงอีกครั้ง")));
        // everything lies where it lay, and the picture is not sent up a second time
        press(&mut a, Act::Kept(Do::Again)); let Some(Over::Make(m)) = &a.over else { panic!("no window") }; assert!(m.story && m.seen.friends && m.of.is_empty()); let l = a.lays_now(m).into_iter().find(|l| l.there()).expect("words"); assert_eq!((l.x, l.y, l.r), (0.3, 0.2, 10.0)); a.asks(); a.act(Act::Publish); let asks = a.asks(); assert!(!asks.iter().any(|k| matches!(k, Ask::Upload { .. })), "{asks:?}"); let (id, b) = ask(&asks, "POST", "/api/stories"); assert_eq!(b["uploadId"], "/media/u/me/802.jpg"); assert_eq!(lays_in(&b["overlay"])[0].text, l.text); a.answer(id, 201, &json!({ "story": { "id": long(803) } }).to_string()); assert_eq!(a.stories_of(0).len(), 1);
    }
}
#[test] fn who_saw_it_stands_under_it_and_behind_that_who_they_are() {
    for (w, h) in [(402.0, 874.0), (1440.0, 860.0), (360.0, 640.0)] {
        let mut a = inside(); a.resize(w, h, 2.0, [0.0; 2]); let mut s = mine(810, 0, &a); s["createdAt"] = json!(a.now() - 1000); let s = a.tale_is(&s, 0); a.house.stories.push(s); a.asks(); a.act(Act::Story(0)); rest(&mut a); let k = a.showing().expect("open"); let c = ask(&a.asks(), "GET", &format!("/api/stories/{}/viewers", long(810))).0; a.answer(c, 200, &json!({ "viewers": [{ "user": person("01a-vex", "Vex"), "viewedAt": a.now() - 60_000 }, { "user": person("01a-bo", "Bo"), "viewedAt": a.now() - 90_000 }] }).to_string()); rest(&mut a); assert_eq!(a.house.stories[k].eyes, 2);
        let p = spot(&a, Act::Kept(Do::Saw(k))).expect("the number"); assert!(p[0] < w && p[1] < a.full, "{p:?}"); let asks = press(&mut a, Act::Kept(Do::Saw(k))); assert!(ask(&asks, "GET", "/api/stories/").0 > 0, "asked again"); let said: Vec<String> = a.spoken().into_iter().map(|s| s.words).collect(); assert!(said.iter().any(|t| t.contains("Vex")) && said.iter().any(|t| t.contains("Bo")), "{said:?}"); a.act(Act::Shut); rest(&mut a); assert_eq!(a.showing(), Some(k), "back to the story");
    }
}
#[test] fn it_goes_into_an_album_and_out_of_it() {
    let mut a = past(402.0, 874.0); press(&mut a, Act::Kept(Do::Old(0))); let k = a.showing().expect("open"); press(&mut a, Act::Kept(Do::Keep(k))); press(&mut a, Act::Kept(Do::Into(k, 0))); a.asks(); press(&mut a, Act::Kept(Do::Yes(k, 0))); assert_eq!(a.house.rooms[0].albums[0].stories.len(), 2); assert!(matches!(a.over, Some(Over::Desk(Desk::Keep(_)))), "back at the albums");
    // a new one has a name, and one the server does not take is not there
    a.act(Act::Kept(Do::Fresh(k))); assert_eq!(a.house.rooms[0].albums.len(), 1, "it needs a name"); a.texts.insert("album", "เพื่อน".into()); a.asks(); a.act(Act::Kept(Do::Fresh(k))); assert_eq!(a.house.rooms[0].albums.len(), 2); let (id, b) = ask(&a.asks(), "POST", "/api/highlights"); assert_eq!(b, json!({ "title": "เพื่อน", "storyIds": [long(801)] })); a.answer(id, 500, "{}"); assert_eq!(a.house.rooms[0].albums.len(), 1); assert!(a.notice.is_some());
    // taken out of it again; and the last one leaves with its album
    a.act(Act::Kept(Do::Into(k, 0))); let (_, b) = ask(&a.asks(), "PUT", "/api/highlights/h1/items"); assert_eq!(b, json!({ "storyIds": [long(802)] }));
    // what is deleted is in none
    a.act(Act::Shut); a.act(Act::Shut); a.act(Act::Kept(Do::Past)); let s = mine(802, 40, &a); let c = ask(&a.asks(), "GET", "/api/me/stories/archive").0; a.answer(c, 200, &json!({ "stories": [s] }).to_string()); rest(&mut a); a.act(Act::Kept(Do::Old(0))); rest(&mut a); let k = a.showing().expect("open"); a.act(Act::Desk(account::Do::Delete(About::Story(k)))); assert!(ask(&a.asks(), "DELETE", &format!("/api/stories/{}", long(802))).0 > 0); assert!(a.house.rooms[0].albums.iter().all(|a| a.stories.is_empty())); assert!(a.kept.past.is_empty());
}
#[test] fn whoever_saw_it_first_is_said_before_everybody_can() {
    for (w, h) in [(402.0, 874.0), (1440.0, 860.0), (360.0, 640.0)] { for (friends, crews, says) in [(true, json!([]), "ตอนลงครั้งแรกมีแค่เพื่อนที่เห็น"), (false, json!(["cr-x"]), "ตอนลงครั้งแรกมีแค่คนใน แก๊งหนึ่ง ที่เห็น"), (true, json!(["cr-x"]), "ตอนลงครั้งแรกมีแค่เพื่อนกับคนใน แก๊งหนึ่ง ที่เห็น")] {
        let mut a = past(w, h); let mut s = mine(820, 5, &a); s["friends"] = json!(friends); s["crews"] = crews; let s = a.tale_is(&s, 0); a.kept.past.insert(0, s); a.frame(); let put = |a: &mut App| calls(&a.asks()).iter().any(|c| c.2.starts_with("/api/highlights")); let has = |a: &App| a.house.rooms[0].albums.iter().any(|a| a.stories.iter().any(|s| s.id == long(820)));
        press(&mut a, Act::Kept(Do::Old(0))); let k = a.showing().expect("open"); press(&mut a, Act::Kept(Do::Keep(k))); let quiet: String = a.spoken().into_iter().map(|s| s.words).collect(); assert!(!quiet.contains("จะเห็น"), "it is not small print that is always there: {quiet}"); a.asks();
        // chosen, it is not in there yet: first it is said, and one can still say no
        let asks = press(&mut a, Act::Kept(Do::Into(k, 0))); assert!(!has(&a) && !put(&mut a) && calls(&asks).is_empty(), "nothing yet"); let v = a.spoken(); for t in ["ใครที่เปิดห้องคุณได้\nจะเห็นสตอรี่นี้", says] { let s = v.iter().find(|s| s.words.contains(t)).unwrap_or_else(|| panic!("{w}: not said: {t}")); assert!(s.at[0] >= 0.0 && s.at[0] + s.at[2] <= w && s.at[1] >= 0.0 && s.at[1] + s.at[3] <= h, "{w}: {t} at {:?}", s.at); }
        press(&mut a, Act::Desk(account::Do::Back)); assert!(!has(&a) && !put(&mut a), "no is no"); press(&mut a, Act::Kept(Do::Into(k, 0))); let asks = press(&mut a, Act::Kept(Do::Yes(k, 0))); assert!(has(&a)); ask(&asks, "PUT", "/api/highlights/h1/items");
        // it is on the page now: a second album shows it to nobody new
        a.texts.insert("album", "อีกอัน".into()); a.asks(); a.act(Act::Kept(Do::Fresh(k))); ask(&a.asks(), "POST", "/api/highlights"); assert_eq!(a.house.rooms[0].albums.len(), 2);
        // a new album is no way round it
        let mut b = past(w, h); b.act(Act::Kept(Do::Old(0))); rest(&mut b); let k = b.showing().expect("open"); b.act(Act::Kept(Do::Keep(k))); b.texts.insert("album", "ใหม่".into()); b.asks(); b.act(Act::Kept(Do::Fresh(k))); assert!(!put(&mut b) && b.house.rooms[0].albums.len() == 1); rest(&mut b); assert!(b.spoken().iter().any(|s| s.words.contains("ใครที่เปิดห้องคุณได้\nจะเห็นสตอรี่นี้")));
    } }
}
#[test] fn where_albums_are_for_friends_nothing_untrue_is_said() {
    for (friends, says) in [(true, None), (false, Some("เพื่อนของคุณทุกคน\nจะเห็นสตอรี่นี้"))] {
        let mut a = past(402.0, 874.0); a.settings_are(&json!({ "dmPrivacy": "friends", "postsFor": "friends", "wallFor": "everyone" })); let mut s = mine(820, 5, &a); s["friends"] = json!(friends); s["crews"] = if friends { json!([]) } else { json!(["cr-x"]) }; let s = a.tale_is(&s, 0); a.kept.past.insert(0, s); a.frame();
        press(&mut a, Act::Kept(Do::Old(0))); let k = a.showing().expect("open"); press(&mut a, Act::Kept(Do::Keep(k))); a.asks(); press(&mut a, Act::Kept(Do::Into(k, 0))); let inside = a.house.rooms[0].albums[0].stories.iter().any(|s| s.id == long(820)); let words: String = a.spoken().into_iter().map(|s| s.words + "\n").collect();
        match says { None => assert!(inside, "friends saw it, friends will see it: nothing to ask"), Some(t) => assert!(!inside && words.contains(t) && !words.contains("ใครที่เปิดห้องคุณได้"), "{words}") }
    }
}
#[test] fn a_page_without_a_year_has_them_too() {
    for (w, h) in [(402.0, 874.0), (360.0, 640.0), (1440.0, 860.0)] { for many in [1usize, 3, 9] {
        let mut a = fresh(w, h); let i = who(&a, "base"); assert!(a.house.rooms[i].era.is_none(), "one who has chosen none"); let al = a.house.rooms[who(&a, "kittie")].albums[0].clone(); a.act(Act::Card(i)); rest(&mut a); assert!(!a.hits.iter().any(|h| matches!(h.act, Act::Kept(_))), "nothing where there are none");
        a.house.rooms[i].albums = (0..many).map(|n| { let mut al = al.clone(); al.id = format!("h{n}"); al }).collect(); rest(&mut a); let seen: Vec<_> = a.hits.iter().filter(|h| matches!(h.act, Act::Kept(Do::Album(..)))).map(|h| (h.act, h.c, h.half)).collect(); assert!(!seen.is_empty(), "{w} {many}"); if many < 4 { assert_eq!(seen.len(), many); }
        for s in &seen { assert!(s.1[1] + s.2[1] <= a.top + a.h + 1.0, "{w} {many}: all of it is there"); } press(&mut a, Act::Kept(Do::Album(i, 0))); assert!(a.showing().is_some(), "it opens");
    } }
}
#[test] fn the_setting_for_posts_says_that_it_is_for_albums_too() {
    for albums in [true, false] { let mut a = past(402.0, 874.0); a.settings_are(&json!({ "dmPrivacy": "friends", "postsFor": "everyone", "wallFor": "everyone" })); if !albums { a.house.rooms[0].albums.clear(); } a.act(Act::Desk(account::Do::Open(Desk::Set(super::super::settings::Set::Seen)))); rest(&mut a); let words: String = a.spoken().into_iter().map(|s| s.words + "\n").collect(); assert!(words.contains("เห็นโพสต์"), "{words}"); assert_eq!(words.contains("อัลบั้มสตอรี่ก็ตามข้อนี้ด้วย"), albums, "{words}"); }
}
#[test] fn an_album_has_another_name_and_can_go() {
    let mut a = past(1440.0, 860.0); press(&mut a, Act::Kept(Do::Named(0))); assert!(matches!(a.over, Some(Over::Desk(Desk::Album(0))))); assert_eq!(a.text("album"), "ทะเล"); a.typed("ทะเลปีที่แล้ว", false); a.asks(); let asks = press(&mut a, Act::Kept(Do::Call(0))); assert_eq!(ask(&asks, "PATCH", "/api/highlights/h1").1, json!({ "title": "ทะเลปีที่แล้ว" })); assert_eq!(a.house.rooms[0].albums[0].title, "ทะเลปีที่แล้ว"); assert!(matches!(a.over, Some(Over::Desk(Desk::Past))), "back where one was");
    a.act(Act::Kept(Do::Named(0))); rest(&mut a); a.asks(); let asks = press(&mut a, Act::Kept(Do::Away(0))); assert!(ask(&asks, "DELETE", "/api/highlights/h1").0 > 0); assert!(a.house.rooms[0].albums.is_empty()); assert_eq!(a.kept.past.len(), 2, "the stories are still there");
}
#[test] fn at_the_end_of_a_page_of_any_year_stand_its_albums() {
    let mut bad = vec![]; for (size, safe) in [([360.0, 640.0], [0.0; 2]), ([402.0, 874.0], [62.0, 34.0]), ([834.0, 1210.0], [0.0; 2]), ([1024.0, 768.0], [0.0; 2]), ([1440.0, 860.0], [0.0; 2]), ([2560.0, 1440.0], [0.0; 2])] { for (n, (year, _)) in board::all().iter().enumerate() {
        let id = PEOPLE[n % PEOPLE.len()]; let mut a = fresh(size[0], size[1]); { let i = who(&a, id); let e = a.house.rooms[i].era.as_mut().expect("a page"); e.id = (*year).into(); a.stale[i] = true; a.web.rev += 1; } a.resize(size[0], size[1], 1.0, safe); let i = who(&a, id); let what = format!("{year} {size:?}"); let n = a.house.rooms[i].albums.len(); let own = std::mem::take(&mut a.house.rooms[i].albums);
        a.show(Place::Page(i)); a.cover.set(0.0); a.out.set(1.0); a.pop = None; a.frame(); a.frame(); let bare = a.end(i); assert!(!a.hits.iter().any(|h| matches!(h.act, Act::Kept(_))), "{what}: nothing without any"); a.house.rooms[i].albums = own; a.web.rev += 1; a.frame(); a.frame(); let long = a.end(i); if long < bare + 100.0 { bad.push(format!("{what}: it can not be turned to them, {bare} {long}")); }
        a.web.down.insert(i, long); a.frame(); a.frame(); let c = a.clear(); let at: Vec<[f32; 4]> = a.hits.iter().filter(|h| matches!(h.act, Act::Kept(Do::Album(..)))).map(|h| [h.c[0] - h.half[0], h.c[1] - h.half[1], h.c[0] + h.half[0], h.c[1] + h.half[1]]).collect(); if at.len() != n { bad.push(format!("{what}: {} of {n} can be pressed", at.len())); continue; }
        for (k, r) in at.iter().enumerate() { if r[0] < 0.0 || r[2] > size[0] || r[3] > a.top + c.foot + 0.5 || r[2] - r[0] < 70.0 { bad.push(format!("{what}: number {k} is at {r:?}, free until {}", a.top + c.foot)); } if at[..k].iter().any(|o| o[0] < r[2] - 1.0 && r[0] < o[2] - 1.0 && o[1] < r[3] - 1.0 && r[1] < o[3] - 1.0) { bad.push(format!("{what}: {k} lies on another")); } }
        // what hangs down the sides of its year's page goes on beside them, to the foot of the window, and they do not lie on it
        if let Some((b, z)) = a.laid(i) { for d in b.draw.iter().filter(|d| d.g == 0 && d.p == 0 && matches!(d.what, board::What::Tile { .. }) && d.at.is_some_and(|r| r[1] <= 0.0 && r[3] >= b.h - 1.0 && r[2] < 60.0)) { let by = b.off(0, a.sight(i), 0.0, &[])[0]; let r = d.at.map(|r| [r[0] + by, r[1], r[2], r[3]]).expect("a side"); if d.high != 1 { bad.push(format!("{what}: a side ends where the page did")); } if at.iter().any(|q| q[0] < (r[0] + r[2]) * z && r[0] * z < q[2]) { bad.push(format!("{what}: on what hangs at {r:?}")); } } }
        // nothing its year has beside the page lies on them
        if let Some((b, z)) = a.laid(i).filter(|l| l.0.w >= 1000.0) { let (s, m) = (a.sight(i), a.windows(i, b)); for (g, p) in b.groups.iter().enumerate().filter(|(g, p)| p.at[3] > 80.0 && a.is_there(i, b, *g) && (!p.chat || a.page_talks(i))) { let o = b.off(g + 1, s, long.round(), &m); let q = [(p.at[0] + o[0]) * z, (p.at[1] + o[1]) * z + a.top, (p.at[0] + o[0] + p.at[2]) * z, (p.at[1] + o[1] + p.at[3]) * z + a.top]; if p.id != "cells" && at.iter().any(|r| r[0] < q[2] && q[0] < r[2] && r[1] < q[3] && q[1] < r[3]) { bad.push(format!("{what}: under {}", p.id)); } } }
        // it is looked through from its first, and then one is on the page again
        let c = [(at[0][0] + at[0][2]) / 2.0, (at[0][1] + at[0][3]) / 2.0]; tap(&mut a, c[0], c[1]); let all = a.house.rooms[i].albums[0].stories.len(); for _ in 0..all { assert!(a.showing().is_some_and(|k| a.house.stories[k].by == id), "{what}"); a.act(Act::Step(1)); } rest(&mut a); assert!(a.over.is_none() && a.place == Place::Page(i), "{what}");
    } } assert!(bad.is_empty(), "{}", bad.join("\n"));
}
