//! A browser everybody here looks at: with a pretend server, and a pretend page in place of the one its picture comes to.
use super::*;
use super::crews_by_hand::with;
use super::super::{browse::Do, show};

const TALK: &str = "0190cccc-0000-7000-8000-000000000001"; const CHAT: &str = "0190dddd-0000-7000-8000-000000000001"; const SID: &str = "0190eeee-0000-7000-8000-000000000001";
const BOTH: [(f32, f32); 2] = [(1470.0, 849.0), (402.0, 874.0)];
/// In the talk of a crew, or in a chat with Vex; `touch`: with fingers.
fn here((w, h): (f32, f32), crew: bool) -> (App, To) {
    let mut a = with(json!(["post"]), false); let small = w < 760.0; a.resize(w, h, 2.0, if small { [62.0, 34.0] } else { [0.0; 2] }); a.touch.on = small; a.clock(MS, TZ); a.carries(true); a.together.page = true; let i = a.meet(&person("01a-vex", "Vex")); a.house.rooms[i].bond = Bond::Friend; a.house.rooms[i].chat = Some(CHAT.into());
    let to = if crew { a.where_is(TALK).expect("known") } else { To::One(i) }; a.act(Act::Open(to)); rest(&mut a); a.asks(); a.live(); (a, to)
}
fn words(a: &mut App) -> String { a.frame(); a.spoken().into_iter().map(|s| s.words).collect::<Vec<_>>().join(" | ") }
fn told(a: &mut App) -> Option<Value> { a.frame(); a.live().map(|l| serde_json::to_value(&l).expect("says it")) }
fn wait(a: &mut App, s: f32) { let mut t = 0.0; while t < s { a.tick(0.05); a.frame(); t += 0.05; } }
fn me(a: &App) -> String { a.house.rooms[0].id.clone() }
fn page(a: &mut App, v: Value) { a.live_said(&v.to_string()); a.frame(); }
fn asked(a: &mut App) -> Vec<(u32, String, String, Value)> { calls(&a.asks()).into_iter().filter(|c| c.2.contains("portal")).collect() }
fn does(a: &mut App, act: Act) -> Vec<(u32, String, String, Value)> { let first = press(a, act); let mut v = calls(&first); v.extend(calls(&a.asks())); v.retain(|c| c.2.contains("portal")); v }
/// What the page is to pass on, in order.
fn hands(a: &mut App) -> Vec<Value> { a.asks().iter().filter_map(|x| if let Ask::Hand { text } = x { serde_json::from_str::<Vec<Value>>(text).ok() } else { None }).flatten().collect() }
fn free(a: &mut App, to: To) { let id = a.chat_of(to).expect("known"); a.web_may(&id, &json!({ "portal": null, "cloud": "ok" })); a.frame(); }
fn portal(chat: &str, host: &str, who: &[&str]) -> Value { json!({ "channelId": chat, "sid": SID, "hostId": host, "cloud": true, "since": MS, "viewers": who }) }
fn pass(open: bool) -> Value { let mut p = json!({ "url": "ws://127.0.0.1:1", "token": "way-in" }); if open { p["open"] = json!("http://127.0.0.1:1/browse/open"); p["ticket"] = json!("a-ticket"); } p }
fn state(who: &[&str], hand: Option<&str>, more: Value) -> Value { let mut s = json!({ "v": 1, "page": { "url": "https://aroi.example/rice", "title": "ข้าวมันไก่", "loading": false, "back": true, "fwd": false, "home": false }, "vp": { "w": 1280, "h": 720 }, "people": who.iter().enumerate().map(|(n, id)| json!({ "id": id, "n": n })).collect::<Vec<_>>(), "driver": hand, "dialog": null, "edit": false, "until": MS + 9_000_000 }); for (k, v) in more.as_object().into_iter().flatten() { s[k] = v.clone(); } s }
fn turn(a: &mut App) -> i64 { a.together.new = true; told(a).expect("told")["tab"]["turn"].as_i64().expect("in one") }
/// In one of one's own, with Vex, and it is there to be seen.
fn within(a: &mut App, to: To) -> i64 {
    free(a, to); press(a, Act::Show(show::Do::Sofa(to))); rest(a); free(a, to); let c = does(a, Act::Browse(Do::Open(to))); let id = a.chat_of(to).expect("known"); assert_eq!((c[0].1.as_str(), c[0].2.as_str(), &c[0].3), ("POST", format!("/api/channels/{id}/portal/cloud").as_str(), &json!({ "op": "open" }))); let i = me(a);
    a.answer(c[0].0, 200, &json!({ "portal": portal(&id, &i, &[&i]), "pass": pass(true) }).to_string()); let t = told(a).expect("told"); assert_eq!((&t["tab"]["ticket"], &t["tab"]["token"]), (&json!("a-ticket"), &json!("way-in"))); let n = turn(a);
    page(a, json!({ "t": "tab", "turn": n, "is": "on" })); page(a, json!({ "t": "tab", "turn": n, "state": state(&[&i, "01a-vex"], None, json!({})) })); page(a, json!({ "t": "pics", "shapes": { ":tab": 1.778 } })); rest(a); if a.touch.on { assert!(a.web_large(to), "whoever opens one wants to use it"); a.act(Act::Browse(Do::Small)); rest(a); } a.frame(); a.asks(); n
}
/// With all of a phone's window for it.
fn grown(a: &mut App, to: To) -> i64 { let n = within(a, to); press(a, Act::Browse(Do::Large)); rest(a); assert!(a.web_large(to)); a.asks(); n }
fn face(a: &App) -> [f32; 4] { let h = a.hits.iter().find(|h| h.act == Act::Browse(Do::Face)).expect("a picture"); [h.c[0] - h.half[0], h.c[1] - h.half[1], h.half[0] * 2.0, h.half[1] * 2.0] }

#[test] fn whoever_opens_one_is_in_it_and_the_others_hear_of_it() {
    for size in BOTH { for crew in [true, false] {
        let (mut a, to) = here(size, crew); assert!(!a.can_browse(to), "not before the server says so"); free(&mut a, to); assert!(a.can_browse(to)); within(&mut a, to); let t = { a.together.new = true; told(&mut a).expect("told") }; assert_eq!(t["tab"]["who"].as_array().map(|w| w.len()), Some(1), "Vex' pointer has a name, and mine is the one I see"); assert_eq!(t["tab"]["who"][0]["name"], "Vex");
        let f = face(&a); assert!(f[0] >= 0.0 && f[0] + f[2] <= size.0 + 0.5 && f[1] >= a.safe[0] && (f[2] / f[3] - 16.0 / 9.0).abs() < 0.03, "{size:?} {crew}: {f:?}"); let p = t["panes"].as_array().expect("some").iter().find(|p| p["kind"] == "tab").expect("a place for its picture").clone(); assert!((p["at"][0].as_f64().expect("x") as f32 - f[0]).abs() < 1.0);
        // nothing of ours lies on the page
        for h in a.hits.iter().filter(|h| !matches!(h.act, Act::Panel | Act::Pane(_) | Act::Nothing | Act::Browse(Do::Face))) { let d = [(h.c[0] - f[0] - f[2] / 2.0).abs(), (h.c[1] - f[1] - f[3] / 2.0).abs()]; assert!(d[0] >= f[2] / 2.0 + h.half[0] - 1.0 || d[1] >= f[3] / 2.0 + h.half[1] - 9.0, "{size:?} {crew}: {:?} lies on the page", h.act); }
        let w = words(&mut a); assert!(w.contains("ว่างอยู่") && w.contains("aroi.example"), "{size:?} {crew}: {w}"); assert!(!a.can_browse(to), "one at a time");
        // over for everybody: said to the browser first
        assert!(spot(&a, Act::Browse(Do::Go)).is_some()); a.asks(); a.act(Act::Browse(Do::End)); assert_eq!(hands(&mut a), vec![json!({ "t": "end" })]); assert_eq!(told(&mut a).expect("told")["tab"], Value::Null); assert!(!a.in_any_web());
    } }
}
#[test] fn the_others_see_that_it_is_open_and_come() {
    for size in BOTH { for crew in [true, false] {
        let (mut a, to) = here(size, crew); let id = a.chat_of(to).expect("known"); if crew { say(&mut a, "CREW_WEB", json!({ "crewId": "cr-1", "roomId": TALK, "web": { "sid": SID, "n": 1, "since": MS, "who": [person("01a-vex", "Vex")] } })); } else { say(&mut a, "PORTAL_UPDATE", json!({ "channelId": id, "portal": portal(&id, "01a-vex", &["01a-vex"]) })); } rest(&mut a);
        let w = words(&mut a); assert!(w.contains("เปิดเว็บด้วยกันอยู่") && w.contains("Vex"), "{size:?} {crew}: {w}"); if crew { a.act(Act::Crew(crews::Do::To(0))); rest(&mut a); assert!(spot(&a, Act::Browse(Do::Come(to))).is_some(), "{size:?}: on its front"); a.act(Act::Open(to)); rest(&mut a); }
        let c = does(&mut a, Act::Browse(Do::Come(to))); assert_eq!(c[0].3, json!({ "op": "join", "sid": SID })); a.answer(c[0].0, 200, &json!({ "portal": portal(&id, "01a-vex", &["01a-vex"]), "pass": pass(false) }).to_string()); let t = told(&mut a).expect("told"); assert!(t["tab"]["ticket"].is_null() && t["tab"]["token"] == "way-in"); let n = turn(&mut a); let i = me(&a);
        page(&mut a, json!({ "t": "tab", "turn": n, "state": state(&["01a-vex", &i], Some("01a-vex"), json!({})) })); rest(&mut a); let w = words(&mut a); assert!(w.contains("Vex กำลังใช้อยู่"), "{size:?} {crew}: {w}"); assert!(spot(&a, Act::Browse(Do::End)).is_none(), "whose it is not cannot end it");
        // it is over: why is said there, and can be put away
        page(&mut a, json!({ "t": "tab", "turn": n, "is": "off", "why": "ended" })); assert!(!a.in_any_web()); assert!(words(&mut a).contains("คนที่เปิดปิดไปแล้ว")); press(&mut a, Act::Browse(Do::Read)); assert!(!words(&mut a).contains("คนที่เปิดปิดไปแล้ว"));
    } }
}
#[test] fn what_a_mouse_does_is_done_to_the_page() {
    let (mut a, to) = here(BOTH[0], true); within(&mut a, to); let f = face(&a); let at = |x: f32, y: f32| [f[0] + f[2] * x, f[1] + f[3] * y]; let near = |v: &Value, x: f64| (v.as_f64().expect("a number") - x).abs() < 0.01;
    let p = at(0.25, 0.5); assert!(!a.points(p[0], p[1]), "the page has its own pointer"); a.tick(0.05); let h = hands(&mut a); assert!(h.len() == 1 && h[0]["t"] == "p" && near(&h[0]["x"], 0.25) && near(&h[0]["y"], 0.5), "{h:?}");
    a.down(p[0], p[1]); a.up(); let h = hands(&mut a); assert_eq!(h.iter().map(|m| format!("{}{}{}", m["t"].as_str().expect("t"), m["a"].as_str().unwrap_or(""), m["n"])).collect::<Vec<_>>(), ["md1", "mu1"], "{h:?}"); a.down(p[0], p[1]); a.up(); assert!(hands(&mut a).iter().all(|m| m["n"] == 2), "twice, quickly");
    // something is dragged: it goes along, and is let go where the mouse is, also beside the picture
    wait(&mut a, 1.0); hands(&mut a); a.down(p[0], p[1]); let q = at(0.5, 0.6); a.moved(q[0], q[1]); a.tick(0.05); a.moved(f[0] + f[2] + 40.0, q[1]); a.up(); let h = hands(&mut a); assert!(h.first().is_some_and(|m| m["a"] == "d") && h.last().is_some_and(|m| m["a"] == "u" && m["x"] == 1.0) && h.iter().any(|m| m["t"] == "p" && near(&m["x"], 0.5)), "{h:?}");
    a.wheel(p[0], p[1], 0.0, -30.0, 1); a.tick(0.05); let h = hands(&mut a); let w = h.iter().find(|m| m["t"] == "w").expect("it scrolls"); assert!(w["dy"].as_f64().expect("down") > 30.0, "as far as the picture would go: the page is larger than it: {w}");
    a.second(p[0], p[1]); assert!(hands(&mut a).iter().all(|m| m["b"] == 2)); a.points(4.0, 4.0); a.tick(0.05); assert!(hands(&mut a).iter().any(|m| m["x"] == -1.0), "and away from it again"); a.points(5.0, 5.0); a.tick(0.05); assert!(hands(&mut a).is_empty());
}
#[test] fn a_finger_taps_and_scrolls_and_never_drags() {
    let (mut a, to) = here(BOTH[1], false); grown(&mut a, to); let f = face(&a); let p = [f[0] + f[2] * 0.5, f[1] + f[3] * 0.5]; a.down(p[0], p[1]); assert!(hands(&mut a).is_empty(), "it could still scroll"); a.up(); assert_eq!(hands(&mut a).iter().filter(|m| m["t"] == "m").count(), 2);
    a.down(p[0], p[1]); for k in 1..8 { a.moved(p[0], p[1] - k as f32 * 9.0); a.tick(0.016); } a.up(); a.tick(0.05); let h = hands(&mut a); assert!(h.iter().all(|m| m["t"] == "w") && h.iter().map(|m| m["dy"].as_f64().expect("dy")).sum::<f64>() > 60.0, "{h:?}");
    a.down(p[0], p[1]); wait(&mut a, 0.8); a.up(); let h = hands(&mut a); assert!(h.iter().filter(|m| m["t"] == "m").all(|m| m["b"] == 2) && h.iter().filter(|m| m["t"] == "m").count() == 2, "a finger that stays is the other button, once: {h:?}");
}
#[test] fn on_a_phone_it_has_the_whole_window_and_fingers_move_it() {
    let (mut a, to) = here(BOTH[1], false); let n = within(&mut a, to); let i = me(&a); let f = face(&a); a.down(f[0] + 50.0, f[1] + 50.0); a.up(); assert!(hands(&mut a).is_empty(), "too small to be pressed: it becomes large"); rest(&mut a); assert!(a.web_large(to)); a.frame(); a.asks();
    let (p, f) = (a.webs.place, a.webs.face); assert!(p[2] == 402.0 && p[3] > 560.0 && f[2] > 402.0 * 2.0 && f[3] >= p[3] - 0.5, "large enough to be read: {p:?} {f:?}"); for h in a.hits.iter().filter(|h| !matches!(h.act, Act::Panel | Act::Pane(_) | Act::Nothing | Act::Browse(Do::Face))) { assert!(h.c[1] + h.half[1] <= p[1] + 9.0 || h.c[1] - h.half[1] >= p[1] + p[3] - 9.0, "{:?} lies on the page", h.act); }
    let t = { a.together.new = true; told(&mut a).expect("told") }; let pane = &t["panes"][0]; assert!(pane["at"][2].as_f64().expect("wide") > 800.0 && pane["cut"][2] == 402.0, "it is cut where the window ends: {pane}");
    let slide = |a: &mut App, d: [f32; 2]| { let c = [201.0, 460.0]; a.down(c[0], c[1]); for k in 1..=10 { a.moved(c[0] + d[0] * k as f32 / 10.0, c[1] + d[1] * k as f32 / 10.0); a.tick(0.03); a.frame(); } wait(a, 0.3); a.up(); wait(a, 3.0); hands(a) };
    let h = slide(&mut a, [-90.0, 0.0]); assert!(h.is_empty() && a.webs.face[0] < f[0] - 80.0, "sideways the picture moves, and nobody else sees that: {h:?}"); let h = slide(&mut a, [0.0, -90.0]); assert!(h.iter().all(|m| m["t"] == "w") && h.iter().map(|m| m["dy"].as_f64().expect("dy")).sum::<f64>() > 60.0, "down there is no more of it: the page scrolls: {h:?}");
    // two fingers: what lies between them stays there
    let was = a.webs.face; let spot = |a: &App| [(201.0 - a.webs.face[0]) / a.webs.face[2], (400.0 - a.webs.face[1]) / a.webs.face[3]]; let u = spot(&a); a.down(151.0, 400.0); assert!(a.pinch([151.0, 400.0], [251.0, 400.0])); for k in 1..=6 { let d = 50.0 + k as f32 * 8.0; assert!(a.pinch([201.0 - d, 400.0], [201.0 + d, 400.0])); a.tick(0.016); a.frame(); } let v = spot(&a); assert!(a.webs.face[2] > was[2] * 1.6 && (u[0] - v[0]).abs() + (u[1] - v[1]).abs() < 0.01, "{u:?} {v:?}"); a.moved(300.0, 430.0); a.up(); let h = hands(&mut a); assert!(h.is_empty(), "nothing was pressed: {h:?}");
    a.down(20.0, 400.0); a.pinch([20.0, 400.0], [380.0, 400.0]); for k in 1..=9 { let d = 180.0 - k as f32 * 19.0; a.pinch([201.0 - d, 400.0], [201.0 + d, 400.0]); a.frame(); } a.up(); a.frame(); assert!((a.webs.face[2] - 402.0).abs() < 1.0, "all of it, and no smaller: {:?}", a.webs.face); hands(&mut a);
    // somebody else has it: one may look around in it, and does not take it from them
    page(&mut a, json!({ "t": "tab", "turn": n, "state": state(&["01a-vex", &i], Some("01a-vex"), json!({})) })); assert!(slide(&mut a, [0.0, -90.0]).is_empty());
    // what is said meanwhile is there, and the talk is one press away; so is the way back
    assert!(!words(&mut a).contains("ร้านไหนดี")); say(&mut a, "MESSAGE_CREATE", json!({ "id": "0190bbbb-0000-7000-8000-000000000070", "channelId": CHAT, "authorId": "01a-vex", "content": "ร้านไหนดี", "createdAt": MS + 1000 })); rest(&mut a); assert!(words(&mut a).contains("ร้านไหนดี")); a.asks(); press(&mut a, Act::Browse(Do::Small)); rest(&mut a); assert!(!a.web_large(to) && a.in_web(to));
    press(&mut a, Act::Browse(Do::Large)); a.act(Act::Back); assert!(!a.web_large(to) && a.chat == Some(to), "back is to the talk, and not out of it");
}
#[test] fn what_one_writes_in_is_seen_over_the_keyboard() {
    let (mut a, to) = here(BOTH[1], false); let n = grown(&mut a, to); let i = me(&a); let p = a.webs.place; let at = [200.0, p[1] + p[3] - 30.0]; let u = (at[1] - a.webs.face[1]) / a.webs.face[3]; a.down(at[0], at[1]); a.up(); page(&mut a, json!({ "t": "tab", "turn": n, "state": state(&[&i], Some(&i), json!({ "edit": true })) })); for k in 1..=15 { a.keyboard(336.0 * k as f32 / 15.0); a.tick(1.0 / 60.0); a.frame(); } rest(&mut a); a.frame();
    let (q, f) = (a.webs.place, a.webs.face); let y = f[1] + u * f[3]; assert!(a.types_in_web(to) && q[1] + q[3] < 874.0 - 336.0 && y > q[1] + 20.0 && y < q[1] + q[3] - 10.0, "{y} in {q:?}");
}
#[test] fn what_is_typed_goes_to_the_page_letter_by_letter() {
    for size in BOTH {
        let (mut a, to) = here(size, true); let n = if size.0 < 760.0 { grown(&mut a, to) } else { within(&mut a, to) }; let i = me(&a); let f = face(&a); a.down(f[0] + 20.0, f[1] + 20.0); a.up(); hands(&mut a); page(&mut a, json!({ "t": "tab", "turn": n, "state": state(&[&i, "01a-vex"], Some(&i), json!({ "edit": true })) })); rest(&mut a); assert!(a.types_in_web(to), "{size:?}: its caret stands in a field, and I pressed there"); hands(&mut a);
        let field = a.text("web").to_string(); a.typed(&format!("{field}สวัส"), false); a.typed(&format!("{field}สวัสดี"), false); let h = hands(&mut a); assert_eq!(h.iter().map(|m| m["text"].as_str().expect("words")).collect::<Vec<_>>(), ["สวัส", "ดี"]);
        a.typed(&format!("{field}สวัส"), false); let h = hands(&mut a); assert!(h.len() == 4 && h.iter().all(|m| m["key"] == "Backspace"), "two are taken away: {h:?}"); a.typed(&field[..field.len() - 3], false); assert!(hands(&mut a).iter().any(|m| m["key"] == "Backspace"), "and what stood there before"); a.typed(&format!("{}x", a.text("web")), true); assert!(hands(&mut a).iter().any(|m| m["key"] == "Enter"));
        // nobody in the talk reads it
        assert!(a.house.talk(to).iter().all(|m| !m.text.contains("สวัส"))); page(&mut a, json!({ "t": "tab", "turn": n, "state": state(&[&i, "01a-vex"], Some(&i), json!({ "edit": false })) })); rest(&mut a); assert!(!a.types_in_web(to), "{size:?}: and the keyboard is the talk's again");
    }
}
#[test] fn the_page_asks_and_the_address_is_typed() {
    for size in BOTH {
        let (mut a, to) = here(size, true); let n = within(&mut a, to); let i = me(&a); page(&mut a, json!({ "t": "tab", "turn": n, "state": state(&[&i], Some(&i), json!({ "dialog": { "id": 4, "kind": "confirm", "text": "ลบทั้งหมดเลยไหม", "site": "aroi.example" } })) })); rest(&mut a); assert!(words(&mut a).contains("ลบทั้งหมดเลยไหม"), "{size:?}"); a.asks(); a.act(Act::Browse(Do::Yes)); assert_eq!(hands(&mut a), vec![json!({ "t": "dlg", "id": 4, "ok": true })]);
        press(&mut a, Act::Type("site")); a.typed("  ข้าวมันไก่ ", true); let h = hands(&mut a); assert!(h.contains(&json!({ "t": "nav", "a": "go", "text": "ข้าวมันไก่" })), "{size:?}: {h:?}"); a.act(Act::Browse(Do::Back)); assert_eq!(hands(&mut a), vec![json!({ "t": "nav", "a": "back" })]); a.act(Act::Browse(Do::Fwd)); assert!(hands(&mut a).is_empty(), "there is nothing to go on to");
        // refused, and why
        page(&mut a, json!({ "t": "tab", "turn": n, "no": "site" })); assert!(a.notice.as_ref().is_some_and(|t| t.0.contains("เว็บนี้เปิดตรงนี้ไม่ได้"))); let _ = to;
    }
}
#[test] fn one_thing_at_a_time_and_the_way_back() {
    for size in BOTH {
        let (mut a, to) = here(size, true); within(&mut a, to); a.act(Act::Tab(Place::Feed)); rest(&mut a); let t = { a.together.new = true; told(&mut a).expect("told") }; assert!(t["tab"].is_object() && t["panes"].as_array().expect("some").is_empty(), "{size:?}: it goes on, and its picture lies nowhere"); assert!(words(&mut a).contains("ข้าวมันไก่")); press(&mut a, Act::Browse(Do::There)); rest(&mut a); assert!(a.at_web(), "{size:?}: back at it"); face(&a);
        // everybody else has gone and it is mine: then it is over
        a.house.talk_mut(to); a.asks(); let n = turn(&mut a); let i = me(&a); page(&mut a, json!({ "t": "tab", "turn": n, "state": state(&[&i], None, json!({})) })); press(&mut a, Act::Browse(Do::Go)); assert!(!a.in_any_web());
        // all of them are in use: that is said, and nobody is asked
        let id = a.chat_of(to).expect("known"); a.web_seen(&id, &Value::Null); a.web_may(&id, &json!({ "portal": null, "cloud": "full" })); a.asks(); a.act(Act::Browse(Do::Open(to))); assert!(asked(&mut a).is_empty()); a.web_may(&id, &json!({ "portal": null })); assert!(!a.can_browse(to), "{size:?}: none can be had from here"); a.show_over(TALK); let _ = show::Kind::Watch;
    }
}
#[test] fn who_was_thrown_out_is_out_of_the_browser_too() { let (mut a, to) = here(BOTH[0], true); within(&mut a, to); a.show_over(TALK); assert!(!a.in_any_web() && !a.web_open(to)); }
/// Round 53: nobody could tell whose it was just now, or how to get it.
#[test] fn whose_hands_are_on_it_is_said_and_how_one_gets_a_turn() {
    for size in BOTH { for large in [false, true] {
        if large && size.0 > 760.0 { continue; } let (mut a, to) = here(size, false); let n = if large { grown(&mut a, to) } else { within(&mut a, to) }; let i = me(&a); let is = |a: &mut App, hand: Option<&str>, more: Value| { page(a, json!({ "t": "tab", "turn": n, "state": state(&[&i, "01a-vex"], hand, more) })); rest(a); hands(a); words(a) };
        assert!(is(&mut a, None, json!({})).contains("ว่างอยู่") && spot(&a, Act::Browse(Do::Ask)).is_none(), "{size:?}: nobody has to be asked");
        // Vex has it: one asks, and she hears of it; one waits, or not after all
        assert!(is(&mut a, Some("01a-vex"), json!({})).contains("Vex กำลังใช้อยู่"), "{size:?}"); assert!(is(&mut a, Some("01a-vex"), json!({ "edit": true })).contains("Vex กำลังพิมพ์อยู่")); assert!(spot(&a, Act::Browse(Do::Ask)).is_some()); a.act(Act::Browse(Do::Ask)); assert_eq!(hands(&mut a), vec![json!({ "t": "take" })]);
        assert!(is(&mut a, Some("01a-vex"), json!({ "asking": [&i] })).contains("บอก Vex แล้ว เดี๋ยวถึงตาคุณ")); assert!(spot(&a, Act::Browse(Do::Ask)).is_none()); assert!(spot(&a, Act::Browse(Do::Pass)).is_some()); a.act(Act::Browse(Do::Pass)); assert_eq!(hands(&mut a), vec![json!({ "t": "drop" })]);
        // it comes to me: that is said, wherever I look
        is(&mut a, Some("01a-vex"), json!({ "asking": [&i] })); a.notice = None; let w = is(&mut a, Some(&i), json!({})); assert!(w.contains("ตาคุณ"), "{size:?}: {w}"); assert_eq!(a.notice.as_ref().is_some_and(|t| t.0 == "ถึงตาคุณแล้ว"), !large, "{size:?}: where the line is all there is, nothing lies on the keys");
        // and now she asks
        assert!(is(&mut a, Some(&i), json!({ "asking": ["01a-vex"] })).contains("Vex ขอใช้ต่อ")); assert!(spot(&a, Act::Browse(Do::Pass)).is_some()); a.act(Act::Browse(Do::Pass)); assert_eq!(hands(&mut a), vec![json!({ "t": "drop" })]);
        for h in a.hits.iter().filter(|h| matches!(h.act, Act::Browse(d) if d != Do::Face)) { assert!(h.c[0] - h.half[0] >= -1.0 && h.c[0] + h.half[0] <= a.w + 1.0, "{size:?}: {:?} is in the window", h.act); }
    } }
}
#[test] fn where_none_can_be_opened_the_button_says_why() {
    for size in BOTH { for (more, short, long) in [(json!({ "portal": null, "cloud": "full" }), "เต็มอยู่", "ตอนนี้เต็มอยู่"), (json!({ "portal": null, "not": "shut" }), "ปิดอยู่", "ตอนนี้ปิดอยู่"), (json!({ "portal": null, "not": "far" }), "ใช้ได้ในไทย", "ใช้ได้เฉพาะในไทย")] {
        let (mut a, to) = here(size, false); let id = a.chat_of(to).expect("known"); a.web_may(&id, &more); press(&mut a, Act::Show(show::Do::Sofa(to))); rest(&mut a); assert!(words(&mut a).contains(short), "{size:?} {short}"); a.asks(); press(&mut a, Act::Browse(Do::Open(to))); assert!(a.notice.as_ref().is_some_and(|t| t.0.contains(long)), "{size:?} {long}"); assert!(!a.in_any_web());
        // one is open there already, by somebody who can
        let far = more["not"] == "far"; say(&mut a, "PORTAL_UPDATE", json!({ "channelId": id, "portal": portal(&id, "01a-vex", &["01a-vex"]) })); rest(&mut a); a.frame(); assert_eq!(spot(&a, Act::Browse(Do::Come(to))).is_none(), far, "{size:?} {short}: from abroad there is no door, and it says so"); assert_eq!(words(&mut a).contains("ใช้ได้เฉพาะในไทย"), far);
    } }
}
#[test] fn what_may_be_better_the_next_time_can_be_opened_again_at_once() {
    for size in BOTH { for (why, again) in [("far", true), ("lost", true), ("crashed", true), ("time", true), ("ended", false), ("server", true)] {
        let (mut a, to) = here(size, false); let n = within(&mut a, to); let id = a.chat_of(to).expect("known"); a.web_seen(&id, &Value::Null); if a.in_any_web() { page(&mut a, json!({ "t": "tab", "turn": n, "is": "off", "why": why })); } else { continue; } a.web_seen(&id, &Value::Null); rest(&mut a); a.frame(); assert_eq!(spot(&a, Act::Browse(Do::Open(to))).is_some(), again, "{size:?} {why}");
    } }
}
/// The caret still stood in that field, so whatever happened in the browser next (somebody came in) brought the keyboard back.
#[test] fn a_keyboard_that_was_put_away_stays_away() {
    let (mut a, to) = here(BOTH[1], false); let n = grown(&mut a, to); let i = me(&a); let p = a.webs.place; let is = |a: &mut App, who: &[&str], edit: bool| { page(a, json!({ "t": "tab", "turn": n, "state": state(who, Some(&i), json!({ "edit": edit })) })); rest(a); }; a.down(200.0, p[1] + 90.0); a.up(); is(&mut a, &[&i], true); assert!(a.types_in_web(to));
    press(&mut a, Act::Browse(Do::Keys)); assert!(!a.types_in_web(to)); is(&mut a, &[&i, "01a-vex"], true); assert!(!a.types_in_web(to), "Vex came in, and that is no reason to write"); press(&mut a, Act::Browse(Do::Keys)); assert!(a.types_in_web(to), "by its own key it comes"); press(&mut a, Act::Browse(Do::Keys));
    is(&mut a, &[&i, "01a-vex"], false); is(&mut a, &[&i, "01a-vex"], true); assert!(a.types_in_web(to), "another field is another matter");
}
/// How many there is room for goes up and down within minutes: that is no door that is shut for good.
#[test] fn no_room_passes_and_it_is_asked_again_by_itself() {
    for size in BOTH { for not in [json!({ "portal": null, "cloud": "full" }), json!({ "portal": null, "not": "shut" })] {
        let (mut a, to) = here(size, false); a.front(true); let id = a.chat_of(to).expect("known"); a.web_may(&id, &not); press(&mut a, Act::Show(show::Do::Sofa(to))); a.asks(); press(&mut a, Act::Browse(Do::Open(to))); assert!(!a.in_any_web()); a.asks(); let looks = |a: &mut App| calls(&a.asks()).into_iter().filter(|c| c.1 == "GET" && c.2.ends_with("/watch")).count();
        wait(&mut a, 8.0); assert_eq!(looks(&mut a), 0, "{size:?}: not without end"); wait(&mut a, 3.0); assert_eq!(looks(&mut a), 1, "{size:?}"); a.web_may(&id, &not); wait(&mut a, 11.0); assert_eq!(looks(&mut a), 1, "{size:?}: and again"); a.notice = None;
        free(&mut a, to); wait(&mut a, 0.2); assert!(a.notice.as_ref().is_some_and(|t| t.0.contains("มีที่ว่างแล้ว")), "{size:?}: whoever had pressed hears of it"); assert!(!words(&mut a).contains("เต็มอยู่")); wait(&mut a, 25.0); assert_eq!(looks(&mut a), 0, "{size:?}: there is nothing more to ask");
        // refused only when it was asked for: the same, where that is said
        let c = does(&mut a, Act::Browse(Do::Open(to))); a.answer(c[0].0, 409, &json!({ "error": { "code": "cloud_full", "message": "" } }).to_string()); rest(&mut a); a.asks(); assert!(words(&mut a).contains("ตอนนี้เต็มอยู่") && spot(&a, Act::Browse(Do::Open(to))).is_none()); wait(&mut a, 11.0); assert_eq!(looks(&mut a), 1); free(&mut a, to); assert!(spot(&a, Act::Browse(Do::Open(to))).is_some(), "{size:?}: once more, now that it helps");
        // the sofa is put away: nobody asks
        press(&mut a, Act::Browse(Do::Read)); a.web_may(&id, &not); a.asks(); wait(&mut a, 25.0); assert_eq!(looks(&mut a), 0, "{size:?}");
    } }
}
/// It is about beginning one. Whoever is in one, or goes into one that is open, is not touched by it.
#[test] fn no_room_ends_nothing_and_shuts_nobody_out_of_what_is_open() {
    for size in BOTH {
        let (mut a, to) = here(size, false); let id = a.chat_of(to).expect("known"); within(&mut a, to); let i = me(&a); a.web_may(&id, &json!({ "portal": portal(&id, &i, &[&i]), "cloud": "full" })); assert!(a.in_web(to)); a.web_may(&id, &json!({ "portal": portal(&id, &i, &[&i]), "not": "shut" })); wait(&mut a, 25.0); assert!(a.in_web(to), "{size:?}");
        let (mut a, to) = here(size, false); a.web_may(&id, &json!({ "portal": portal(&id, "01a-vex", &["01a-vex"]), "cloud": "full" })); rest(&mut a); let c = does(&mut a, Act::Browse(Do::Come(to))); assert_eq!(c[0].3, json!({ "op": "join", "sid": SID }), "{size:?}");
    }
}
/// The media server passes on nothing of whoever may only look, so nobody would answer them: not one button may end in nothing.
#[test] fn where_one_may_only_look_that_is_said_and_nothing_is_sent() {
    for size in BOTH {
        let (mut a, _) = here(size, true); let id = "0190cccc-0000-7000-8000-000000000002"; let to = a.where_is(id).expect("known"); assert!(a.crew_silent(to).is_some()); a.act(Act::Open(to)); rest(&mut a); say(&mut a, "CREW_WEB", json!({ "crewId": "cr-1", "roomId": id, "web": { "sid": SID, "n": 1, "since": MS, "who": [person("01a-vex", "Vex")] } })); rest(&mut a);
        let c = does(&mut a, Act::Browse(Do::Come(to))); a.answer(c[0].0, 200, &json!({ "portal": portal(id, "01a-vex", &["01a-vex"]), "pass": pass(false) }).to_string()); let n = turn(&mut a); let i = me(&a); page(&mut a, json!({ "t": "tab", "turn": n, "is": "on" })); page(&mut a, json!({ "t": "pics", "shapes": { ":tab": 1.778 } })); page(&mut a, json!({ "t": "tab", "turn": n, "state": state(&["01a-vex", &i], None, json!({ "page": { "url": "", "title": "", "home": true } })) })); rest(&mut a);
        let w = words(&mut a); assert!(w.contains("คุณดูได้อย่างเดียว") && !w.contains("ทุกคนในนี้กดได้"), "{size:?}: {w}"); for no in [Act::Browse(Do::Fresh), Act::Browse(Do::Back), Act::Type("site")] { assert!(spot(&a, no).is_none(), "{size:?}: it could only say no"); } page(&mut a, json!({ "t": "tab", "turn": n, "state": state(&["01a-vex", &i], Some("01a-vex"), json!({})) })); assert!(words(&mut a).contains("Vex กำลังใช้อยู่") && spot(&a, Act::Browse(Do::Ask)).is_none(), "{size:?}: there is no turn to be had");
        if a.touch.on { press(&mut a, Act::Browse(Do::Large)); rest(&mut a); assert!(spot(&a, Act::Browse(Do::Keys)).is_none()); } a.asks(); a.notice = None; let f = face(&a); a.down(f[0] + 60.0, f[1] + 60.0); a.up(); assert!(hands(&mut a).is_empty() && a.notice.as_ref().is_some_and(|t| t.0.contains("ดูได้อย่างเดียว")), "{size:?}");
    }
}
