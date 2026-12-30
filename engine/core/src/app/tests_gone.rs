//! What is only a sample says so, whom one asked is said to be asked, and nobody is left standing in what was deleted.
use super::*;
use super::super::{account::{About, Desk, Do, Last}, crews::{self, Part, Risk}, over::Over};
use super::crews_by_hand::{crew, with};

const SIZES: [(f32, f32); 6] = [(320.0, 568.0), (390.0, 844.0), (430.0, 932.0), (760.0, 700.0), (1100.0, 800.0), (1440.0, 860.0)];
/// Every word that is on the window now.
fn read(a: &mut App) -> Vec<String> { rest(a); a.kit().heard = Some(vec![]); a.frame(); a.kit().heard.take().unwrap_or_default().into_iter().map(|h| h.1).collect() }
fn says(a: &mut App, t: &str) -> bool { read(a).iter().any(|s| s.contains(t)) }
fn told(a: &App) -> String { let t = |a: &App| a.notice.as_ref().map(|t| t.0.clone()); t(a).unwrap_or_default() }
/// It is asked first, then done.
fn delete(a: &mut App, what: About) { a.act(Act::Desk(Do::Open(Desk::More(what)))); rest(a); press(a, Act::Desk(Do::Open(Desk::Sure(Last::Delete(what))))); press(a, Act::Desk(Do::Send)); rest(a); }

#[test] fn whoever_has_no_account_reads_at_once_that_these_are_samples() {
    for (w, h) in SIZES { for (lang, one, two) in [("th", "คนในนี้เป็นตัวอย่าง", "เข้าสู่ระบบเพื่อเจอเพื่อนจริงของคุณ"), ("en", "Everyone here is an example", "Sign in to see your friends")] { for p in [Place::Feed, Place::People, Place::Chats, Place::Crews] {
        let mut a = open(sample(), w, h); a.manner(lang, false); a.show(p); let all = read(&mut a); for t in [one, two] { assert_eq!(all.iter().filter(|s| *s == t).count(), 1, "{p:?} {w} {lang}: whole, and once: {all:?}"); } assert!(spot(&a, Act::Door).is_some(), "{p:?} {w}: the way to an account");
    } } }
    let mut a = inside(); for p in [Place::Feed, Place::People, Place::Chats, Place::Crews] { a.show(p); assert!(!says(&mut a, "ตัวอย่าง"), "{p:?}: nobody is a sample for whoever has an account"); }
}
#[test] fn what_is_written_to_a_sample_says_that_nobody_reads_it_and_leads_to_an_account() {
    let up = Act::Desk(Do::Open(Desk::Up)); let sure = |a: &mut App, at: &str| { assert!(says(a, "ไม่มีใครได้อ่าน"), "{at}"); assert!(!read(a).iter().any(|s| s.starts_with("ไม่มีใครได้อ่าน") && s.contains('…')), "{at}"); assert!(spot(a, up).is_some(), "{at}"); };
    for (w, h) in SIZES {
        let mut a = open(sample(), w, h); let i = who(&a, "kittie"); a.act(Act::Open(To::One(i))); rest(&mut a); assert!(!says(&mut a, "ไม่มีใครได้อ่าน"), "{w}: not before there is something to read"); a.drafts.insert(To::One(i), "หวัดดี".into()); sure(&mut a, "a chat"); a.send_off(To::One(i), "หวัดดี"); assert!(a.text("talk").is_empty()); sure(&mut a, "a chat, after it was sent");
        let mut a = open(sample(), w, h); let k = a.house.posts.iter().position(|p| p.by != "me").expect("a post"); a.act(Act::Post(k)); rest(&mut a); assert!(!says(&mut a, "ไม่มีใครได้อ่าน"), "{w}"); let to = a.whom("note").expect("somewhere to write"); a.drafts.insert(to, "สวยมาก".into()); sure(&mut a, "under a post"); press(&mut a, up); assert!(matches!(a.over, Some(Over::Desk(Desk::Up))), "{w}");
        let mut a = open(sample(), w, h); let i = a.ring().into_iter().find(|i| *i != 0).expect("a story"); a.act(Act::Story(i)); rest(&mut a); let all = read(&mut a); assert!(all.iter().any(|t| t == "นี่คือตัวอย่าง"), "{w}: a story: {all:?}"); a.answer_story("555".into()); a.frame(); a.kit().heard = Some(vec![]); a.frame(); let all: Vec<_> = a.kit().heard.take().unwrap_or_default().into_iter().map(|h| h.1).collect(); assert!(all.iter().any(|t| t.starts_with("ไม่มีใครได้อ่าน")) && !all.iter().any(|t| t == "ส่งแล้ว"), "{w}: {all:?}");
    }
    let mut a = inside(); let v = who(&a, "01a-vex"); a.act(Act::Open(To::One(v))); a.drafts.insert(To::One(v), "หวัดดี".into()); assert!(!says(&mut a, "ไม่มีใครได้อ่าน"), "a real one does");
}
#[test] fn whom_one_asked_says_so_and_can_be_let_go_of_with_a_word() {
    for (w, h) in SIZES { for (lang, asked, back) in [("th", "ส่งคำขอแล้ว", "ยกเลิก"), ("en", "Requested", "Cancel")] {
        let mut a = inside(); a.resize(w, h, 2.0, [0.0; 2]); a.manner(lang, false); a.house.rooms.push(Room { id: "01a-nina".into(), name: "nina".into(), handle: "nina".into(), bond: Bond::None, ..Room::default() }); a.stale.push(true); let i = who(&a, "01a-nina"); a.show(Place::People); a.texts.insert("find", "nina".into()); rest(&mut a);
        press(&mut a, Act::Add(i)); assert_eq!(a.house.rooms[i].bond, Bond::Asked); let all = read(&mut a); assert!(all.iter().any(|t| t.contains(asked)), "{w} {lang}: {all:?}"); assert!(all.iter().any(|t| t.starts_with(back)), "{w} {lang}: {all:?}"); press(&mut a, Act::Refuse(i)); assert_eq!(a.house.rooms[i].bond, Bond::None, "{w}"); assert!(spot(&a, Act::Add(i)).is_some(), "{w}");
    } }
    let mut a = mac(); let i = who(&a, "bam"); a.act(Act::Add(i)); assert!(told(&a).contains("ไม่มีใครได้รับคำขอ"), "a sample was not asked: {}", told(&a));
}
#[test] fn a_post_that_is_deleted_is_left_the_way_one_came() {
    for (w, h) in SIZES { for from in [Place::Feed, Place::Notes, Place::Page(0)] {
        let mut a = inside(); a.resize(w, h, 2.0, [0.0; 2]); let id = "01b-0000000000000000000000000000-mine"; a.house.posts.push(Post { id: id.into(), by: "01a-me".into(), text: "oops".into(), when: MS + 5, ..Post::default() }); a.show(from); rest(&mut a); a.go_to_post(id.into()); rest(&mut a); assert_eq!(a.open_post().as_deref(), Some(id)); let k = a.house.posts.iter().position(|p| p.id == id).unwrap();
        delete(&mut a, About::Post(k)); assert_eq!((a.place, a.open_post(), a.over.is_none()), (from, None, true), "{w}"); assert_eq!(told(&a), "ลบแล้ว", "{w}"); assert!(!says(&mut a, "ดูไม่ได้แล้ว") && !a.trail.iter().any(|t| matches!(t.place, Place::Post(_))), "{w}");
    } }
}
#[test] fn nobody_is_led_back_to_a_post_that_went_with_somebody() {
    for (w, h) in SIZES {
        // blocked from inside something they put up
        let mut a = inside(); a.resize(w, h, 2.0, [0.0; 2]); let v = who(&a, "01a-vex"); let id = "01b-0000000000000000000000000000-vexs"; a.house.posts.push(Post { id: id.into(), by: "01a-vex".into(), text: "hi".into(), when: MS + 5, ..Post::default() }); a.show(Place::People); a.go_to_post(id.into()); rest(&mut a); a.act(Act::Desk(Do::Open(Desk::Block(v)))); rest(&mut a); a.act(Act::Desk(Do::Send)); rest(&mut a); let c = calls(&a.asks()); if let Some(c) = c.into_iter().find(|c| c.2.contains("01a-vex")) { a.answer(c.0, 200, r#"{"ok":true}"#); } a.act(Act::Shut); rest(&mut a);
        assert_eq!(a.house.rooms[v].bond, Bond::Blocked, "{w}"); assert_eq!((a.place, a.open_post()), (Place::People, None), "{w}"); assert!(!says(&mut a, "ดูไม่ได้แล้ว"), "{w}");
        // from something put up in a crew to the crew, and out of it
        let mut a = with(json!([]), false); a.resize(w, h, 2.0, [0.0; 2]); a.house.posts.push(Post { id: id.into(), by: "01a-vex".into(), text: "hi".into(), when: MS + 5, crew: "cr-1".into(), ..Post::default() }); let to = a.under_post(id); let To::Under(n) = to else { panic!() }; a.show(Place::Notes); a.show(Place::Post(n as u32)); a.show(Place::Crew(0)); a.act(Act::Crew(crews::Do::Part(0, Part::Menu))); a.asks(); a.act(Act::Crew(crews::Do::Leave(0))); let c = calls(&a.asks()).into_iter().find(|c| c.1 == "DELETE").expect("asked"); a.answer(c.0, 200, r#"{"ok":true}"#); rest(&mut a); assert_eq!((a.place, a.open_post()), (Place::Notes, None), "{w}");
    }
}
#[test] fn a_story_that_is_deleted_closes_or_gives_way_to_the_next() {
    for (w, h) in SIZES { for many in [1, 2] {
        let mut a = inside(); a.resize(w, h, 2.0, [0.0; 2]); let now = a.now(); for n in 0..many { a.house.stories.push(Story { id: format!("01b-000000000000000000000000000-tale{n}"), by: "01a-me".into(), text: format!("t{n}"), when: now - 1000 + n, ..Story::default() }); } a.show(Place::People); rest(&mut a); a.act(Act::Story(0)); a.tick(0.02); a.frame(); let k = a.showing().expect("open");
        delete(&mut a, About::Story(k)); assert_eq!(told(&a), "ลบแล้ว"); assert_eq!((a.place, a.showing().is_some()), (Place::People, many > 1), "{w} {many}"); assert_eq!(a.over.is_none(), many == 1, "{w} {many}");
    } }
}
#[test] fn a_crew_or_a_talk_that_is_over_is_left_with_a_word() {
    for (w, h) in SIZES { for open in [false, true] { for (deed, t) in [(crews::Do::End(0), "เลิกแก๊งแล้ว"), (crews::Do::Leave(0), "ออกจากแก๊งแล้ว")] {
        let mut a = with(json!([]), true); a.house.crews[0].join = if open { "open" } else { "ask" }.into(); a.resize(w, h, 2.0, [0.0; 2]); a.show(Place::Crews); a.show(Place::Crew(0)); a.act(Act::Crew(crews::Do::Part(0, Part::Menu))); rest(&mut a); a.asks(); a.act(Act::Crew(deed)); let c = calls(&a.asks()).into_iter().find(|c| c.1 == "DELETE").expect("asked"); a.answer(c.0, 200, r#"{"ok":true}"#); rest(&mut a);
        // (one that was left and lets anybody in still has a front)
        let front = open && matches!(deed, crews::Do::Leave(_)); assert_eq!(a.place, if front { Place::Crew(0) } else { Place::Crews }, "{w} {deed:?}"); assert_eq!(told(&a), t, "{w}");
    } } }
    for (w, h) in SIZES {
        let mut a = with(json!([]), true); a.resize(w, h, 2.0, [0.0; 2]); a.show(Place::Crew(0)); a.act(Act::Crew(crews::Do::Part(0, Part::Menu))); a.act(Act::Crew(crews::Do::Part(0, Part::Talk(1)))); rest(&mut a); a.act(Act::Crew(crews::Do::Sure(Risk::Drop(0, Part::Talk(1))))); a.asks(); a.act(Act::Crew(crews::Do::Drop(0, Part::Talk(1)))); let c = calls(&a.asks()).into_iter().find(|c| c.1 == "DELETE").expect("asked");
        let mut left = crew(json!([]), true); let one = left["rooms"][0].clone(); left["rooms"] = json!([one]); a.answer(c.0, 200, &json!({ "crew": left }).to_string()); rest(&mut a); assert_eq!((a.place, a.house.crews[0].talks.len()), (Place::Keep(0, Part::Menu), 1), "{w}"); assert_eq!(told(&a), "ลบแล้ว", "{w}");
    }
}
#[test] fn a_group_one_leaves_is_left() {
    for (w, h) in SIZES { let mut a = open(sample(), w, h); let g = a.house.groups.iter().position(|g| !g.out && g.crew.is_empty()).expect("a group"); a.show(Place::Chats); rest(&mut a); a.act(Act::Open(To::Many(g))); rest(&mut a); a.act(Act::Desk(Do::Quit(g))); rest(&mut a); assert_eq!((a.place, a.chat == Some(To::Many(g)), a.can_back()), (Place::Chats, false, false), "{w}"); assert_eq!(told(&a), "ออกจากกลุ่มแล้ว"); }
}
#[test] fn the_page_of_ais_says_what_to_do_in_words_anybody_knows() {
    for (w, h) in SIZES { for lang in ["th", "en"] {
        let mut a = inside(); a.resize(w, h, 2.0, [0.0; 2]); a.manner(lang, false); a.asks(); a.show(Place::Settings(settings::Set::Ais)); let c = calls(&a.asks()).into_iter().find(|c| c.2 == "/api/me/ais").expect("asked"); a.answer(c.0, 200, r#"{"ais":[],"address":"https://warren.example/mcp"}"#); let mut all = vec![]; for _ in 0..6 { all.extend(read(&mut a)); a.wheel(a.w * 0.6, a.top + a.h * 0.6, 0.0, -200.0, 0); }
        // what the other app calls it stands by itself, under the name of that app, and in no sentence of ours
        for t in all.iter().filter(|t| t.contains("Connector") || t.contains("MCP")) { assert!(t.contains('→') && !t.contains("แล้ว") && !t.contains("Claude"), "{w} {lang}: {t}"); } assert!(["1", "2", "3"].iter().all(|n| all.iter().any(|t| t == n)), "{w} {lang}: three steps: {all:?}"); assert!(!all.iter().any(|t| t.contains('…')), "{w} {lang}: {all:?}");
    } }
    let mut a = mac(); a.show(Place::Settings(settings::Set::Ais)); rest(&mut a); assert!(spot(&a, Act::Desk(Do::Open(Desk::Up))).is_some() && !says(&mut a, "Connectors"), "without an account there is nothing to connect yet");
}
