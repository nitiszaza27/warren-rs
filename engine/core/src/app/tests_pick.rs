//! Every emoji, GIFs, marks, and changing what was said.
use super::*;
use super::super::{clip, pick::{self, found, place, For, Tab, Do as Put}};

use super::with_somebody::*;
fn open_pick(at: For, tab: Tab) -> Act { Act::Pick(Put::Open(at, tab)) }
fn gif(n: usize) -> Value { json!({ "id": format!("g{n}"), "title": format!("cat {n}"), "mp4": format!("https://media1.giphy.com/media/g{n}/giphy.mp4?cid=1"), "animated": "x", "still": format!("https://media1.giphy.com/media/g{n}/200w_s.gif"), "width": 480, "height": 270 + n * 10 }) }
#[test] fn emoji_are_found_by_what_people_call_them() {
    assert!(pick::all().len() > 1800); for (q, e) in [("หัวเราะ", "😂"), ("ร้องไห้", "😭"), ("heart", "❤️"), ("skull", "💀"), ("crying", "😭"), ("ไทย", "🇹🇭"), ("thai", "🇹🇭"), ("ชานม", "🧋"), ("แมว", "🐱"), (":fire:", "🔥"), ("😎", "😎"), ("หัวใจดำ", "🖤"), ("black heart", "🖤")] { assert!(found(q).iter().take(12).any(|x| *x == e), "{q}: {:?}", found(q).into_iter().take(12).collect::<Vec<_>>()); }
    assert_eq!((found("ไฟ")[0], found("fire")[0]), ("🔥", "🔥"), "Return takes the first"); assert!(found("").is_empty() && found("   ").is_empty() && found("ฟฟฟฟฟฟ").is_empty()); let mut a = found("หัวใจ"); let n = a.len(); a.sort(); a.dedup(); assert_eq!(a.len(), n, "each once");
}
#[test] fn every_emoji_is_a_picture_by_itself() { for o in pick::all() { assert_eq!(crate::text::only_emoji(o.e), Some(1), "{} {:?}", o.e, o.e.chars().map(|c| format!("{:x}", c as u32)).collect::<Vec<_>>()); } }
#[test] fn one_is_looked_for_put_among_the_words_and_there_first_the_next_time() {
    for size in BOTH {
        let (mut a, to) = with_vex(size); let at = For::Talk(to); press(&mut a, open_pick(at, Tab::Emoji)); assert!(a.picking()); a.live = "emoji"; a.frame(); a.typed("กะโหลก", false); rest(&mut a); press(&mut a, Act::Pick(Put::Put(place("💀")))); assert_eq!(a.drafts.get(&to).map(String::as_str), Some("💀"), "{size:?}"); assert!(a.picking(), "one may want another"); assert_eq!((a.live, a.text("emoji").as_str()), ("talk", ""), "one goes on writing"); assert_eq!(a.house.lately, ["💀"]);
        press(&mut a, open_pick(at, Tab::Emoji)); assert!(!a.picking()); press(&mut a, open_pick(at, Tab::Emoji)); assert!(a.text("emoji").is_empty(), "what was looked for is gone"); press(&mut a, Act::Pick(Put::Late(0))); assert_eq!(a.drafts[&to], "💀💀"); a.key("escape"); assert!(!a.picking() && a.chat == Some(to));
    }
}
#[test] fn the_way_down_through_all_of_them() {
    for size in BOTH { let (mut a, to) = with_vex(size); press(&mut a, open_pick(For::Talk(to), Tab::Emoji)); for k in 1..=9 { press(&mut a, Act::Pick(Put::Kind(k))); assert!(a.hits.iter().any(|h| matches!(h.act, Act::Pick(Put::Put(_)))), "{k}"); } assert!(a.hits.iter().any(|h| h.act == Act::Pick(Put::Put(place("🏴‍☠️")))) || a.hits.iter().any(|h| h.act == Act::Pick(Put::Put(place("🇹🇭")))), "{size:?}: the flags are last"); }
}
#[test] fn a_hand_has_the_colour_that_was_chosen() { let (mut a, to) = with_vex(BOTH[1]); press(&mut a, open_pick(For::Talk(to), Tab::Emoji)); press(&mut a, Act::Pick(Put::Hands)); press(&mut a, Act::Pick(Put::Tone(3))); a.act(Act::Pick(Put::Put(place("👍")))); a.act(Act::Pick(Put::Put(place("✌️")))); a.act(Act::Pick(Put::Put(place("😂")))); assert_eq!(a.drafts[&to], "👍🏽✌🏽😂"); }
#[test] fn any_emoji_is_a_mark_and_every_mark_can_be_pressed() {
    for size in BOTH {
        let (mut a, to) = with_vex(size); a.act(Act::Menu(to, 0)); rest(&mut a); press(&mut a, open_pick(For::Mark(to, 0), Tab::Emoji)); assert!(a.menu.is_none() && a.picking()); a.live = "emoji"; a.frame(); a.typed("ค้างคาว", false); rest(&mut a); let asks = press(&mut a, Act::Pick(Put::Put(place("🦇")))); assert!(!a.picking(), "it is done");
        assert_eq!(a.house.talk(to)[0].marks, [Mark { e: "🦇".into(), n: 1, me: true }], "{size:?}"); let c = calls(&asks); assert!(c.iter().any(|c| c.1 == "PUT" && c.2.contains("/reactions/%F0%9F%A6%87")), "{c:?}"); assert!(a.drafts.get(&to).is_none(), "nothing was written");
        let asks = press(&mut a, Act::Marked(to, 0, 0)); assert!(a.house.talk(to)[0].marks.is_empty()); assert!(calls(&asks).iter().any(|c| c.1 == "DELETE"));
    }
}
#[test] fn a_gif_is_looked_for_after_a_pause_kept_and_said_at_once() {
    for size in BOTH {
        let (mut a, to) = with_vex(size); let at = For::Talk(to); press(&mut a, open_pick(at, Tab::Emoji)); let c = calls(&press(&mut a, open_pick(at, Tab::Gif))); let one = c.iter().find(|c| c.2.starts_with("/api/gifs/trending")).expect("what everybody sends").0; a.answer(one, 200, &json!({ "configured": true, "results": [gif(1), gif(2)] }).to_string()); rest(&mut a); a.asks();
        a.live = "gif"; a.frame(); a.typed("c", false); a.tick(0.05); a.typed("cat", false); for _ in 0..30 { a.tick(0.02); } let c = calls(&a.asks()); let c: Vec<_> = c.iter().filter(|c| c.2.contains("/gifs/")).collect(); assert_eq!(c.len(), 1, "once, and not for every letter: {c:?}"); assert!(c[0].2.starts_with("/api/gifs/search?q=cat&")); let two = c[0].0;
        a.answer(two, 200, &json!({ "configured": true, "results": [gif(3), gif(4), { "id": "evil", "mp4": "https://giphy.com.evil.test/a.mp4", "still": "x", "width": 1, "height": 1 }] }).to_string()); rest(&mut a);
        // (with a mouse the heart is there once one is on it)
        let p = spot(&a, Act::Pick(Put::Gif(1))).expect("the second"); a.mouse = p; a.frame(); press(&mut a, Act::Pick(Put::Keep(1))); assert_eq!(a.house.gifs.iter().map(|g| g.id.as_str()).collect::<Vec<_>>(), ["g4"]); assert!(spot(&a, Act::Pick(Put::Gif(2))).is_none(), "only GIPHY's");
        a.asks(); let asks = press(&mut a, Act::Pick(Put::Gif(0))); assert!(!a.picking()); let m = a.house.talk(to).last().expect("said"); assert!(m.me && m.text.is_empty()); assert_eq!(a.last(to).0, "คุณ: ส่ง GIF"); assert!(!asks.iter().any(|x| matches!(x, Ask::Upload { .. })), "nothing goes up"); let c = calls(&asks); let b = &c.iter().find(|c| c.1 == "POST" && c.2.ends_with("/messages")).expect("sent").3; assert_eq!(b["content"], "https://media1.giphy.com/media/g3/giphy.mp4?cid=1#w=480&h=300"); assert!(b["attachmentIds"].is_null());
        // those that are kept are there the next time
        press(&mut a, open_pick(at, Tab::Emoji)); press(&mut a, open_pick(at, Tab::Gif)); press(&mut a, Act::Pick(Put::Kept(true))); press(&mut a, Act::Pick(Put::Gif(0))); assert!(a.house.talk(to).last().and_then(|m| m.photo.clone()).is_some_and(|p| p.contains("/g4/")));
    }
}
#[test] fn a_gif_somebody_sent_moves_and_says_what_it_is() {
    let (mut a, to) = with_vex(BOTH[1]); say(&mut a, "MESSAGE_CREATE", json!({ "id": "0190aaaa-0000-7000-8000-000000000003", "channelId": "c-vex", "authorId": "01a-vex", "content": "https://media2.giphy.com/media/x/giphy.mp4?cid=7#w=480&h=240", "createdAt": MS + 5 })); rest(&mut a); let m = a.house.talk(to).last().unwrap().clone(); assert!(m.text.is_empty()); let p = m.photo.expect("a picture"); assert_eq!((clip::place(&p), clip::shape(&p), clip::film(&p)), ("https://media2.giphy.com/media/x/giphy_s.gif?cid=7", Some(2.0), Some((0.0, "https://media2.giphy.com/media/x/giphy.mp4?cid=7"))));
    for _ in 0..60 { a.tick(0.02); a.frame(); } assert_eq!(a.clip().map(|c| c.url), Some("https://media2.giphy.com/media/x/giphy.mp4?cid=7".into())); assert!(spot(&a, Act::Loud).is_none(), "it has no sound"); assert_eq!(a.last(to).0, "ส่ง GIF");
    for t in ["https://giphy.com.evil.test/a.mp4", "http://media.giphy.com/a.mp4", "ดู https://media.giphy.com/a.mp4", "https://media.giphy.com/a.gif", "https://media.giphy.com/a~b.mp4"] { assert_eq!(clip::gif_in(t), None, "{t}"); }
}
#[test] fn without_an_account_there_are_emoji_and_no_gifs() { let mut a = phone(); let to = a.talks()[0]; a.act(Act::Open(to)); rest(&mut a); press(&mut a, open_pick(For::Talk(to), Tab::Emoji)); assert!(spot(&a, open_pick(For::Talk(to), Tab::Gif)).is_none()); a.act(open_pick(For::Talk(to), Tab::Gif)); assert!(calls(&a.asks()).iter().all(|c| !c.2.contains("gifs"))); }
#[test] fn when_they_cannot_be_had_it_says_so_and_can_be_tried_again() {
    let (mut a, to) = with_vex(BOTH[1]); let id = |c: Vec<(u32, String, String, Value)>| c.into_iter().find(|c| c.2.contains("/gifs/")).expect("asked").0; press(&mut a, open_pick(For::Talk(to), Tab::Emoji)); let n = id(calls(&press(&mut a, open_pick(For::Talk(to), Tab::Gif)))); a.answer(n, 502, "{}"); rest(&mut a); let n = id(calls(&press(&mut a, Act::Pick(Put::Again)))); a.answer(n, 200, r#"{"configured":false,"results":[]}"#); rest(&mut a); assert!(spot(&a, Act::Pick(Put::Again)).is_none(), "trying again changes nothing"); assert!(a.spoken().iter().any(|s| s.words.contains("ตอนนี้ยังหา GIF ไม่ได้")));
}

// ---- changing what was said
#[test] fn what_you_said_is_changed_in_the_way_you_wrote_it() {
    for size in BOTH {
        let (mut a, to) = with_vex(size); a.drafts.insert(to, "ที่เขียนค้าง".into()); a.act(Act::Menu(to, 0)); rest(&mut a); assert!(spot(&a, Act::Mend(to, 0)).is_none(), "only one's own"); a.act(Act::Menu(to, 1)); rest(&mut a); press(&mut a, Act::Mend(to, 1)); assert_eq!((a.text("talk").as_str(), a.hand(Some(to))), ("ไปกินกัน", "[font=gothic]"), "{size:?}"); assert!(spot(&a, Act::Attach).is_none());
        a.asks(); a.typed("ไปกินชาบูกัน", true); let c = calls(&a.asks()); let c = c.iter().find(|c| c.1 == "PATCH").expect("sent"); assert_eq!((c.2.as_str(), &c.3["content"]), ("/api/channels/c-vex/messages/0190aaaa-0000-7000-8000-000000000002", &json!("[font=gothic]ไปกินชาบูกัน[/font]"))); let m = &a.house.talk(to)[1]; assert!(m.edited && m.text == "ไปกินชาบูกัน" && m.raw.starts_with("[font=gothic]")); assert_eq!(a.drafts[&to], "ที่เขียนค้าง", "what was begun is back"); assert_eq!(a.hand(Some(to)), "", "and so is the way one writes there");
        rest(&mut a); assert!(a.spoken().iter().any(|s| s.kind == "message" && s.words.contains("แก้แล้ว")));
    }
}
#[test] fn changing_it_can_be_left_and_is_undone_when_the_server_will_not() {
    let (mut a, to) = with_vex(BOTH[0]); a.act(Act::Mend(to, 1)); a.frame(); a.key("escape"); assert!(a.mends.is_none() && a.chat == Some(to) && a.text("talk").is_empty()); a.act(Act::Mend(to, 1)); a.frame(); a.asks(); a.typed("ไปกินกัน", true); assert!(calls(&a.asks()).is_empty() && !a.house.talk(to)[1].edited, "the same is no change");
    a.act(Act::Mend(to, 1)); a.frame(); a.typed("ไม่ไปละ", true); let c = calls(&a.asks()).into_iter().find(|c| c.1 == "PATCH").unwrap().0; a.answer(c, 429, r#"{"error":{"code":"too_many_edits","message":"x"}}"#); rest(&mut a); assert_eq!(a.house.talk(to)[1].text, "ไปกินกัน"); assert!(a.notice.is_some()); assert_eq!(a.text("talk"), "ไม่ไปละ", "what was written is not lost");
    // somewhere else it is not being changed any more, and nothing of it is kept as something begun
    a.act(Act::Back); assert!(a.mends.is_none() && a.halves().is_empty());
}
#[test] fn somebody_elses_change_arrives() { let (mut a, to) = with_vex(BOTH[1]); say(&mut a, "MESSAGE_UPDATE", json!({ "id": "0190aaaa-0000-7000-8000-000000000001", "channelId": "c-vex", "authorId": "01a-vex", "content": "หิวมาก", "createdAt": MS, "editedAt": MS + 9 })); let m = &a.house.talk(to)[0]; assert!(m.edited && m.text == "หิวมาก"); }
#[test] fn without_a_key_on_the_server_there_is_no_word_of_gifs() {
    for size in BOTH {
        let (mut a, to) = with_vex(size); a.net.gifs = false; press(&mut a, open_pick(For::Talk(to), Tab::Emoji)); assert!(a.picking() && spot(&a, open_pick(For::Talk(to), Tab::Gif)).is_none(), "{size:?}"); a.act(open_pick(For::Talk(to), Tab::Gif)); assert!(calls(&a.asks()).iter().all(|c| !c.2.contains("gifs")));
        // and with nothing used yet the row of kinds begins at the edge
        let xs: Vec<f32> = [Put::Kind(1), Put::Kind(2), Put::Hands].iter().map(|d| spot(&a, Act::Pick(*d)).expect("in the row")[0]).collect(); assert!(spot(&a, Act::Pick(Put::Kind(0))).is_none()); let left = xs[0] - (xs[1] - xs[0]) / 2.0; let right = xs[2] + (xs[1] - xs[0]) / 2.0; assert!((right - left - (a.pick.wide - 16.0)).abs() < 2.0, "{size:?} {xs:?} {}", a.pick.wide);
    }
}
