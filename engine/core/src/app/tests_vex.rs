//! A talk with somebody on the server, for the tests of what one can do in one.
use super::*;

pub(super) const BOTH: [(f32, f32); 2] = [(1470.0, 849.0), (402.0, 874.0)];
/// With Vex, on the server, and one thing said by each.
pub(super) fn with_vex((w, h): (f32, f32)) -> (App, To) {
    let mut a = inside(); a.net.gifs = true; a.resize(w, h, 2.0, [0.0; 2]); let to = one(&a, "01a-vex"); a.act(Act::Open(to)); rest(&mut a); a.asks();
    for (id, by, t) in [("0190aaaa-0000-7000-8000-000000000001", "01a-vex", "หิวข้าว"), ("0190aaaa-0000-7000-8000-000000000002", "01a-me", "[font=gothic]ไปกินกัน[/font]")] { say(&mut a, "MESSAGE_CREATE", json!({ "id": id, "channelId": "c-vex", "authorId": by, "content": t, "createdAt": MS })); } rest(&mut a); a.asks(); (a, to)
}
