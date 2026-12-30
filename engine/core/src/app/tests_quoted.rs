//! From an answer to what it answers.
use super::*;
use super::with_somebody::BOTH;

pub(super) fn id(n: usize) -> String { format!("0190eeee-0000-7000-8000-{n:012}") }
/// What the server has of the talk with Vex: `n` messages, and the last answers number `re`.
pub(super) fn all(n: usize, re: usize) -> Vec<Value> { (0..n).map(|k| { let mut m = message(&id(k), if k % 3 == 0 { "01a-me" } else { "01a-vex" }, &format!("คำที่ {k}"), MS - 9_000_000 + k as i64 * 1000); if k + 1 == n { m["replyTo"] = json!({ "id": id(re), "authorId": "01a-vex", "content": format!("คำที่ {re}") }); } m }).collect() }
/// The page of them somebody asked for, as the server gives it (worker/do/ChannelDO.ts `list`).
pub(super) fn page<'a>(has: &'a [Value], q: &str) -> Vec<&'a Value> {
    let of = |k: &str| q.split('&').find_map(|p| p.strip_prefix(k)); let n: usize = of("limit=").expect("a limit").parse().unwrap(); let id = |m: &Value| m["id"].as_str().unwrap().to_string();
    if let Some(x) = of("around=") { let to = has.iter().filter(|m| id(m).as_str() <= x).count(); return has[to.saturating_sub(n / 2 + 1)..(to + n - n / 2 - 1).min(has.len())].iter().collect(); }
    if let Some(x) = of("after=") { return has.iter().filter(|m| id(m).as_str() > x).take(n).collect(); } let v: Vec<&Value> = has.iter().filter(|m| of("before=").is_none_or(|x| id(m).as_str() < x)).collect(); v[v.len().saturating_sub(n)..].to_vec()
}
/// Answers whoever asks for messages; gives back what was asked for.
pub(super) fn serve(a: &mut App, has: &[Value]) -> Vec<String> { let mut paths = vec![]; for c in calls(&a.asks()) { let Some((_, q)) = c.2.split_once("/messages?") else { continue }; a.answer(c.0, 200, &json!({ "messages": page(has, q) }).to_string()); paths.push(q.to_string()); } a.frame(); paths }
pub(super) fn talk((w, h): (f32, f32), has: &[Value]) -> (App, To) { let mut a = inside(); a.resize(w, h, 2.0, [0.0; 2]); let to = one(&a, "01a-vex"); a.asks(); a.act(Act::Open(to)); assert_eq!(serve(&mut a, has).len(), 1); rest(&mut a); a.asks(); (a, to) }
pub(super) fn lies(a: &App, to: To, t: &str) -> Option<f32> { a.rows.iter().find(|r| r.0 == to && a.house.talk(to)[r.1].text == t).map(|r| r.2[1]) }
fn quote(a: &App, to: To) -> Act { Act::Answered(to, a.house.talk(to).len() - 1) }
pub(super) fn lit(a: &App, to: To, t: &str) -> bool { a.house.talk(to).iter().find(|m| m.text == t).is_some_and(|m| a.stands_out(to, &m.id) > 0.0) }

#[test] fn what_can_be_seen_already_only_stands_out() {
    for size in BOTH { let (mut a, to) = talk(size, &all(30, 27)); let was = lies(&a, to, "คำที่ 27").expect("seen"); a.act(quote(&a, to)); a.frame(); assert!(lit(&a, to, "คำที่ 27") && !lit(&a, to, "คำที่ 28"), "{size:?}"); assert!(calls(&a.asks()).is_empty()); assert_eq!(lies(&a, to, "คำที่ 27"), Some(was), "nothing moves"); for _ in 0..2 { rest(&mut a); } assert!(!lit(&a, to, "คำที่ 27") && !a.quoting(), "for a moment only"); }
}
#[test] fn one_is_taken_far_back_and_reads_on_from_there() {
    for size in BOTH {
        let has = all(400, 12); let (mut a, to) = talk(size, &has); assert_eq!(a.house.talk(to).len(), 30); let q = quote(&a, to); let first = press(&mut a, q); assert!(a.quoting() && a.notice.is_none(), "it is looked for");
        // (`press` hands what is asked to the shell, so it is answered by its number)
        let c = calls(&first).into_iter().find(|c| c.2.contains("/messages?")).expect("asked"); let q = c.2.split_once('?').unwrap().1; assert_eq!(q, format!("limit=60&around={}", id(12)), "in one go, however far it is"); a.answer(c.0, 200, &json!({ "messages": page(&has, q) }).to_string()); a.frame();
        assert_eq!((a.house.talk(to).len(), a.gaps_in(to)), (72, vec![42]), "{size:?}: from the first one on, a gap, and what was here"); assert!(a.house.talk(to).windows(2).all(|m| m[0].id < m[1].id));
        for _ in 0..30 { a.tick(1.0 / 60.0); a.frame(); } let y = lies(&a, to, "คำที่ 12").expect("in front of you"); assert!(lit(&a, to, "คำที่ 12") && y > a.top && y < a.h * 0.6, "{size:?} {y}"); assert!(lies(&a, to, "คำที่ 399").is_none());
        for _ in 0..3 { rest(&mut a); } assert_eq!(lies(&a, to, "คำที่ 12"), Some(y), "and there one stays"); assert!(!a.quoting());
        // read on from there it closes, and nothing is left out between
        let mut asked = 0; for _ in 0..600 { a.slide(Pane::Talk(to), [0.0, -90.0]); a.tick(1.0 / 60.0); a.frame(); asked += serve(&mut a, &has).len(); } assert!(lies(&a, to, "คำที่ 399").is_some()); assert_eq!((a.house.talk(to).len(), a.gaps_in(to), a.net.gaps.len()), (400, vec![], 0), "{size:?}"); assert!(asked <= 9, "{asked}"); assert!(a.house.talk(to).windows(2).all(|m| m[0].id < m[1].id));
        // the very first of them: as far up as it goes, and no further
        let k = a.house.talk(to).len() - 1; a.house.talk_mut(to)[k].re.as_mut().unwrap().id = id(0); a.act(quote(&a, to)); for _ in 0..40 { a.tick(1.0 / 60.0); a.frame(); } let r = a.rolls[&Pane::Talk(to)]; assert!(lies(&a, to, "คำที่ 0").is_some() && r[0] <= r[1] + 0.5, "{r:?}");
    }
}
#[test] fn what_was_deleted_is_said_to_be() {
    for size in BOTH {
        // the server has it no more, and did not say so yet
        let mut has = all(180, 90); has.remove(90); let (mut a, to) = talk(size, &has); a.act(quote(&a, to)); for _ in 0..5 { serve(&mut a, &has); } assert_eq!(a.notice.as_ref().map(|n| n.0.as_str()), Some("ข้อความนี้ถูกลบแล้ว")); assert!(!a.quoting()); assert_eq!((a.house.talk(to).len(), a.net.gaps.len()), (30, 0), "and one stays where one is");
        let q = a.house.talk(to).last().unwrap().re.clone().unwrap(); assert!(q.gone && q.text == "ข้อความนี้ถูกลบแล้ว", "nor is it repeated any longer"); a.notice = None; a.act(quote(&a, to)); assert!(a.notice.is_some() && calls(&a.asks()).is_empty());
        // taken back while one looks at the answer
        let (mut a, to) = talk(size, &all(30, 27)); say(&mut a, "MESSAGE_DELETE", json!({ "channelId": "c-vex", "id": id(27) })); assert!(a.house.talk(to).last().unwrap().re.as_ref().unwrap().gone);
    }
}
#[test] fn whoever_turns_away_meanwhile_stays_where_they_are() {
    for size in BOTH {
        let has = all(400, 12); let (mut a, to) = talk(size, &has); a.act(quote(&a, to)); a.slide(Pane::Talk(to), [0.0, 60.0]); assert!(!a.quoting()); let n = (0..5).map(|_| serve(&mut a, &has).len()).sum::<usize>(); assert_eq!(n, 1, "only the page that was on its way"); rest(&mut a); assert!(lies(&a, to, "คำที่ 12").is_none());
        // no line: it says so, and does not go on
        let (mut a, to) = talk(size, &has); a.act(quote(&a, to)); let c = calls(&a.asks()).into_iter().find(|c| c.2.contains("/messages?")).expect("asked").0; a.answer(c, 0, ""); assert!(!a.quoting()); assert_eq!(a.notice.as_ref().map(|n| n.0.as_str()), Some("ต่อเน็ตไม่ได้ ลองอีกครั้ง")); assert!(!a.house.talk(to).last().unwrap().re.as_ref().unwrap().gone);
        // elsewhere by then
        a.act(quote(&a, to)); a.act(Act::Tab(Place::Feed)); rest(&mut a); for _ in 0..3 { serve(&mut a, &has); } assert!(!a.quoting());
    }
}
#[test] fn an_answer_to_what_had_not_arrived_yet_finds_it_all_the_same() {
    let (mut a, to) = talk(BOTH[1], &all(3, 1)); a.typed("หนึ่ง", true); let c = calls(&a.asks()).into_iter().find(|c| c.1 == "POST").expect("sent"); let k = a.house.talk(to).len() - 1; a.act(Act::Reply(to, k)); a.typed("สอง", true); let mut m = message(&id(500), "01a-me", "หนึ่ง", MS); m["nonce"] = c.3["nonce"].clone(); a.answer(c.0, 200, &json!({ "message": m }).to_string());
    let c = calls(&a.asks()).into_iter().find(|c| c.1 == "POST").expect("the second goes"); assert_eq!(c.3["replyToId"], json!(id(500)));
}
/// Whoever was led far back finds the way to where they were; not once they are there, or past it.
#[test] fn and_back_again_to_the_answer() {
    for size in BOTH {
        let mut has = all(200, 30); has[190]["replyTo"] = json!({ "id": id(60), "authorId": "01a-vex", "content": "คำที่ 60" }); let (mut a, to) = talk(size, &has); let pane = Pane::Talk(to); let there = |a: &App| spot(a, Act::Latest(pane)).is_some(); let go = |a: &mut App, k: usize| { let k = a.house.talk(to).len() - (200 - k); a.act(Act::Answered(to, k)); for _ in 0..4 { serve(a, &has); } for _ in 0..30 { a.tick(1.0 / 60.0); a.frame(); } };
        a.slide(pane, [0.0, 200.0]); rest(&mut a); assert!(!there(&a), "{size:?}: whoever turned back themselves knows the way"); go(&mut a, 190); assert!(lies(&a, to, "คำที่ 60").is_some() && there(&a), "{size:?}"); assert!(a.spoken().iter().any(|s| s.words == "กลับไปที่เดิม"));
        press(&mut a, Act::Latest(pane)); assert!(lies(&a, to, "คำที่ 190").is_some() && !there(&a), "{size:?}: and it is not offered any longer"); go(&mut a, 199); assert!(there(&a)); for _ in 0..400 { a.slide(pane, [0.0, -90.0]); a.tick(1.0 / 60.0); a.frame(); } assert!(lies(&a, to, "คำที่ 199").is_some() && !there(&a), "{size:?}: gone back by hand");
        // what is new comes first
        go(&mut a, 199); say(&mut a, "MESSAGE_CREATE", message(&id(700), "01a-vex", "ใหม่", MS)); rest(&mut a); assert!(a.spoken().iter().any(|s| s.words == "ข้อความใหม่")); press(&mut a, Act::Latest(pane)); assert!(lies(&a, to, "ใหม่").is_some() && !there(&a), "{size:?}");
    }
}
/// What lies far below is not measured each time (stays.rs, `Highs`), and everything lies where it would if it were.
#[test] fn far_back_everything_lies_where_it_should() {
    for size in BOTH {
        let has = all(500, 3); let (mut a, to) = talk(size, &has); for _ in 0..9 { a.ask_before(to, 100); serve(&mut a, &has); } assert_eq!(a.house.talk(to).len(), 500); let pane = Pane::Talk(to); let same = |a: &mut App, what: &str| { a.frame(); let was = a.rows.clone(); a.stays.forget_highs(); a.frame(); assert_eq!(a.rows, was, "{size:?}: {what}"); };
        a.act(quote(&a, to)); for _ in 0..9 { serve(&mut a, &has); } for _ in 0..40 { a.tick(1.0 / 60.0); a.frame(); } assert!(lies(&a, to, "คำที่ 3").is_some()); same(&mut a, "far back");
        // somebody writes, and something far below gets higher: here nothing moves, and it is right when one comes there
        let y = lies(&a, to, "คำที่ 3"); say(&mut a, "MESSAGE_CREATE", message(&id(700), "01a-vex", "ใหม่", MS)); for k in [300, 420] { say(&mut a, "REACTION_ADD", json!({ "channelId": "c-vex", "messageId": id(k), "userId": "01a-vex", "emoji": "🔥" })); } say(&mut a, "MESSAGE_UPDATE", message(&id(410), "01a-vex", &"ยาวมาก ".repeat(60), MS)); a.frame(); assert_eq!(lies(&a, to, "คำที่ 3"), y);
        for step in 0..90 { a.slide(pane, [0.0, -400.0]); a.tick(1.0 / 60.0); a.frame(); if step % 9 == 0 { let seen: Vec<_> = a.rows.iter().filter(|r| r.0 == to).map(|r| (r.1, r.2[3].round() as i32)).collect(); a.stays.forget_highs(); a.frame(); assert_eq!(a.rows.iter().filter(|r| r.0 == to).map(|r| (r.1, r.2[3].round() as i32)).collect::<Vec<_>>(), seen, "{size:?}: on the way down, {step}"); } } assert!(lies(&a, to, "ใหม่").is_some(), "{size:?}: down to the last");
        a.resize(size.0 - 40.0, size.1, 2.0, [0.0; 2]); same(&mut a, "in another width");
    }
}
