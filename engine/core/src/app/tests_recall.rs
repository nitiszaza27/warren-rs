//! What was said, by its words; and being taken there, and back.
use super::*;
use super::from_an_answer::{all, id, lies, lit, page, serve, talk};
use super::with_somebody::{BOTH, with_vex};
use super::super::{account::{About, Desk, Do as D}, recall::Do, sought::Found};

const TALK: &str = "0190cccc-0000-7000-8000-000000000001";
fn line(n: usize, chat: &str, by: &str, parts: [&str; 3]) -> Value { json!({ "id": id(n), "channelId": chat, "by": person(by, if by == "01a-me" { "Me" } else { "Vex" }), "line": parts, "createdAt": MS - 9_000_000 + n as i64 * 1000 }) }
/// What was asked of the search since, by its number and what it was asked.
fn asked(a: &mut App) -> Vec<(u32, String)> { calls(&a.asks()).into_iter().filter_map(|c| Some((c.0, c.2.strip_prefix("/api/messages/search?")?.to_string()))).collect() }
/// Whoever types waits a moment.
fn wait(a: &mut App) { for _ in 0..12 { a.clock(a.now() + 50, TZ); a.tick(0.05); } a.frame(); }
fn types(a: &mut App, field: &'static str, q: &str) -> Vec<(u32, String)> { a.live = field; a.is_typing(true); a.frame(); a.typed(q, false); wait(a); asked(a) }
fn looks(a: &mut App, q: &str) -> Vec<(u32, String)> { if a.place != Place::People { a.act(Act::Seek); rest(a); a.asks(); } types(a, "find", q) }
fn told(a: &mut App, t: &str) -> bool { a.frame(); a.spoken().iter().any(|s| s.words.contains(t)) }
/// Is it still where it was?
fn stays(a: &App, to: To, t: &str, y: f32) -> bool { lies(a, to, t).is_some_and(|z| (z - y).abs() < 0.5) }
fn glide(a: &mut App) { for _ in 0..40 { a.tick(1.0 / 60.0); a.frame(); } }

#[test] fn it_stands_below_the_people_and_says_who_where_and_when() {
    for (w, h) in BOTH {
        let mut a = super::crews_by_hand::with(json!(["post"]), false); a.resize(w, h, 2.0, [0.0; 2]); let vex = one(&a, "01a-vex"); assert!(looks(&mut a, "v").is_empty(), "one letter is nothing yet");
        let c = looks(&mut a, "vex"); assert_eq!(c.iter().map(|c| c.1.as_str()).collect::<Vec<_>>(), ["q=vex"], "asked once"); assert!(told(&mut a, "กำลังหา"));
        a.answer(c[0].0, 200, &json!({ "results": [line(3, "c-vex", "01a-vex", ["", "Vex", " มาแล้ว"]), line(2, TALK, "01a-me", ["หา ", "vex", " หน่อย"]), line(1, "c-vex", "01a-me", ["", "vex", "!!"])], "cursor": null }).to_string()); a.frame();
        let f = a.sought().concat(); assert_eq!(f[f.len() - 3..], [Found::Line(0), Found::Line(1), Found::Line(2)], "{w}: last of all"); let y = |a: &App, x: Act| spot(a, x).expect("there")[1]; assert!(y(&a, Act::Open(vex)) < y(&a, Act::Recall(Do::To(false, 0))));
        let say: Vec<String> = a.spoken().into_iter().map(|s| s.words).collect(); for t in ["Vex, ถึงคุณ, Vex มาแล้ว", "คุณ, นกฮูก, คุยเล่น, หา vex หน่อย", "คุณ, ถึง Vex, vex!!"] { assert!(say.iter().any(|s| s.contains(t)), "{w}: {t} in {say:?}"); }
        assert!(told(&mut a, "พิมพ์ชื่อผู้ใช้ให้ครบ"), "what is said about finding people is said always");
    }
}
#[test] fn the_last_question_is_the_one_that_counts() {
    let (mut a, _) = with_vex(BOTH[0]); let c = looks(&mut a, "กิน"); a.typed("กินข้าว", false); a.answer(c[0].0, 200, &json!({ "results": [line(1, "c-vex", "01a-vex", ["", "กิน", ""])], "cursor": null }).to_string()); assert!(a.recall_found().is_empty(), "too late"); wait(&mut a); let c = asked(&mut a); assert_eq!(c.len(), 1);
    a.answer(c[0].0, 200, &json!({ "results": [line(2, "c-vex", "01a-vex", ["", "กินข้าว", ""])], "cursor": null }).to_string()); assert_eq!(a.recall_found(), [Found::Line(0)]); a.typed("กินข้าวกัน", false); assert_eq!(a.recall_found().len(), 1, "it stays until that is answered"); a.typed("นอน", false); assert!(a.recall_found().is_empty(), "but not under other words");
    a.typed("", false); wait(&mut a); assert!(asked(&mut a).is_empty()); a.typed("a b", false); wait(&mut a); assert_eq!(asked(&mut a)[0].1, "q=a%20b"); a.typed(" A  B ", false); wait(&mut a); assert!(asked(&mut a).is_empty(), "the same words");
}
#[test] fn nothing_found_further_back_and_what_went_wrong_are_said() {
    for size in BOTH {
        let (mut a, _) = with_vex(size); let c = looks(&mut a, "ชานม"); a.answer(c[0].0, 200, r#"{"results":[],"cursor":"_x"}"#); assert!(told(&mut a, "ยังไม่เจอในข้อความช่วงหลัง") && !told(&mut a, "ไม่เจอคนหรือข้อความนี้")); let c = { a.asks(); let v = press(&mut a, Act::Recall(Do::More(false))); calls(&v) }; let c = c.iter().find(|c| c.2.contains("search")).expect("asked"); assert!(c.2.ends_with("&cursor=_x"), "{}", c.2);
        a.answer(c.0, 200, &json!({ "results": [line(4, "c-vex", "01a-vex", ["", "ชานม", ""])], "cursor": "_y" }).to_string()); assert_eq!(a.recall_found().len(), 1); press(&mut a, Act::Recall(Do::More(false))); a.recalled(false, u32::MAX, true, 200, &json!({})); assert_eq!(a.recall_found().len(), 1);
        let c = looks(&mut a, "ชานมไข่มุก"); a.answer(c[0].0, 200, r#"{"results":[],"cursor":null}"#); assert!(told(&mut a, "ไม่เจอคนหรือข้อความนี้"), "{size:?}"); assert!(!told(&mut a, "ข้อความในแชท"));
        let c = looks(&mut a, "เน็ตหลุด"); a.answer(c[0].0, 0, ""); assert!(told(&mut a, "ต่อเน็ตไม่ได้")); // a server from before it: as it was, and it is not asked again
        let c = looks(&mut a, "รุ่นเก่า"); a.answer(c[0].0, 404, r#"{"error":{"code":"not_found"}}"#); assert!(told(&mut a, "ไม่เจอใครชื่อนี้")); assert!(looks(&mut a, "รุ่นเก่ามาก").is_empty());
    }
    // the sample house has no server to ask
    let mut a = mac(); a.act(Act::Seek); assert!(types(&mut a, "find", "กินข้าว").is_empty()); assert!(told(&mut a, "ไม่เจอใครชื่อนี้"));
}
#[test] fn pressed_one_is_there_with_what_was_said_around_it_and_finds_back() {
    for size in BOTH {
        let has = all(400, 12); let (mut a, to) = talk(size, &has); let pane = Pane::Talk(to); let c = looks(&mut a, "คำที่ 100"); a.answer(c[0].0, 200, &json!({ "results": [line(100, "c-vex", "01a-vex", ["", "คำที่ 100", ""])], "cursor": null }).to_string()); a.asks();
        let c = calls(&press(&mut a, Act::Recall(Do::To(false, 0)))); assert_eq!((a.place, a.chat), (Place::Chats, Some(to))); let c = c.iter().find(|c| c.2.contains("around=")).expect("asked for"); a.answer(c.0, 200, &json!({ "messages": page(&has, c.2.split_once('?').unwrap().1) }).to_string()); a.frame(); glide(&mut a);
        let y = lies(&a, to, "คำที่ 100").expect("in front of you"); assert!(lit(&a, to, "คำที่ 100") && y > a.top && y < a.h * 0.6, "{size:?} {y}"); for k in [99, 101] { assert!(lies(&a, to, &format!("คำที่ {k}")).is_some()); } assert!(told(&mut a, "ไปข้อความล่าสุด")); for _ in 0..3 { rest(&mut a); serve(&mut a, &has); } assert!(!lit(&a, to, "คำที่ 100")); assert!(stays(&a, to, "คำที่ 100", y), "{size:?}: one stays there while the gap is filled");
        // what is said meanwhile is said at the end, and not here
        say(&mut a, "MESSAGE_CREATE", message(&id(700), "01a-vex", "ใหม่", MS)); rest(&mut a); assert_eq!(a.house.talk(to).last().unwrap().text, "ใหม่"); assert!(stays(&a, to, "คำที่ 100", y)); assert!(told(&mut a, "ข้อความใหม่")); press(&mut a, Act::Latest(pane)); glide(&mut a); assert!(lies(&a, to, "ใหม่").is_some());
        assert!(!a.saved().contains("คำที่ 100"), "nothing before a gap is kept"); assert!(a.saved().contains("คำที่ 399"));
        // back is where it was found, with the words still there; and the talk is as it always is
        a.act(Act::Back); rest(&mut a); if size.0 < 760.0 { assert_eq!((a.place, a.text("find").as_str()), (Place::People, "คำที่ 100")); assert_eq!(a.recall_found().len(), 1); } else { a.act(Act::Tab(Place::Feed)); rest(&mut a); } assert_eq!((a.net.gaps.len(), a.house.talk(to)[0].text.as_str()), (0, "คำที่ 370"), "{size:?}"); assert!(a.more_before(to));
    }
}
#[test] fn where_the_newest_never_came_they_are_asked_for() {
    for size in BOTH {
        // nothing of it is here yet: what was found comes first, and then the rest does not push it away
        let has = all(300, 12); let mut a = inside(); a.resize(size.0, size.1, 2.0, [0.0; 2]); let to = one(&a, "01a-vex"); a.act(Act::Open(to)); rest(&mut a); let c = calls(&a.asks()); let new = c.into_iter().find(|c| c.2.contains("/messages?limit=30")).expect("the newest");
        a.lead_to(to, id(50), Pane::Talk(to)); assert_eq!(serve(&mut a, &has), [format!("limit=60&around={}", id(50))]); glide(&mut a); let y = lies(&a, to, "คำที่ 50").expect("there"); assert!(a.no_end(to) && a.gaps_in(to).is_empty()); assert!(told(&mut a, "ไปข้อความล่าสุด"));
        a.answer(new.0, 200, &json!({ "messages": page(&has, "limit=30") }).to_string()); glide(&mut a); assert!(stays(&a, to, "คำที่ 50", y), "{size:?}"); assert!(!a.no_end(to)); assert_eq!(a.house.talk(to).last().unwrap().text, "คำที่ 299"); assert_eq!(a.gaps_in(to).len(), 1);
        // and when they do not come at all, whoever wants to go there gets them
        let mut a = inside(); a.resize(size.0, size.1, 2.0, [0.0; 2]); a.act(Act::Open(to)); rest(&mut a); let c = calls(&a.asks()).into_iter().find(|c| c.2.contains("/messages?limit=30")).expect("the newest"); a.lead_to(to, id(50), Pane::Talk(to)); serve(&mut a, &has); glide(&mut a); a.answer(c.0, 0, ""); a.asks(); let v = press(&mut a, Act::Latest(Pane::Talk(to))); assert!(!a.house.talk(to).iter().any(|m| m.text == "คำที่ 50")); let c = calls(&v).into_iter().find(|c| c.2.contains("/messages?")).expect("asked for"); a.answer(c.0, 200, &json!({ "messages": page(&has, c.2.split_once('?').unwrap().1) }).to_string()); rest(&mut a); assert_eq!(a.house.talk(to).last().map(|m| m.text.as_str()), Some("คำที่ 299"), "{size:?}"); assert!(a.net.gaps.is_empty());
        // said into the open end: it is the newest, whatever is missing before it
        let mut a = inside(); a.act(Act::Open(to)); rest(&mut a); a.asks(); a.lead_to(to, id(50), Pane::Talk(to)); serve(&mut a, &has); say(&mut a, "MESSAGE_CREATE", message(&id(700), "01a-vex", "ใหม่", MS)); assert!(!a.no_end(to)); assert_eq!(a.gaps_in(to), [a.house.talk(to).len() - 1]);
    }
}
#[test] fn a_gap_is_filled_from_the_side_one_comes_from_and_what_went_meanwhile_is_gone() {
    for size in BOTH {
        let mut has = all(400, 12); let (mut a, to) = talk(size, &has); let pane = Pane::Talk(to); a.lead_to(to, id(100), pane); serve(&mut a, &has); let n = a.house.talk(to).len(); assert_eq!(a.gaps_in(to).len(), 1);
        // from below: up from the newest, what was said right before them comes first
        for _ in 0..12 { a.tick(1.0 / 60.0); a.frame(); } a.act(Act::Latest(pane)); glide(&mut a); let mut first = None; for _ in 0..400 { a.slide(pane, [0.0, 60.0]); a.tick(1.0 / 60.0); a.frame(); let q = serve(&mut a, &has); if first.is_none() { first = q.into_iter().next(); } if a.net.gaps.is_empty() { break; } } assert_eq!(first, Some(format!("limit=50&before={}", id(370))), "{size:?}"); assert!(a.net.gaps.is_empty() && a.house.talk(to).len() > n);
        let k: Vec<&str> = a.house.talk(to).iter().map(|m| m.id.as_str()).collect(); assert!(k.windows(2).all(|m| m[0] < m[1])); assert_eq!(a.house.talk(to).last().unwrap().text, "คำที่ 399");
        // the one after the gap is taken back: the gap stays, before the next one
        let (mut a, to) = talk(size, &has); a.lead_to(to, id(100), pane); serve(&mut a, &has); let k = a.gaps_in(to)[0]; let gone = a.house.talk(to)[k].id.clone(); say(&mut a, "MESSAGE_DELETE", json!({ "channelId": "c-vex", "id": gone })); assert_eq!(a.gaps_in(to), [a.house.talk(to).iter().position(|m| m.id >= gone).unwrap()]);
        // what is not there any more where one is led to is not here either
        let (mut a, to) = talk(size, &has); has.remove(385); a.lead_to(to, id(360), pane); serve(&mut a, &has); assert!(!a.house.talk(to).iter().any(|m| m.text == "คำที่ 385"), "{size:?}"); assert!(a.net.gaps.is_empty(), "it joined on to what was here"); assert_eq!(a.house.talk(to).len(), 399 - 330);
    }
}
#[test] fn in_one_talk_from_its_three_dots() {
    for size in BOTH {
        let has = all(400, 12); let (mut a, to) = talk(size, &has); let To::One(i) = to else { panic!() }; a.act(Act::Desk(D::Open(Desk::More(About::Room(i))))); rest(&mut a); assert!(told(&mut a, "ค้นหาในแชทนี้")); press(&mut a, Act::Recall(Do::In(to))); assert!(matches!(a.over, Some(over::Over::Recall(t)) if t == to)); assert_eq!(a.live, "recall", "one can type at once");
        assert!(types(&mut a, "recall", "ค").is_empty() && told(&mut a, "พิมพ์อย่างน้อยสองตัว")); let c = types(&mut a, "recall", "คำที่"); assert_eq!(c[0].1, format!("q={}&in=c-vex", net::encode("คำที่")));
        a.answer(c[0].0, 200, &json!({ "results": (0..12).map(|k| line(200 - k, "c-vex", if k % 2 == 0 { "01a-vex" } else { "01a-me" }, ["", "คำที่", &format!(" {}", 200 - k)])).collect::<Vec<_>>(), "cursor": null }).to_string()); a.frame(); assert!(told(&mut a, "Vex, คำที่ 200")); assert!(!told(&mut a, "ถึงคุณ"), "where goes without saying");
        // wherever the list stands, a row that is cut off at its edge has a name as well
        for _ in 0..14 { a.slide(Pane::Over, [0.0, -17.0]); a.frame(); let v = a.spoken(); assert!(v.iter().all(|s| s.words != "ปุ่ม"), "{size:?}: {:?}", v.iter().filter(|s| s.words == "ปุ่ม").collect::<Vec<_>>()); }
        // up and down choose, and what is chosen comes into sight; return goes there
        assert!(a.names_open()); for _ in 0..20 { a.key("down"); a.tick(0.02); a.frame(); } a.key("up"); for _ in 0..3 { a.tick(0.02); a.frame(); } assert!(spot(&a, Act::Recall(Do::To(true, 10))).is_some(), "{size:?}"); a.asks(); a.typed("คำที่", true); assert!(a.over.is_none()); serve(&mut a, &has); glide(&mut a); assert!(lies(&a, to, "คำที่ 190").is_some() && lit(&a, to, "คำที่ 190"), "{size:?}"); assert_eq!(a.chat, Some(to));
        a.act(Act::Recall(Do::In(to))); assert_eq!(a.text("recall"), "", "begun anew"); a.key("escape"); rest(&mut a); assert!(a.over.is_none());
    }
    // from a small window it opens in the small window
    let has = all(400, 12); let (mut a, to) = talk(BOTH[0], &has); a.act(Act::Tab(Place::Feed)); a.act(Act::Pop(to)); rest(&mut a); a.act(Act::Recall(Do::In(to))); let c = types(&mut a, "recall", "คำที่ 9"); a.answer(c[0].0, 200, &json!({ "results": [line(90, "c-vex", "01a-vex", ["", "คำที่ 9", "0"])], "cursor": null }).to_string()); a.act(Act::Recall(Do::To(true, 0))); serve(&mut a, &has); glide(&mut a); assert_eq!((a.place, a.pop), (Place::Feed, Some(to))); assert!(lies(&a, to, "คำที่ 90").is_some());
    a.act(Act::PopShut); rest(&mut a); assert!(a.net.gaps.is_empty() && a.house.talk(to)[0].text == "คำที่ 370");
    // the talk of a crew has it among its own things
    let mut a = super::crews_by_hand::with(json!(["post"]), false); let to = a.where_is(TALK).expect("known"); a.act(Act::Open(to)); a.act(Act::Crew(crews::Do::Part(0, crews::Part::Talk(0)))); rest(&mut a); assert!(told(&mut a, "ค้นหาในห้องนี้")); press(&mut a, Act::Recall(Do::In(to))); let c = types(&mut a, "recall", "มายัง"); assert!(c[0].1.ends_with(&format!("&in={TALK}")));
}
#[test] fn a_talk_this_machine_does_not_show_is_opened_all_the_same() {
    let (mut a, _) = with_vex(BOTH[0]); let mut l = line(5, "0190dddd-0000-7000-8000-000000000001", "01a-nan", ["", "กระเป๋า", " อยู่ไหน"]); l["with"] = person("01a-nan", "Nan"); l["by"] = person("01a-nan", "Nan"); let mut far = line(4, "0190dddd-0000-7000-8000-000000000002", "01a-vex", ["", "กระเป๋า", ""]); far["crewId"] = json!("cr-9");
    let c = looks(&mut a, "กระเป๋า"); a.answer(c[0].0, 200, &json!({ "results": [l, far], "cursor": null }).to_string()); assert_eq!(a.recall_found().len(), 1, "what nobody here knows is left out, and asked about"); assert!(calls(&a.asks()).iter().any(|c| c.2 == "/api/crews"));
    let nan = one(&a, "01a-nan"); assert!(!a.talks().contains(&nan)); a.act(Act::Recall(Do::To(false, 0))); assert_eq!(a.chat, Some(nan)); assert!(calls(&a.asks()).iter().any(|c| c.2.starts_with("/api/channels/0190dddd-0000-7000-8000-000000000001/messages?limit=60&around=")));
    // whoever signs out leaves nothing of it to the next one
    a.act(Act::SignOut); rest(&mut a); assert!(a.recall_found().is_empty() && a.net.recall[0].is_empty());
}
/// Whoever came back after a while, and reads far back: what does not hang together with the newest goes only once they leave.
#[test] fn a_line_that_was_down_does_not_take_anything_from_under_somebody() {
    let has = all(400, 12); let (mut a, to) = talk(BOTH[0], &has[..300]); let there = a.house.talk(to).len(); a.ask_talk(to, false); serve(&mut a, &has); assert_eq!((a.house.talk(to).len(), a.gaps_in(to)), (there + 30, vec![there])); a.act(Act::Tab(Place::Feed)); rest(&mut a); assert_eq!((a.house.talk(to).len(), a.net.gaps.len()), (30, 0));
    let (mut a, to) = talk(BOTH[0], &has[..300]); a.act(Act::Tab(Place::Feed)); rest(&mut a); a.asks(); a.ask_talk(to, false); serve(&mut a, &has); assert_eq!((a.house.talk(to).len(), a.house.talk(to)[0].text.as_str(), a.net.gaps.len()), (30, "คำที่ 370", 0), "nobody is there: as it always was");
}
