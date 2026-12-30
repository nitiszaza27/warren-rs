//! Watching and listening together in a crew: with a pretend server, and a pretend page in place of the one the players live on.
use super::*;
use super::crews_by_hand::with;
use super::super::show::{Do, Kind};

const TALK: &str = "0190cccc-0000-7000-8000-000000000001";
const BOTH: [(f32, f32); 2] = [(1470.0, 849.0), (402.0, 874.0)];
fn here((w, h): (f32, f32), can: Value) -> (App, To) { let mut a = with(can, false); a.resize(w, h, 2.0, if w < 760.0 { [62.0, 34.0] } else { [0.0; 2] }); a.clock(MS, TZ); a.carries(true); a.together.page = true; let to = a.where_is(TALK).expect("known"); a.act(Act::Open(to)); rest(&mut a); a.asks(); a.on_show(); (a, to) }
fn words(a: &mut App) -> String { a.frame(); a.spoken().into_iter().map(|s| s.words).collect::<Vec<_>>().join(" | ") }
fn told(a: &mut App) -> Option<Value> { a.frame(); a.on_show().map(|l| serde_json::to_value(&l).expect("says it")) }
fn asked(a: &mut App) -> Vec<(u32, String, String, Value)> { calls(&a.asks()).into_iter().filter(|c| c.2.contains("watch") || c.2.contains("listen")).collect() }
/// What the server is asked by pressing that.
fn does(a: &mut App, act: Act) -> Vec<(u32, String, String, Value)> { let first = press(a, act); let mut v = calls(&first); v.extend(calls(&a.asks())); v.retain(|c| c.2.contains("watch") || c.2.contains("listen")); v }
fn clip(key: &str, src: &str, title: &str) -> Value { json!({ "key": key, "id": "aqz-KE-bpKQ", "src": src, "title": title, "by": "Blender", "duration": 600.0, "art": "/ext/still.jpg", "link": null, "addedBy": "01a-vex" }) }
/// What is on, as whoever is at it hears of it.
fn on(rev: i64, src: &str, status: &str, pos: f64, at: i64, who: &[&str]) -> Value { json!({ "channelId": TALK, "crewId": "cr-1", "id": "w1", "hostId": "01a-vex", "video": clip("k1", src, "Big Buck Bunny"), "queue": [], "status": status, "pos": pos, "at": at, "viewers": who, "people": who.iter().map(|w| person(w, w.trim_start_matches("01a-"))).collect::<Vec<_>>(), "rev": rev, "by": null, "op": null, "startedAt": MS, "peers": {}, "undo": null }) }
fn seen(a: &mut App, src: &str) { say(a, "CREW_WATCH", json!({ "crewId": "cr-1", "roomId": TALK, "watch": { "n": 1, "since": MS, "who": [person("01a-vex", "Vex")], "title": "Big Buck Bunny", "src": src, "art": "/ext/still.jpg" } })); rest(a); }
fn me(a: &App) -> String { a.house.rooms[0].id.clone() }
fn page(a: &mut App, v: Value) { a.show_said(&v.to_string()); }
/// At what somebody else put on.
fn come(a: &mut App, to: To, src: &str) { seen(a, src); let c = does(a, Act::Show(Do::Come(to))); assert_eq!((c[0].1.as_str(), &c[0].3), ("POST", &json!({ "op": "lock" }))); let i = me(a); let now = a.now(); a.answer(c[0].0, 200, &json!({ "state": on(3, src, "playing", 60.0, now - 1_000, &["01a-vex", &i]), "now": now, "inside": true }).to_string()); rest(a); }

#[test] fn whoever_only_reads_is_never_seen_by_the_player() {
    for size in BOTH {
        let (mut a, to) = here(size, json!(["post"])); seen(&mut a, "yt"); let w = words(&mut a); assert!(w.contains("Big Buck Bunny") && w.contains("Vex") && w.contains("ดูด้วย"), "{size:?}: {w}");
        for _ in 0..300 { a.tick(0.1); assert!(a.on_show().is_none(), "{size:?}: no page, and nothing for one"); } assert!(asked(&mut a).is_empty(), "nor is the server asked"); assert!(a.photos.iter().filter(|p| p.contains("ytimg") || p.contains("youtube")).count() == 0);
        // on the front of the crew, among all of them, and beside its talk
        a.act(Act::Crew(crews::Do::To(0))); rest(&mut a); assert!(words(&mut a).contains("Vex") && spot(&a, Act::Show(Do::Come(to))).is_some(), "{size:?}: on its front"); a.act(Act::Tab(Place::Crews)); rest(&mut a); assert!(words(&mut a).contains("Vex เปิดวิดีโออยู่"), "{size:?}: among the crews");
    }
}
#[test] fn whoever_comes_is_where_everybody_is() {
    for size in BOTH {
        let (mut a, to) = here(size, json!(["post"])); come(&mut a, to, "yt"); wait(&mut a, 0.5); let t = told(&mut a).expect("told"); assert_eq!((&t["page"], &t["on"]["src"], &t["on"]["id"], &t["on"]["status"], &t["on"]["pos"], &t["on"]["may"]), (&json!(true), &json!("yt"), &json!("aqz-KE-bpKQ"), &json!("playing"), &json!(60.0), &json!(true)));
        let at: Vec<f32> = serde_json::from_value(t["at"].clone()).expect("it lies somewhere"); assert!(at[2] >= 200.0 && at[3] >= 200.0 && (at[2] / at[3] - 16.0 / 9.0).abs() < 0.02, "{size:?}: {at:?}: as large as YouTube asks for, and nothing of it cut off"); assert!(at[0] >= 0.0 && at[0] + at[2] <= size.0 && at[1] >= a.safe[0]);
        // nothing of ours that can be pressed lies on it
        for h in a.hits.iter().filter(|h| !matches!(h.act, Act::Panel | Act::Pane(_) | Act::Nothing)) { let d = [(h.c[0] - at[0] - at[2] / 2.0).abs(), (h.c[1] - at[1] - at[3] / 2.0).abs()]; assert!(d[0] >= at[2] / 2.0 + h.half[0] - 1.0 || d[1] >= at[3] / 2.0 + h.half[1] - 9.0, "{size:?}: {:?} lies on the player", h.act); }
        let w = words(&mut a); assert!(w.contains("1:0") && w.contains("10:00") && w.contains("หยุดให้ทุกคน"), "{size:?}: {w}"); a.asks(); wait(&mut a, 21.0); let c = asked(&mut a); assert!(c.len() == 1 && c[0].3 == json!({ "op": "here" }), "{size:?}: that you are still here is said, once: {c:?}");
        // for everybody
        let c = does(&mut a, Act::Show(Do::Play)); assert_eq!(c[0].3["op"], "pause"); let p = c[0].3["pos"].as_f64().expect("where"); assert!((80.0..90.0).contains(&p), "{size:?}: {p}"); assert_eq!(told(&mut a).expect("told")["on"]["status"], "paused", "one's own is quiet at once");
        // what is older than what is known is not believed, and what is newer is
        let i = me(&a); let now = a.now(); a.answer(c[0].0, 200, &json!({ "state": on(4, "yt", "paused", p, now, &["01a-vex", &i]), "now": now, "inside": true }).to_string()); told(&mut a); say(&mut a, "WATCH_UPDATE", json!({ "channelId": TALK, "state": on(2, "yt", "playing", 1.0, now, &["01a-vex", &i]), "now": now })); assert!(told(&mut a).is_none()); say(&mut a, "WATCH_UPDATE", json!({ "channelId": TALK, "state": on(9, "yt", "playing", 5.0, now, &["01a-vex", &i]), "now": now })); assert_eq!(told(&mut a).expect("told")["on"]["pos"], json!(5.0));
        assert_eq!(does(&mut a, Act::Show(Do::Go))[0].3["op"], "leave"); wait(&mut a, 0.2); let t = told(&mut a).expect("told"); assert_eq!((&t["page"], &t["on"], &t["at"]), (&json!(false), &Value::Null, &Value::Null), "{size:?}: nothing of theirs stays"); assert!(words(&mut a).contains("ดูด้วย"), "and one may come again");
    }
}
#[test] fn the_first_one_puts_something_on_from_the_sofa() {
    for size in BOTH {
        let (mut a, to) = here(size, json!(["post"])); a.house.talk_mut(to).push(Msg { id: "m9".into(), text: "ดูนี่ https://youtu.be/dQw4w9WgXcQ?t=3 กับ https://www.youtube.com/watch?v=aqz-KE-bpKQ&t=1s".into(), when: MS, ..Msg::default() }); press(&mut a, Act::Show(Do::Sofa(to))); rest(&mut a); let w = words(&mut a); for t in ["คุยเสียง", "ดูด้วยกัน", "ฟังด้วยกัน"] { assert!(w.contains(t), "{size:?}: {t}: {w}"); }
        let c = does(&mut a, Act::Show(Do::Pick(to, Kind::Watch))); rest(&mut a); assert!(c[0].2.ends_with("/watch/shelf?kind=watch&sent=dQw4w9WgXcQ%2Caqz-KE-bpKQ") || c[0].2.ends_with("/watch/shelf?kind=watch&sent=aqz-KE-bpKQ%2CdQw4w9WgXcQ"), "{:?}", c[0]);
        a.answer(c[0].0, 200, &json!({ "sent": [{ "id": "dQw4w9WgXcQ", "title": "A song", "by": "Rick", "art": "/ext/a.jpg" }], "here": [], "lately": [], "search": false }).to_string()); rest(&mut a); assert!(words(&mut a).contains("A song"));
        // an address that was pasted
        write(&mut a, "put", "https://youtu.be/aqz-KE-bpKQ"); wait(&mut a, 0.6); let c = asked(&mut a); assert_eq!(c[0].2, "/api/watch/lookup?url=https%3A%2F%2Fyoutu.be%2Faqz-KE-bpKQ"); a.answer(c[0].0, 400, &json!({ "error": { "code": "not_embeddable", "message": "x" } }).to_string()); assert!(words(&mut a).contains("เจ้าของไม่ให้เปิด"), "why it does not work is said");
        write(&mut a, "put", "https://youtu.be/aqz-KE-bpKR"); wait(&mut a, 0.6); let c = asked(&mut a); a.answer(c[0].0, 200, &json!({ "video": { "id": "aqz-KE-bpKR", "title": "Big Buck Bunny", "by": "Blender", "start": 0, "art": "/ext/b.jpg" } }).to_string()); assert!(words(&mut a).contains("Big Buck Bunny"));
        let c = does(&mut a, Act::Show(Do::Now(0))); assert_eq!((&c[0].3["op"], &c[0].3["url"]), (&json!("start"), &json!("https://www.youtube.com/watch?v=aqz-KE-bpKR"))); assert!(!a.choosing_for(to)); let (i, now) = (me(&a), a.now()); let mut s = on(1, "yt", "playing", 0.0, now + 3_000, &[&i]); s["gathers"] = json!(true); a.answer(c[0].0, 200, &json!({ "state": s, "now": now, "inside": true }).to_string()); assert!(words(&mut a).contains("กำลังโหลด..."), "{size:?}: nobody else is there, so nobody is waited for");
        // and what comes after it, while it goes on over the list
        rest(&mut a); told(&mut a); let c = does(&mut a, Act::Show(Do::Pick(to, Kind::Watch))); rest(&mut a); a.answer(c[0].0, 200, &json!({ "sent": [], "here": [{ "id": "dQw4w9WgXcQ", "title": "A song", "by": "Rick", "art": null }], "lately": [], "search": true }).to_string()); rest(&mut a); told(&mut a); a.frame(); assert!(a.shows.pane.is_some(), "{size:?}: it is still to be seen"); let k = a.hits.iter().find_map(|h| if let Act::Show(Do::After(k)) = h.act { Some(k) } else { None }).expect("a row"); a.act(Act::Show(Do::After(k))); let c = asked(&mut a); assert_eq!((&c[0].3["op"], &c[0].3["mode"]), (&json!("video"), &json!("queue")));
        a.key("escape"); assert!(!a.choosing_for(to));
    }
}
#[test] fn songs_are_looked_for_on_ug() {
    let (mut a, to) = here(BOTH[1], json!(["post"])); a.act(Act::Show(Do::Pick(to, Kind::Listen))); rest(&mut a); let c = asked(&mut a); assert!(c.iter().any(|c| c.2 == "/api/listen/ug") && c.iter().any(|c| c.2.contains("kind=listen"))); let song = |t: &str| json!({ "src": "ug", "id": "t-123456", "title": t, "by": "Coldter", "art": "/ext/c.jpg", "link": "https://ug.coldter.com/track/t-123456", "duration": 180.0 }); let hot = c.iter().find(|c| c.2 == "/api/listen/ug").expect("asked").0; a.answer(hot, 200, &json!({ "hot": [song("เพลงแรก")], "fresh": [], "results": [] }).to_string()); assert!(words(&mut a).contains("เพลงแรก"));
    write(&mut a, "put", "ฝน"); wait(&mut a, 0.6); let c = asked(&mut a); assert_eq!(c[0].2, "/api/listen/ug?q=%E0%B8%9D%E0%B8%99"); write(&mut a, "put", "ฝนตก"); a.answer(c[0].0, 200, &json!({ "hot": [], "fresh": [], "results": [song("ของคำเก่า")] }).to_string()); assert!(!words(&mut a).contains("ของคำเก่า"), "an answer to other words is not shown"); wait(&mut a, 0.6); let c = asked(&mut a); a.answer(c[0].0, 200, &json!({ "hot": [], "fresh": [], "results": [song("ฝนตกไหม")] }).to_string()); assert!(words(&mut a).contains("ฝนตกไหม")); a.act(Act::Show(Do::Now(0))); assert_eq!(asked(&mut a)[0].3["url"], "https://ug.coldter.com/track/t-123456");
}
#[test] fn who_may_not_write_there_watches_and_chooses_nothing() {
    for size in BOTH {
        let (mut a, to) = here(size, json!([])); a.house.crews[0].talks[0].mine = false; a.house.crews[0].talks[0].say = Some(vec!["r-x".into()]); a.frame(); assert!(spot(&a, Act::Show(Do::Sofa(to))).is_none(), "{size:?}: nothing to begin"); come(&mut a, to, "yt"); wait(&mut a, 0.5); assert_eq!(told(&mut a).expect("told")["on"]["may"], false);
        for d in [Do::Play, Do::Skip, Do::Seek, Do::Pick(to, Kind::Watch)] { assert!(spot(&a, Act::Show(d)).is_none(), "{size:?}: {d:?}"); } assert!(spot(&a, Act::Show(Do::Go)).is_some()); a.asks(); page(&mut a, json!({ "t": "show", "key": "k1", "do": "pause", "pos": 3.0 })); assert!(asked(&mut a).is_empty(), "nor by way of the player"); page(&mut a, json!({ "t": "show", "key": "k1", "do": "ended" })); assert_eq!(asked(&mut a)[0].3["op"], "ended");
    }
}
#[test] fn the_players_page_is_believed_about_what_is_on_and_nothing_else() {
    let (mut a, to) = here(BOTH[1], json!(["post"])); come(&mut a, to, "yt"); wait(&mut a, 0.3); told(&mut a); a.asks(); let before = format!("{:?}", a.shows_as_they_are());
    for t in ["", "null", "[]", "{}", r#"{"t":"call","id":"x","status":"off"}"#, r#"{"t":"loud","who":["01a-vex"]}"#, r#"{"t":"show"}"#, r#"{"t":"show","key":"other","do":"pause","pos":1}"#, r#"{"t":"show","key":"k1","do":"pause","pos":-4}"#, r#"{"t":"show","key":"k1","do":"pause","pos":1e99}"#, r#"{"t":"show","key":"k1","do":"pause"}"#, r#"{"t":"show","key":"k1","do":"leave"}"#, r#"{"t":"show","key":"k1","is":"<b>"}"#, r#"{"t":"show","key":"k1","do":"duration","d":0}"#] { a.show_said(t); assert!(asked(&mut a).is_empty(), "{t}"); assert_eq!(format!("{:?}", a.shows_as_they_are()), before, "{t}"); }
    assert!(a.together.loud.is_empty()); page(&mut a, json!({ "t": "show", "key": "k1", "is": "broken" })); assert!(words(&mut a).contains("เล่นในแอปไม่ได้")); page(&mut a, json!({ "t": "show", "key": "k1", "is": "blocked" })); assert!(words(&mut a).contains("แตะที่ภาพ")); page(&mut a, json!({ "t": "show", "key": "k1", "do": "pause", "pos": 64.5 })); let c = asked(&mut a); assert_eq!((&c[0].3["op"], &c[0].3["pos"], &c[0].3["key"], &c[0].3["rev"]), (&json!("pause"), &json!(64.5), &json!("k1"), &json!(3)));
    page(&mut a, json!({ "t": "show", "up": true })); assert!(told(&mut a).is_some(), "one that began anew is told all of it");
}
#[test] fn a_video_steps_aside_where_it_is_not_seen_and_the_way_back_is_there() {
    for size in BOTH { for src in ["yt", "ug"] {
        let (mut a, to) = here(size, json!(["post"])); come(&mut a, to, src); wait(&mut a, 0.5); assert_eq!(told(&mut a).expect("told")["at"].is_null(), src == "ug", "a song of UG has no picture that is theirs"); a.act(Act::Tab(Place::Feed)); rest(&mut a); a.frame(); if src == "yt" { assert!(told(&mut a).expect("told")["at"].is_null()); } let w = words(&mut a); assert!(w.contains("Big Buck"), "{size:?} {src}: {w}"); press(&mut a, Act::Show(Do::There)); rest(&mut a); assert_eq!(a.chat, Some(to)); a.act(Act::Show(Do::Sofa(to))); rest(&mut a);
        // something lies over it
        a.act(Act::Card(1)); rest(&mut a); a.frame(); assert!(a.shows.pane.is_none());
    } }
}
#[test] fn it_ends_for_whoever_is_out_of_it() {
    let (mut a, to) = here(BOTH[1], json!(["post"])); come(&mut a, to, "yt"); wait(&mut a, 0.3); let now = a.now(); say(&mut a, "WATCH_UPDATE", json!({ "channelId": TALK, "state": on(9, "yt", "playing", 5.0, now, &["01a-vex"]), "now": now })); assert!(words(&mut a).contains("ดูด้วย"), "another of your machines left"); a.act(Act::Show(Do::Come(to))); let c = asked(&mut a); a.answer(c[0].0, 409, &json!({ "error": { "code": "watch_full", "message": "x" } }).to_string()); assert!(words(&mut a).contains("50 คน")); press(&mut a, Act::Show(Do::Read)); say(&mut a, "CREW_WATCH", json!({ "crewId": "cr-1", "roomId": TALK, "watch": null })); rest(&mut a); assert!(!words(&mut a).contains("Big Buck Bunny") && spot(&a, Act::Show(Do::Sofa(to))).is_some());
    // signed out: nothing is left of it
    come(&mut a, to, "yt"); a.leave(); wait(&mut a, 0.2); assert!(a.on_show().is_none_or(|t| { let t = serde_json::to_value(&t).expect("says it"); t["page"] == false && t["on"].is_null() }));
}
fn wait(a: &mut App, s: f32) { let mut t = 0.0; while t < s { a.tick(0.05); a.frame(); t += 0.05; } }
fn write(a: &mut App, id: &'static str, t: &str) { super::made_things::write(a, id, t); }
/// What went wrong before does not stand in the way of what one can begin.
#[test] fn the_sofa_opens_over_a_word_that_it_is_over() {
    for size in BOTH {
        let (mut a, to) = here(size, json!(["post"])); a.shows.why = Some((TALK.into(), "จบไปแล้ว")); rest(&mut a); assert!(words(&mut a).contains("จบไปแล้ว"));
        press(&mut a, Act::Show(Do::Sofa(to))); rest(&mut a); let w = words(&mut a); assert!(!w.contains("จบไปแล้ว") && w.contains("ดูด้วยกัน") && w.contains("ฟังด้วยกัน"), "{size:?}: {w}");
    }
}
/// A microphone alone looks like recording: what it is is said before anybody presses it.
#[test] fn the_way_in_says_what_it_is() {
    let voice = |to| Act::Be(super::super::together::Do::In(to));
    for size in BOTH {
        let (mut a, to) = here(size, json!(["post"])); a.frame(); assert_eq!(a.sit_key(to, size.0 > 760.0).map(|k| k.1), Some("ทำอะไรด้วยกัน")); come(&mut a, to, "yt"); rest(&mut a); a.frame();
        // something is on, so only talking is left
        if size.0 > 760.0 { assert!(spot(&a, voice(to)).is_some() && a.sit_key(to, true).is_some_and(|k| k.1 == "คุยเสียง")); } else { assert!(spot(&a, voice(to)).is_none(), "no microphone without a word"); press(&mut a, Act::Show(Do::Sofa(to))); rest(&mut a); assert!(words(&mut a).contains("คุยเสียง") && spot(&a, voice(to)).is_some()); }
    }
}
/// Where an app carries no sound yet (Windows), the card in the talk leads to the same place on the website, and offers no door that does not open.
#[test] fn where_it_cannot_be_done_that_is_said() {
    for size in BOTH {
        let (mut a, to) = here(size, json!(["post"])); a.carries(false); a.together.page = false;
        let way = Act::Be(super::super::together::Do::Web(to)); for (src, t) in [("yt", "เข้าไปทางเว็บ"), ("sc", "เข้าไปทางเว็บ")] {
            seen(&mut a, src); let w = words(&mut a); assert!(w.contains("Big Buck Bunny") && w.contains("Vex") && w.contains(t), "{size:?}: {w}");
            for act in [Act::Show(Do::Come(to)), Act::Show(Do::Sofa(to)), Act::Be(super::super::together::Do::In(to))] { assert!(spot(&a, act).is_none(), "{size:?}: {act:?} is offered"); }
        }
        a.asks(); let v = press(&mut a, way.clone()); assert!(v.iter().any(|x| matches!(x, Ask::Open { url } if url.starts_with("https://warren.watsocial.net/app/crew/"))), "{v:?}"); a.carries(true); assert!(!words(&mut a).contains("เข้าไปทางเว็บ"), "{size:?}: whoever can come in is not sent elsewhere");
    }
}
/// On a phone, while somebody writes: the player stays, everything round it goes away and comes back with the keyboard, and what is said can be read.
#[test] fn the_keyboard_leaves_room_for_what_is_said() {
    for (size, keys, safe) in [((375.0, 667.0), 260.0, [20.0, 0.0]), ((402.0, 874.0), 336.0, [62.0, 34.0])] { for src in ["yt", "ug", "sc", "sp"] {
        let (mut a, to) = here(size, json!(["post"])); a.resize(size.0, size.1, 2.0, safe); a.fingers(true); for (k, t) in ["ใครอยู่บ้าง", "ตอนนี้ถึงไหนแล้ว", "ต้นไม้นั่นวาดสวยมาก", "เดี๋ยวนกมา"].iter().enumerate() { let who = [("01a-vex", "Vex"), ("01a-nan", "Nan")][k % 2]; let (id, by, when) = (format!("0190dddd-0000-7000-8000-00000000000{k}"), person(who.0, who.1), MS + k as i64 * 1000); say(&mut a, "MESSAGE_CREATE", json!({ "id": id, "channelId": TALK, "authorId": who.0, "by": { "user": by }, "content": t, "createdAt": when })); } come(&mut a, to, src); rest(&mut a);
        let seen = |a: &mut App| { a.frame(); let foot = a.field.as_ref().map_or(0.0, |f| f.y); (words(a).split(" | ").filter(|t| !t.contains(" / 10:00")).collect::<Vec<_>>().join(" | "), a.shows.pane, foot) }; let (before, pane, _) = seen(&mut a); assert!(before.contains("ออกจากตรงนี้"), "{src}: {before}");
        a.is_typing(true); let mut was = f32::MAX; for n in 1..=20 { a.keyboard(keys * n as f32 / 20.0); a.tick(1.0 / 60.0); a.frame(); if let Some((q, _)) = a.shows.pane { assert!(q[1] <= was + 0.5 && q[3] >= if src == "yt" { 195.0 } else { 80.0 }, "{size:?} {src}: {q:?} after {was}"); was = q[1]; } } rest(&mut a);
        let (w, low, foot) = seen(&mut a); assert!(!w.contains("ออกจากตรงนี้"), "{size:?} {src}: {w}"); if src == "yt" { let q = low.expect("it is still seen").0; assert!(q[2] >= 200.0 && q[3] >= 200.0 && q[0] == 0.0 && q[2] == size.0, "{q:?}"); }
        let head = low.map_or(a.top + 54.0 + 52.0, |p| p.0[1] + p.0[3]); let room = foot - 10.0 - head; println!("{size:?} {src}: {room} left"); assert!(room > 110.0, "{size:?} {src}: {room}");
        // the last three can be read
        for t in ["ตอนนี้ถึงไหนแล้ว", "ต้นไม้นั่นวาดสวยมาก", "เดี๋ยวนกมา"] { let q = a.spoken().into_iter().find(|s| s.kind == "message" && s.words.contains(t)).unwrap_or_else(|| panic!("{size:?} {src}: {t} is not there")).at; assert!(q[1] >= head - 1.0 && q[1] + q[3] <= foot, "{size:?} {src}: {t} at {q:?}, between {head} and {foot}"); }
        a.is_typing(false); for n in 1..=20 { a.keyboard(keys * (1.0 - n as f32 / 20.0)); a.tick(1.0 / 60.0); a.frame(); } rest(&mut a); let (after, back, _) = seen(&mut a); assert_eq!((after, back), (before, pane), "{size:?} {src}: all of it is back");
    } }
}
#[test] fn at_its_end_it_can_be_played_again() {
    for size in BOTH {
        let (mut a, to) = here(size, json!(["post"])); come(&mut a, to, "ug"); let i = me(&a); let now = a.now(); say(&mut a, "WATCH_UPDATE", json!({ "channelId": TALK, "state": on(4, "ug", "ended", 600.0, now, &["01a-vex", &i]), "now": now })); rest(&mut a);
        let w = words(&mut a); assert!(w.contains("จบแล้ว") && w.contains("เล่นอีกครั้ง") && w.contains("เลือกอันใหม่") && !w.contains("หยุดให้ทุกคน"), "{size:?}: {w}"); let c = does(&mut a, Act::Show(Do::Play)); assert_eq!((&c[0].3["op"], &c[0].3["pos"]), (&json!("play"), &json!(0.0)));
    }
}

/// What went over the line that is open: which of the things that were done, and what it was.
fn line(a: &mut App) -> Vec<(i64, Value)> { a.asks().iter().filter_map(|x| if let Ask::Tell { text } = x { let v: Value = serde_json::from_str(text).expect("says it"); (v["op"] == "WATCH").then(|| { assert_eq!(v["d"]["c"], TALK); (v["d"]["n"].as_i64().expect("which"), v["d"]["b"].clone()) }) } else { None }).collect() }
/// At a song somebody else put on, with a line that takes what is pressed. The page of the players has asked what time the server has: it is 5 s ahead, and a word of it takes 40 ms.
fn at_a_song(who: &[&str], need: i64) -> (App, String) {
    let (mut a, to) = here(BOTH[0], json!(["post"])); a.net.ops.push("WATCH".into()); come(&mut a, to, "ug"); page(&mut a, json!({ "t": "show", "skew": 5_000 })); let i = me(&a); let mut all = who.to_vec(); all.push(&i); let now = a.now() + 5_000; let mut v = on(4, "ug", "playing", 60.0, now - 1_000, &all); for w in who { v["peers"][*w] = json!({ "need": need }); }
    for _ in 0..3 { let now = a.now() + 5_000 - 40; say(&mut a, "WATCH_UPDATE", json!({ "channelId": TALK, "state": v, "now": now })); } told(&mut a); a.asks(); (a, i)
}
#[test] fn what_is_pressed_is_so_here_at_once_and_nobody_waits_for_the_answer() {
    let (mut a, i) = at_a_song(&["01a-vex"], 300); let all = ["01a-vex", i.as_str()]; a.act(Act::Show(Do::Play)); let c = line(&mut a); assert!(c.len() == 1 && c[0].1["op"] == "pause", "over the line, and once: {c:?}"); let (n, p) = (c[0].0, c[0].1["pos"].as_f64().expect("where")); assert_eq!(told(&mut a).expect("told")["on"]["status"], "paused"); assert!(asked(&mut a).is_empty());
    // meanwhile somebody else did something, before the server heard of this: it does not start again here for a moment
    let now = a.now() + 5_000; say(&mut a, "WATCH_UPDATE", json!({ "channelId": TALK, "state": on(5, "ug", "playing", 90.0, now, &all), "now": now })); let t = told(&mut a); assert!(t.is_none_or(|t| t["on"]["status"] == "paused"));
    // what the server made of both is how it is
    say(&mut a, "WATCH_DID", json!({ "channelId": TALK, "n": n, "now": now, "state": on(6, "ug", "paused", 90.2, now, &all), "inside": true })); let t = told(&mut a).expect("told"); assert_eq!((&t["on"]["status"], &t["on"]["pos"]), (&json!("paused"), &json!(90.2)), "not at {p}");
    // it is not to be: then it is as it was, and why is said
    a.act(Act::Show(Do::Play)); let c = line(&mut a); assert_eq!(told(&mut a).expect("told")["on"]["status"], "playing"); say(&mut a, "WATCH_DID", json!({ "channelId": TALK, "n": c[0].0, "now": now, "no": "rate_limited" })); assert_eq!(told(&mut a).expect("told")["on"]["status"], "paused"); assert!(a.notice.as_ref().is_some_and(|n| n.0.contains("ถี่ไปหน่อย")));
}
/// Everybody begins in the same moment: when the slowest of the others can, or one's own player if that takes longer. With nobody else there that is as soon as it is heard.
#[test] fn it_goes_on_when_the_slowest_can_and_not_later() {
    for (who, need, begins, lead) in [(&["01a-vex", "01a-nan"][..], 300, 65, 340), (&["01a-vex"][..], 100, 380, 380), (&[][..], 0, 0, 0), (&[][..], 0, 65, 65)] {
        let (mut a, i) = at_a_song(who, need); page(&mut a, json!({ "t": "show", "key": "k1", "ready": true, "need": 90, "begins": begins })); a.asks(); let mut all = who.to_vec(); all.push(&i); let now = a.now() + 5_000; let mut v = on(5, "ug", "paused", 70.0, now, &all); for w in who { v["peers"][*w] = json!({ "need": need }); } say(&mut a, "WATCH_UPDATE", json!({ "channelId": TALK, "state": v, "now": now - 40 })); told(&mut a);
        a.act(Act::Show(Do::Play)); let c = line(&mut a); let now = a.now() + 5_000; assert_eq!((&c[0].1["op"], &c[0].1["pos"], &c[0].1["rev"]), (&json!("play"), &json!(70.0), &json!(5))); assert_eq!(c[0].1["at"], json!(now + lead), "with {} others", who.len()); let t = told(&mut a).expect("told"); assert_eq!((&t["on"]["at"], &t["on"]["alone"], &t["skew"]), (&json!(now + lead), &json!(who.is_empty()), &json!(5_000)), "one's own player hears of the same moment");
    }
}
#[test] fn an_answer_that_does_not_come_is_asked_for_once_more() {
    let (mut a, _) = at_a_song(&["01a-vex"], 300); a.act(Act::Show(Do::Play)); let c = line(&mut a); assert_eq!(told(&mut a).expect("told")["on"]["status"], "paused"); wait(&mut a, 2.2); assert!(asked(&mut a).is_empty()); wait(&mut a, 0.6); let d = asked(&mut a); assert!(d.len() == 1 && d[0].1 == "POST" && d[0].3 == c[0].1, "the same, by a request: {d:?}"); assert!(words(&mut a).contains("เล่นให้ทุกคน")); wait(&mut a, 4.0); assert!(asked(&mut a).is_empty(), "and not again");
    // no net at all: it is as the others have it, and that is said
    a.answer(d[0].0, 0, ""); assert_eq!(told(&mut a).expect("told")["on"]["status"], "playing"); assert!(a.notice.as_ref().is_some_and(|n| n.0.contains("ต่อเน็ตไม่ติด")));
    // where there is no such line it is a request from the start
    a.net.ops.clear(); let c = does(&mut a, Act::Show(Do::Play)); assert_eq!(c[0].3["op"], "pause");
}
/// Something new begins when everybody has it. The next one is on here as soon as it is pressed, and what was on can be had back for a while.
#[test] fn the_next_one_waits_for_everybody_and_not_for_a_count() {
    for alone in [false, true] {
        let who: &[&str] = if alone { &[] } else { &["01a-vex"] }; let (mut a, i) = at_a_song(who, 300); let mut all = who.to_vec(); all.push(&i); let now = a.now() + 5_000; let next = |rev: i64| { let mut v = on(rev, "ug", "playing", 60.0, now, &all); v["queue"] = json!([clip("k2", "ug", "Second song")]); v }; say(&mut a, "WATCH_UPDATE", json!({ "channelId": TALK, "state": next(5), "now": now })); told(&mut a);
        a.act(Act::Show(Do::Skip)); let c = line(&mut a); assert_eq!((&c[0].1["op"], &c[0].1["key"]), (&json!("next"), &json!("k1"))); let t = told(&mut a).expect("told"); assert_eq!((&t["on"]["key"], &t["on"]["gathers"], &t["on"]["pos"]), (&json!("k2"), &json!(true), &json!(0.0))); let w = words(&mut a); assert!(w.contains(if alone { "กำลังโหลด..." } else { "รอทุกคนโหลด" }) && w.contains("เอาอันเดิมกลับ"), "{w}");
        // the server's word on it is the same: it is not skipped twice
        let mut v = on(6, "ug", "playing", 0.0, now + 4_000, &all); v["video"] = clip("k2", "ug", "Second song"); v["gathers"] = json!(true); v["undo"] = json!({ "title": "Big Buck Bunny", "until": now + 4_000 }); say(&mut a, "WATCH_UPDATE", json!({ "channelId": TALK, "state": v, "now": now })); assert!(told(&mut a).is_none_or(|t| t["on"]["key"] == "k2")); say(&mut a, "WATCH_DID", json!({ "channelId": TALK, "n": c[0].0, "now": now, "state": v, "inside": true })); told(&mut a); a.asks();
        // one's own player has it
        let at = now + 400; page(&mut a, if alone { json!({ "t": "show", "key": "k2", "ready": true, "need": 90, "at": at }) } else { json!({ "t": "show", "key": "k2", "ready": true, "need": 90 }) }); let c = line(&mut a); assert_eq!((&c[0].1["op"], &c[0].1["ready"], &c[0].1["need"]), (&json!("me"), &json!("k2"), &json!(90.0))); let t = told(&mut a);
        if alone { let t = t.expect("told"); assert_eq!((&t["on"]["gathers"], &t["on"]["at"]), (&json!(false), &json!(at)), "it goes: there is nobody to wait for"); } else { assert!(t.is_none_or(|t| t["on"]["gathers"] == true)); v["rev"] = json!(7); v["gathers"] = json!(false); v["at"] = json!(at); say(&mut a, "WATCH_UPDATE", json!({ "channelId": TALK, "state": v, "now": now })); assert_eq!(told(&mut a).expect("told")["on"]["at"], json!(at)); }
        let w = words(&mut a); assert!(!w.contains("รอทุกคนโหลด") && w.contains("เอาอันเดิมกลับ"), "it can still be had back: {w}"); wait(&mut a, 4.5); assert!(!words(&mut a).contains("เอาอันเดิมกลับ"));
    }
}

#[test] fn how_loud_it_is_is_everybodys_own() {
    for size in BOTH { for src in ["yt", "ug"] {
        let (mut a, to) = here(size, json!(["post"])); come(&mut a, to, src); assert_eq!(told(&mut a).expect("told")["vol"], json!(100)); a.asks();
        let c = does(&mut a, Act::Show(Do::Hush)); assert!(c.is_empty(), "{size:?}: the others hear nothing of it: {c:?}"); assert_eq!(told(&mut a).expect("told")["vol"], json!(0)); assert!(words(&mut a).contains("เปิดเสียง")); does(&mut a, Act::Show(Do::Hush)); assert_eq!(told(&mut a).expect("told")["vol"], json!(100));
        let soft = spot(&a, Act::Show(Do::Soft)); assert_eq!(soft.is_some(), size.0 > 760.0, "a phone has keys of its own for it"); if soft.is_none() { continue; }
        let l = a.shows.soft; tap(&mut a, l[0] + l[2] * 0.4, l[1] + 2.0); let v = told(&mut a).expect("told")["vol"].as_u64().expect("a number"); assert!((37..=43).contains(&v), "{size:?}: {v}"); assert!(asked(&mut a).is_empty(), "nor of that"); assert!((57..=63).contains(&a.house.softer), "kept for the next time");
        does(&mut a, Act::Show(Do::Hush)); let l = a.shows.soft; tap(&mut a, l[0] + l[2], l[1] + 2.0); assert_eq!(told(&mut a).expect("told")["vol"], json!(100), "whoever moves it wants to hear it");
    } }
}
#[test] fn a_film_can_have_the_whole_window() {
    let (mut a, to) = here(BOTH[0], json!(["post"])); come(&mut a, to, "yt"); let small: Vec<f32> = serde_json::from_value(told(&mut a).expect("told")["at"].clone()).expect("somewhere"); a.asks(); let first = press(&mut a, Act::Show(Do::Large)); assert!(calls(&first).is_empty(), "for oneself alone"); a.frame(); let mut now = first; now.extend(a.asks()); assert_eq!(now.iter().filter(|x| matches!(x, Ask::Whole { on: true })).count(), 1, "the whole screen, asked for once"); rest(&mut a);
    let big: Vec<f32> = serde_json::from_value(told(&mut a).expect("told")["at"].clone()).expect("somewhere"); assert!(big[2] > small[2] * 1.5 && big[2] > 1100.0 && big[0] >= 0.0 && big[1] >= 0.0 && big[0] + big[2] <= 1470.0 && big[1] + big[3] <= 849.0, "{small:?} {big:?}"); let w = words(&mut a); assert!(!w.contains("แก๊ง |") && w.contains("หยุดให้ทุกคน") && w.contains("ย่อกลับ"), "{w}");
    for h in a.hits.iter().filter(|h| !matches!(h.act, Act::Panel | Act::Pane(_) | Act::Nothing)) { let d = [(h.c[0] - big[0] - big[2] / 2.0).abs(), (h.c[1] - big[1] - big[3] / 2.0).abs()]; assert!(d[0] >= big[2] / 2.0 + h.half[0] - 1.0 || d[1] >= big[3] / 2.0 + h.half[1] - 9.0, "{:?} lies on the player", h.act); }
    a.asks(); a.key("escape"); a.frame(); assert!(a.asks().contains(&Ask::Whole { on: false })); rest(&mut a); assert!(a.takes_all().is_none() && a.in_show(to), "it goes on where it was"); let back: Vec<f32> = serde_json::from_value(told(&mut a).expect("told")["at"].clone()).expect("somewhere"); assert_eq!(small, back);
    // the system's own way out of it is a way out of it here too, and does nothing where nothing is large
    does(&mut a, Act::Show(Do::Large)); rest(&mut a); a.key("small"); rest(&mut a); assert!(a.takes_all().is_none()); a.key("small"); rest(&mut a); assert!(a.in_show(to));
    // whoever is called, or leaves, has the app back; the next film begins small
    does(&mut a, Act::Show(Do::Large)); rest(&mut a); does(&mut a, Act::Show(Do::Go)); rest(&mut a); assert!(a.takes_all().is_none() && !a.shows.large);
    // a song has nothing to show in the whole window
    let (mut a, to) = here(BOTH[0], json!(["post"])); come(&mut a, to, "ug"); a.frame(); assert!(spot(&a, Act::Show(Do::Large)).is_none());
}
#[test] fn a_phone_laid_on_its_side_shows_the_film() {
    let (mut a, to) = here(BOTH[1], json!(["post"])); a.touch.on = true; come(&mut a, to, "yt"); assert!(a.takes_all().is_none()); /* (what its shell gives it there, without the camera and the round corners; and all of it, where there are none) */ a.resize(750.0, 402.0, 3.0, [0.0, 21.0]); rest(&mut a); assert_eq!(a.takes_all(), Some(to)); a.resize(874.0, 402.0, 3.0, [0.0, 21.0]); rest(&mut a); assert_eq!(a.takes_all(), Some(to)); let at: Vec<f32> = serde_json::from_value(told(&mut a).expect("told")["at"].clone()).expect("somewhere"); assert!(at[3] >= 300.0 && at[1] >= 0.0 && at[1] + at[3] <= 402.0, "{at:?}"); assert!(words(&mut a).contains("หยุดให้ทุกคน"));
    a.resize(402.0, 874.0, 3.0, [62.0, 34.0]); rest(&mut a); assert!(a.takes_all().is_none() && a.in_show(to), "and upright the talk is there again");
}

/// While something is on, whoever is there can let things go for everybody to see. Emoji are everybody's; a photograph is seen by the others when whoever let it go has the card.
#[test] fn what_is_let_go_while_something_is_on_is_seen_by_everybody() {
    use super::super::{member, rise}; let first = rise::TOSS.len(); let burst = |v: &[Ask]| calls(v).into_iter().filter(|c| c.2.ends_with("/burst")).collect::<Vec<_>>();
    for size in BOTH {
        let (mut a, to) = here(size, json!(["post"])); come(&mut a, to, "ug"); assert!(spot(&a, Act::Show(Do::Toss(0))).is_none(), "{size:?}: it is out when it is asked for"); press(&mut a, Act::Show(Do::Tray)); rest(&mut a);
        for k in 0..first + rise::REAL.len() { let [x, y] = spot(&a, Act::Show(Do::Toss(k))).unwrap_or_else(|| panic!("{size:?} {k}")); assert!(x > 0.0 && x < size.0 && y > a.safe[0] && y < size.1); } let w = words(&mut a); assert!(w.contains("ปา 🖤") && w.contains("ปา กุหลาบ"), "{size:?}: {w}");
        let run = |a: &mut App, k: usize| { a.asks(); a.act(Act::Show(Do::Toss(k))); let mut v = a.asks(); for _ in 0..30 { a.tick(0.05); v.extend(a.asks()); } a.frame(); v };
        let c = burst(&run(&mut a, 4)); assert_eq!((c.len(), &c[0].3), (1, &json!({ "emoji": "🔥", "n": 1 }))); assert_eq!(c[0].2, format!("/api/channels/{TALK}/burst"));
        // to try it is free: it goes up here, and nowhere else
        let v = run(&mut a, first); assert!(burst(&v).is_empty() && !a.rise.up.is_empty(), "{size:?}"); assert!(a.notice.as_ref().is_some_and(|n| n.0.contains("บัตรสมาชิก")));
        a.act(Act::Member(member::Do::Take)); let c = burst(&run(&mut a, first)); assert_eq!(c[0].3, json!({ "emoji": "🌹", "photo": "rose", "n": 1 }));
        // held, they pour, and are told gathered
        let at = spot(&a, Act::Show(Do::Toss(first + 1))).expect("the moon"); a.asks(); a.down(at[0], at[1]); let mut v = vec![]; for _ in 0..40 { a.tick(0.05); v.extend(a.asks()); } a.up(); for _ in 0..30 { a.tick(0.05); v.extend(a.asks()); } let c = burst(&v); let n: u64 = c.iter().map(|c| c.3["n"].as_u64().unwrap()).sum(); assert!(n > 8 && c.len() <= 4 && c.iter().all(|c| c.3["photo"] == "moon"), "{size:?}: {c:?}");
        // and those of the others: the photograph where it is known, and nothing where it is not one
        for _ in 0..90 { a.tick(0.05); } assert!(a.rise.up.is_empty()); say(&mut a, "BURST", json!({ "channelId": TALK, "userId": "01a-vex", "emoji": "🌹", "photo": "rose", "n": 2 })); assert_eq!(a.rise.up.len(), 2); a.tick(0.1); a.frame(); assert!(a.photos.iter().any(|p| p == "era/rose.png")); say(&mut a, "BURST", json!({ "channelId": TALK, "userId": "01a-vex", "emoji": "💀", "photo": "../x", "n": 1 })); assert_eq!(a.rise.up.len(), 3);
        // it is gone with what was on
        press(&mut a, Act::Show(Do::Go)); rest(&mut a); assert!(spot(&a, Act::Show(Do::Toss(0))).is_none());
    }
}
/// A photograph of a thing is drawn in the shape it has, wherever it stands: it is never cut to a square.
#[test] fn a_thing_keeps_its_shape() {
    let (mut a, to) = here(BOTH[0], json!(["post"])); come(&mut a, to, "ug"); press(&mut a, Act::Show(Do::Tray)); rest(&mut a); let k = a.photos.iter().position(|p| p == "era/parfait.png").expect("asked for"); a.got(Pic::Photo(k as u32), 220.0, 479.0);
    let s = a.frame(); let v: Vec<_> = s.iter().flat_map(|s| &s.items).filter(|i| i.pic == Pic::Photo(k as u32)).collect(); assert!(!v.is_empty()); for i in v { let r = i.quad.b[0] / i.quad.b[1]; assert!((r - 220.0 / 479.0).abs() < 0.02, "{r}"); }
}

/// Where nobody has said anything yet, what can be done without saying anything stands there, until somebody speaks.
#[test] fn a_quiet_talk_offers_what_needs_no_words() {
    for size in BOTH {
        let (mut a, to) = here(size, json!(["post"])); assert!(a.can_put(to)); a.house.talk_mut(to).clear(); a.net.whole.insert(to); a.web.rev += 1; rest(&mut a); let listen = Act::Show(Do::Pick(to, Kind::Listen)); let w = words(&mut a); assert!(w.contains("ไม่ต้องทักก่อนก็ได้"), "{size:?}: {:?} {w}", a.net_awaits(to)); assert!(spot(&a, listen).is_some() && spot(&a, Act::Show(Do::Pick(to, Kind::Watch))).is_some(), "{size:?}");
        a.house.talk_mut(to).push(Msg { id: "m1".into(), by: "01a-vex".into(), text: "หวัดดี".into(), when: MS, ..Msg::default() }); a.web.rev += 1; rest(&mut a); assert!(!words(&mut a).contains("ไม่ต้องทักก่อนก็ได้") && spot(&a, listen).is_none(), "{size:?}");
    }
}
