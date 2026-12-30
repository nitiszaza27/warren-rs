//! What is taken out of your list of chats, and how it comes back.
use super::*;
use super::with_somebody::{BOTH, with_vex};
use super::super::account::{About, Desk, Do as Deed};

fn listed(a: &App, to: To) -> bool { a.talks().contains(&to) }
fn sent(v: &[Ask]) -> Vec<(u32, String, String)> { calls(v).into_iter().filter(|c| c.1 == "DELETE").map(|c| (c.0, c.1, c.2)).collect() }

#[test] fn a_chat_of_two_goes_out_of_the_list_and_nothing_of_it_is_lost() {
    for size in BOTH {
        let (mut a, to) = with_vex(size); let To::One(i) = to else { panic!() }; assert!(listed(&a, to)); a.house.rooms[i].unread = 2; a.act(Act::Desk(Deed::Open(Desk::More(About::Room(i))))); rest(&mut a);
        assert!(a.spoken().iter().any(|s| s.words.contains("ข้อความยังอยู่ครบ") && s.words.contains("ของคุณคนเดียว") && s.words.contains("ก็กลับมา")), "{size:?}: what it comes to is said before");
        let v = press(&mut a, Act::Desk(Deed::Off(i))); let c = sent(&v); assert_eq!((c.len(), c[0].2.as_str()), (1, "/api/channels/c-vex")); assert!(!listed(&a, to) && a.chat != Some(to) && a.over.is_none()); assert_eq!((a.house.talk(to).len(), a.house.unread(to)), (2, 0));
        // the list that was on its way when it was pressed does not put it back; the answer, and what the other machines hear, change nothing
        let dm = vex(Value::Null); a.house_channels(&dm); assert!(!listed(&a, to), "{size:?}"); a.answer(c[0].0, 200, r#"{"ok":true}"#); say(&mut a, "CHANNEL_DELETE", json!({ "id": "c-vex", "aside": true })); assert!(!listed(&a, to) && !a.has_ended(to)); assert!(App::new(serde_json::from_str(&a.saved()).expect("reads")).house.rooms.iter().any(|r| r.id == "01a-vex" && r.unlisted), "and after closing");
        // it can be opened from their page, with all that was said; looking brings nothing back
        a.act(Act::Open(to)); rest(&mut a); assert!(a.spoken().iter().any(|s| s.words.contains("หิวข้าว"))); assert!(!listed(&a, to)); say(&mut a, "MESSAGE_CREATE", { let mut m = message("0190aaaa-0000-7000-8000-000000000008", "01a-vex", "", MS); m["embed"] = json!({ "type": "nudge" }); m }); assert!(!listed(&a, to), "nor does a nudge");
        a.act(Act::Tab(Place::Feed)); say(&mut a, "MESSAGE_CREATE", message("0190aaaa-0000-7000-8000-000000000009", "01a-vex", "ยังอยู่ไหม", MS)); assert!(listed(&a, to) && a.house.unread(to) == 1, "{size:?}: she writes"); assert_eq!(a.house.talk(to).iter().filter(|m| !m.note).count(), 3);
        // and by writing oneself
        a.act(Act::Desk(Deed::Off(i))); a.asks(); assert!(!listed(&a, to)); a.act(Act::Open(to)); rest(&mut a); a.typed("อยู่", true); assert!(listed(&a, to));
    }
}
#[test] fn it_is_back_when_the_server_did_not_do_it() {
    let (mut a, to) = with_vex(BOTH[1]); let To::One(i) = to else { panic!() }; a.act(Act::Desk(Deed::Off(i))); let c = sent(&a.asks())[0].0; a.answer(c, 0, ""); assert!(listed(&a, to)); assert_eq!(a.notice.as_ref().map(|n| n.0.as_str()), Some("ต่อเน็ตไม่ได้ ลองอีกครั้ง"));
    // of a group one goes, or stays; and one that was never begun is in no list
    let g = To::Many(0); if a.talks().contains(&g) { a.act(Act::Desk(Deed::Open(Desk::More(About::Crowd(0))))); rest(&mut a); } assert!(!a.spoken().iter().any(|s| s.words.contains("เอาออกจากรายการแชท"))); let m = who(&a, "01a-mai"); assert!(!a.can_take_off(m));
}
#[test] fn it_can_be_put_back_as_long_as_the_line_says_so() {
    for size in BOTH {
        let (mut a, to) = with_vex(size); let To::One(i) = to else { panic!() }; let undo = Act::Desk(Deed::Undo); let off = |a: &mut App| { a.act(Act::Desk(Deed::Off(i))); let c = sent(&a.asks())[0].0; a.answer(c, 200, r#"{"ok":true}"#); say(a, "CHANNEL_DELETE", json!({ "id": "c-vex", "aside": true })); rest(a); assert!(!listed(a, to)); };
        off(&mut a); let v = press(&mut a, undo); assert!(listed(&a, to) && a.notice.is_none(), "{size:?}"); let c = calls(&v).into_iter().find(|c| c.2 == "/api/channels/dm").expect("the server hears of it"); assert_eq!(c.3, json!({ "userId": "01a-vex" })); a.answer(c.0, 200, &json!({ "channel": vex(Value::Null) }).to_string()); assert!(listed(&a, to)); assert_eq!(a.house.talk(to).len(), 2);
        off(&mut a); let v = press(&mut a, undo); let c = calls(&v).into_iter().find(|c| c.2 == "/api/channels/dm").expect("again").0; a.answer(c, 0, ""); assert!(!listed(&a, to), "{size:?}: it did not get there"); assert_eq!(a.notice.as_ref().map(|n| n.0.as_str()), Some("ต่อเน็ตไม่ได้ ลองอีกครั้ง"));
    }
}
#[test] fn what_was_taken_out_on_another_machine_is_known_here() {
    for (w, h) in BOTH {
        let mut a = open(sample(), w, h); a.asks(); a.move_in_as(&super::first_screen::long(1)); let q = calls(&a.asks()).into_iter().find(|c| c.2 == "/api/home").expect("the first screen").0; let mut home = super::first_screen::home(); let c = home["channels"][0].clone(); let who = c["members"].as_array().unwrap().iter().map(|m| m["id"].as_str().unwrap()).find(|i| *i != super::first_screen::long(1)).unwrap().to_string();
        home["channels"].as_array_mut().unwrap().remove(0); home["aside"] = json!([{ "id": c["id"], "userId": who, "lastMessageId": c["lastMessageId"] }, { "id": "c-far", "userId": "01a-far", "lastMessageId": null }]); a.answer(q, 200, &home.to_string()); let to = one(&a, &who); assert!(!listed(&a, to)); a.asks(); a.act(Act::Open(to)); let id = c["id"].as_str().unwrap(); assert!(calls(&a.asks()).iter().any(|c| c.2.starts_with(&format!("/api/channels/{id}/messages"))), "what was said is asked for, not said to be nothing");
        let i = a.meet(&person("01a-far", "Far")); assert!(a.house.rooms[i].unlisted && a.house.rooms[i].chat.as_deref() == Some("c-far"), "and of somebody met later");
        say(&mut a, "CHANNEL_CREATE", c); assert!(listed(&a, to), "it is back with the next message");
    }
}
#[test] fn a_chat_in_the_list_has_its_dots_under_the_other_button_and_a_finger_that_stays() {
    for size in BOTH {
        let (mut a, to) = with_vex(size); let To::One(i) = to else { panic!() }; a.act(Act::Tab(Place::Chats)); if size.0 < 760.0 { a.show(Place::Chats); } rest(&mut a); let more = Desk::More(About::Room(i)); let p = spot(&a, Act::Open(to)).expect("in the list"); a.second(p[0], p[1]); assert!(matches!(&a.over, Some(over::Over::Desk(d)) if *d == more), "{size:?}"); a.act(Act::Shut); rest(&mut a);
        a.down(p[0], p[1]); for _ in 0..40 { a.tick(1.0 / 60.0); } a.up(); a.frame(); assert!(matches!(&a.over, Some(over::Over::Desk(d)) if *d == more), "{size:?}: held"); assert_eq!(a.chat == Some(to), size.0 > 760.0, "and it is not opened by that");
    }
}
