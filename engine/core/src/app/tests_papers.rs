//! Clips and files where one talks: sent, received, opened, heard, kept.
use super::{with_somebody::*, *};
use super::super::{clip, papers};

fn ups(asks: &[Ask]) -> Vec<(u32, String, Option<String>)> { asks.iter().filter_map(|x| if let Ask::Upload { id, kind, key, name, .. } = x { assert_eq!(kind, "attachment"); Some((*id, key.clone(), name.clone())) } else { None }).collect() }
fn said(asks: &[Ask]) -> Option<(u32, Value)> { calls(asks).into_iter().find(|c| c.1 == "POST" && c.2.ends_with("/messages")).map(|c| (c.0, c.3)) }
fn attached(id: &str, all: Value) -> Value { json!({ "id": id, "channelId": "c-vex", "authorId": "01a-vex", "content": "", "createdAt": MS + 5, "attachments": all }) }

#[test] fn a_clip_goes_up_before_its_still_and_is_one_message() {
    for size in BOTH {
        let (mut a, to) = with_vex(size); assert_eq!(a.film_long(), 60.0); press(&mut a, Act::Attach); a.photos_coming(1); a.clip_coming(); a.add_clip("my-1", 0.5625, 42.0, "my-1.mp4", true); rest(&mut a); assert_eq!(a.laid[&to].len(), 1, "{size:?}"); assert!(a.notice.as_ref().is_some_and(|n| n.0 == "เอามา 1 นาทีแรก")); a.asks();
        a.typed("ดูนี่", true); let u = ups(&a.asks()); assert_eq!((u.len(), u[0].1.as_str(), &u[0].2), (1, "my-1.mp4", &None)); a.answer(u[0].0, 200, r#"{"upload":{"id":"film"}}"#); let v = a.asks(); assert!(said(&v).is_none()); let u = ups(&v); assert_eq!(u[0].1, "my-1"); a.answer(u[0].0, 200, r#"{"upload":{"id":"still"}}"#); let (n, b) = said(&a.asks()).expect("said"); assert_eq!((&b["attachmentIds"], &b["stills"], &b["content"]), (&json!(["film"]), &json!({ "film": "still" }), &json!("ดูนี่")));
        a.answer(n, 200, &json!({ "message": { "id": "0190aaaa-0000-7000-8000-000000000009", "createdAt": MS + 9 } }).to_string()); rest(&mut a); let m = a.house.talk(to).last().unwrap(); assert_eq!((m.state, m.text.as_str()), (State::Said, "ดูนี่"));
    }
}
#[test] fn a_clip_somebody_sent_plays_where_it_is() {
    let (mut a, to) = with_vex(BOTH[1]); say(&mut a, "MESSAGE_CREATE", attached("0190aaaa-0000-7000-8000-000000000003", json!([{ "url": "/media/u/v/a.mp4", "filename": "a.mp4", "contentType": "video/mp4", "size": 9, "seconds": 75.2, "still": { "uploadId": "s", "url": "/media/u/v/s.jpg", "width": 720, "height": 1280 } }]))); rest(&mut a); let p = a.house.talk(to).last().unwrap().photo.clone().expect("its still"); assert_eq!((clip::shape(&p), clip::film(&p)), (Some(0.5625), Some((75.2, "/media/u/v/a.mp4")))); assert_eq!(a.last(to).0, "ส่งคลิป"); for _ in 0..60 { a.tick(0.02); a.frame(); } assert_eq!(a.clip().map(|c| (c.url, c.loud)), Some(("/media/u/v/a.mp4".into(), false))); press(&mut a, Act::Loud); assert!(a.clip().unwrap().loud);
    let Pic::Photo(n) = a.pic(&p) else { panic!() }; press(&mut a, Act::Peek(n)); let asks = press(&mut a, Act::Take(n)); assert!(asks.contains(&Ask::Paper { url: "/media/u/v/a.mp4".into(), name: "warren.mp4".into(), keep: true }), "the clip and not its still");
}
#[test] fn a_photo_can_be_had_whole() { let (mut a, _) = with_vex(BOTH[0]); say(&mut a, "MESSAGE_CREATE", attached("0190aaaa-0000-7000-8000-000000000003", json!([{ "url": "/media/u/v/a.jpg", "contentType": "image/jpeg", "width": 3000, "height": 2000 }]))); rest(&mut a); let Pic::Photo(n) = a.pic("/media/u/v/a.jpg?w=640#1.5000") else { panic!() }; press(&mut a, Act::Peek(n)); let asks = press(&mut a, Act::Take(n)); assert!(asks.contains(&Ask::Paper { url: "/media/u/v/a.jpg".into(), name: "warren.jpg".into(), keep: true }), "{asks:?}"); }
#[test] fn a_file_is_sent_under_its_own_name() {
    for size in BOTH {
        let (mut a, to) = with_vex(size); let asks = press(&mut a, Act::Attach); assert!(asks.iter().any(|x| matches!(x, Ask::Pick { files: true, .. })), "{size:?}"); a.photos_coming(2); a.add_paper("my-7.pdf", "การบ้าน.pdf", "application/pdf", 2_500_000); a.add_paper("my-8.zip", "ใหญ่.zip", "application/zip", 26 << 20); rest(&mut a); assert_eq!(a.laid[&to].len(), 1); assert!(a.notice.as_ref().is_some_and(|n| n.0.contains("25 MB"))); a.asks();
        press(&mut a, Act::Send); let m = a.house.talk(to).last().unwrap().clone(); assert_eq!((m.photo.as_deref(), m.paper.as_ref().map(|p| p.name.as_str())), (None, Some("การบ้าน.pdf"))); assert_eq!(a.last(to).0, "คุณ: ส่งไฟล์"); assert!(a.saved().contains(r#""paper":{"name":"การบ้าน.pdf""#), "it is there after the app was closed");
    }
    let (mut a, _) = with_vex(BOTH[0]); a.add_paper("my-7.pdf", "a.pdf", "application/pdf", 9); a.asks(); a.act(Act::Send); let u = ups(&a.asks()); assert_eq!((u[0].1.as_str(), u[0].2.as_deref()), ("my-7.pdf", Some("a.pdf"))); a.answer(u[0].0, 200, r#"{"upload":{"id":"up"}}"#); let b = said(&a.asks()).unwrap().1; assert_eq!(b["attachmentIds"], json!(["up"])); assert!(b["stills"].is_null());
    let (mut a, to) = with_vex(BOTH[0]); a.add_paper("my-9.wav", "demo.wav", "audio/wav", 9); a.asks(); a.act(Act::Send); let u = ups(&a.asks()); a.answer(u[0].0, 200, r#"{"upload":{"id":"up"}}"#); let n = said(&a.asks()).unwrap().0; a.answer(n, 200, &json!({ "message": { "id": "0190aaaa-0000-7000-8000-000000000009", "createdAt": MS + 9, "attachments": [{ "seconds": 8.0 }] } }).to_string()); assert_eq!(a.house.talk(to).last().and_then(|m| m.paper.as_ref()).map(|p| p.long), Some(8.0));
}
#[test] fn a_file_that_came_is_opened_kept_or_heard() {
    for size in BOTH {
        let (mut a, to) = with_vex(size); say(&mut a, "MESSAGE_CREATE", attached("0190aaaa-0000-7000-8000-000000000003", json!([{ "url": "/media/u/v/a.pdf", "filename": "ตาราง.pdf", "contentType": "application/pdf", "size": 2048 }, { "url": "/media/u/v/b.mp3", "filename": "demo.mp3", "contentType": "audio/mpeg", "size": 5_000_000 }]))); rest(&mut a); let n = a.house.talk(to).len(); assert_eq!(n, 4, "each by itself"); assert!(a.spoken().iter().any(|s| s.words.contains("ตาราง.pdf 2 KB")), "{size:?}");
        let asks = press(&mut a, Act::Paper(to, 2)); assert!(asks.contains(&Ask::Paper { url: "/media/u/v/a.pdf".into(), name: "ตาราง.pdf".into(), keep: false })); let asks = press(&mut a, Act::Fetch(to, 2)); assert!(asks.contains(&Ask::Paper { url: "/media/u/v/a.pdf".into(), name: "ตาราง.pdf".into(), keep: true })); a.paper_is(1); assert!(a.notice.is_some());
        // a song is heard right there, and quiet when one goes
        let asks = press(&mut a, Act::Paper(to, 3)); assert!(asks.contains(&Ask::Song { url: "/media/u/v/b.mp3".into(), play: true, at: 0.0 }), "{asks:?}"); a.song(3.0, 60.0, true); rest(&mut a); assert!(a.tune.playing); let asks = press(&mut a, Act::Paper(to, 3)); assert!(asks.contains(&Ask::Song { url: "/media/u/v/b.mp3".into(), play: false, at: 3.0 })); let asks = press(&mut a, Act::Paper(to, 3)); assert!(asks.contains(&Ask::Song { url: "/media/u/v/b.mp3".into(), play: true, at: 3.0 }), "it goes on from there");
    }
}
#[test] fn under_a_post_stands_a_picture_and_nothing_else() { let mut a = inside(); a.house.posts.push(Post { id: "0190bbbb-0000-7000-8000-000000000001".into(), by: "01a-vex".into(), text: "ดู".into(), when: MS, ..Post::default() }); let k = a.house.posts.len() - 1; a.act(Act::Post(k)); rest(&mut a); a.live = "note"; let to = a.taker().expect("under it"); a.add_clip("my-1", 1.0, 3.0, "my-1.mp4", false); a.add_paper("my-7.pdf", "a.pdf", "application/pdf", 9); assert!(a.laid.get(&to).is_none_or(Vec::is_empty)); assert_eq!(a.film_long(), 60.0); }
#[test] fn what_the_sample_shows_is_no_key_of_a_file() { assert!(papers::of("kittie").is_none() && clip::own_film("my-1#1.0").is_none() && clip::own_film("my-1#1.0~3.0~my-1.mp4") == Some("my-1.mp4")); }
#[test] fn what_is_sent_in_one_go_lies_on_one_plate() {
    let file = |n: &str, kind: &str, more: Value| { let mut v = json!({ "url": format!("/media/u/v/{n}"), "filename": n, "contentType": kind, "size": 2048 }); for (k, x) in more.as_object().unwrap() { v[k] = x.clone(); } v };
    for size in BOTH {
        let (mut a, to) = with_vex(size); say(&mut a, "MESSAGE_CREATE", attached("0190aaaa-0000-7000-8000-000000000003", json!([file("a.pdf", "application/pdf", json!({})), file("b.mp3", "audio/mpeg", json!({ "seconds": 200.4 })), file("รายงานกลุ่มวิชาสังคมศึกษาฉบับสุดท้ายจริงๆแล้วรวมภาคผนวกกับรูปทั้งหมดที่ถ่ายมาจากทริปเชียงใหม่ปีที่แล้ว_final_v7.pdf", "application/pdf", json!({}))]))); rest(&mut a);
        let at = |a: &App, k: usize| a.hits.iter().find(|h| h.act == Act::Paper(to, k)).map(|h| [h.c[0] - h.half[0], h.c[1] - h.half[1], h.half[0] * 2.0, h.half[1] * 2.0]).expect("a row"); let (one, two, three) = (at(&a, 2), at(&a, 3), at(&a, 4)); assert!((one[1] + one[3] - two[1]).abs() < 0.1 && (two[1] + two[3] - three[1]).abs() < 0.1, "nothing between them: {one:?} {two:?} {three:?}"); assert!(three[3] > one[3] + 10.0, "a long name has a second line");
        // of a sound it is said how long it is
        assert!(a.spoken().iter().any(|s| s.words.contains("b.mp3 3:20")), "{size:?}"); assert!((a.house.talk(to)[3].paper.as_ref().unwrap().long - 200.4).abs() < 0.01);
        // something said to the first takes it off the plate
        a.house.talk_mut(to)[2].marks.push(Mark { e: "\u{2764}\u{fe0f}".into(), n: 1, me: false }); a.frame(); let (one, two) = (at(&a, 2), at(&a, 3)); assert!(two[1] - one[1] - one[3] > 10.0);
    }
}
