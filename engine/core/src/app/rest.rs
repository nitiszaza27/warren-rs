//! A rest from somebody (docs/api.md §21): for a day, a week, a month or until you say so they do not come up by themselves. In one
//! sentence: what comes to you does not come, what you go to is there. They stay your friend, the chat goes on, and nobody tells them.
//! Whoever puts something together that comes up by itself asks `rests` and leaves them out. And one post that is not to come by again.
use super::{account::{Do, Letter}, net::Want, stand::End, *};
use crate::data::Rest;
use serde_json::{Value, json};

/// For how many hours, and what that is called. 0: until it is ended.
pub(super) const REST: [(u32, &str); 4] = [(24, "24 ชั่วโมง"), (168, "7 วัน"), (720, "30 วัน"), (0, "จนกว่าจะเลิกเอง")];
const HOUR: i64 = 3_600_000;
/// What the line at the foot of the window can take back, for as long as it stands there.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Back { Rest(String), Post(String), /// something that was being made (write.rs)
    Made(super::write::Gone), /// a chat that was taken out of the list (listed.rs)
    Chat(To), /// your page, as it was before
    Page(Box<warren_page::Page>), /// that a friend sees you on their page (yours.rs)
    Roam }
/// How long that is; without anything to take back a line is read sooner.
pub(super) const UNDO: f32 = 7.0;

impl App {
    /// A server from before this does not know it: then it is not offered.
    pub(super) fn can_rest(&self) -> bool { !self.net.on() || self.net.rests }
    /// Is this somebody you are having a rest from?
    pub(super) fn rests(&self, i: usize) -> bool { !self.house.rests.is_empty() && self.house.rooms.get(i).is_some_and(|r| self.rest_of(&r.id).is_some()) }
    pub(super) fn rests_id(&self, id: &str) -> bool { !self.house.rests.is_empty() && self.rest_of(id).is_some() }
    /// Until when. 0: until you end it.
    fn rest_of(&self, id: &str) -> Option<i64> { let now = self.now(); self.house.rests.iter().find(|r| r.who == id && (r.until == 0 || r.until > now)).map(|r| r.until) }
    /// Everybody, whoever is back first on top.
    pub(super) fn resting(&self) -> Vec<usize> { let mut v: Vec<(i64, usize)> = self.house.rests.iter().filter_map(|r| { let t = self.rest_of(&r.who)?; Some((if t == 0 { i64::MAX } else { t }, self.house.find(&r.who)?)) }).collect(); v.sort(); v.into_iter().map(|r| r.1).collect() }
    /// "until tomorrow 14:20", or nothing when it has no end.
    pub(super) fn rest_till(&self, i: usize) -> String { let t = self.house.rooms.get(i).and_then(|r| self.rest_of(&r.id)).unwrap_or(0); if t == 0 { String::new() } else { when::until(t, self.now(), self.tz, self.lang) } }
    /// A name short enough to stand in a line with something behind it.
    pub(super) fn short(&self, i: usize) -> String { let n = self.name(i); if n.chars().count() <= 18 { n } else { n.chars().take(16).collect::<String>().trim_end().to_string() + "..." } }

    // ---- doing
    pub(super) fn rest_from(&mut self, i: usize, hours: u32) {
        let Some(id) = self.house.rooms.get(i).filter(|_| i != 0).map(|r| r.id.clone()) else { return self.act(Act::Shut) }; let was = self.rest_of(&id); let until = if hours == 0 { 0 } else { self.now() + i64::from(hours) * HOUR };
        self.house.rests.retain(|r| r.who != id); self.house.rests.push(Rest { who: id.clone(), until }); self.goes_by(i); if matches!(self.mine.from.as_deref(), Some(over::Over::Story(_))) { self.mine.from = None; } self.act(Act::Shut);
        let t = self.rest_till(i); let n = self.short(i); self.undo(format!("{} {n}{}{t}", self.tr("พักจาก"), if t.is_empty() { "" } else { " " }), Back::Rest(id.clone()));
        if self.net.on() && net::theirs(&id) { self.call(Want::Desk(Letter::Rested(id.clone(), was)), "PUT", &format!("/api/rests/{id}"), Some(json!({ "hours": if hours == 0 { Value::Null } else { json!(hours) } }))); }
    }
    pub(super) fn wake(&mut self, id: &str) {
        let Some(was) = self.rest_of(id) else { return }; self.house.rests.retain(|r| r.who != id); if let Some(i) = self.house.find(id) { self.goes_by(i); }
        if self.net.on() && net::theirs(id) { self.call(Want::Desk(Letter::Rested(id.into(), Some(was))), "DELETE", &format!("/api/rests/{id}"), None); }
    }
    /// What comes by is put together anew: also those who go past while one looks for new people.
    fn goes_by(&mut self, i: usize) { if self.place == Place::Swipe { let at = if self.rests(i) { self.deck.iter().copied().skip(self.go.to.round() as usize).find(|k| !self.rests(*k)).unwrap_or(0) } else { i }; self.deck = self.strangers_and_friends(at); self.go.set(0.0); self.cover.set(0.0); } self.web.rev += 1; self.asks.push(Ask::Save); }
    /// The server's answer. `was`: how it stood before.
    pub(super) fn rested(&mut self, id: &str, was: Option<i64>, ok: bool, v: &Value) {
        if ok { self.rests_are(&v["rests"]); return self.come_round(); }
        self.house.rests.retain(|r| r.who != id); if let Some(until) = was { self.house.rests.push(Rest { who: id.into(), until }); } if let Some(i) = self.house.find(id) { self.goes_by(i); } self.tell("ทำไม่สำเร็จ ลองอีกครั้ง");
    }
    /// All of them, as the server has them: on the first screen, after every change, and when it was done on another machine.
    pub(super) fn rests_are(&mut self, v: &Value) {
        let Some(list) = v.as_array() else { return }; self.net.rests = true; let had: Vec<String> = self.house.rests.iter().map(|r| r.who.clone()).collect();
        self.house.rests = list.iter().map(|r| { (self.meet(&r["user"]), r["until"].as_i64().unwrap_or(0)) }).filter(|r| r.0 != 0).collect::<Vec<(usize, i64)>>().into_iter().map(|(i, until)| Rest { who: self.house.rooms[i].id.clone(), until }).collect(); if had.iter().any(|id| !self.rests_id(id)) { self.come_round(); } self.web.rev += 1;
    }
    /// The feed, the stories, the crews' too, and what happened are asked for again: something belongs in them, or no longer does.
    fn come_round(&mut self) { self.net_fresh(); self.news_again(); self.den.told.clear(); self.den.telling = None; if self.net.on() && !self.house.crews.is_empty() { self.net_crews(); } }
    /// It ends by itself.
    pub(super) fn rest_tick(&mut self) { let now = self.now(); if now == 0 || !self.house.rests.iter().any(|r| r.until != 0 && r.until <= now) { return; } self.house.rests.retain(|r| r.until == 0 || r.until > now); self.web.rev += 1; self.asks.extend([Ask::Save, Ask::Tick]); self.come_round(); }

    // ---- one post
    /// It does not come by again; it still hangs where they put it, and there it can be taken back.
    pub(super) fn hide_post(&mut self, id: &str, on: bool) {
        let Some(p) = self.house.posts.iter_mut().find(|p| p.id == id) else { return }; p.hidden = on; self.web.rev += 1; self.asks.push(Ask::Save); if on { let t = self.tr("ซ่อนโพสต์นี้แล้ว").to_string(); self.undo(t, Back::Post(id.into())); }
        if self.net.on() && net::theirs(id) { self.call(Want::Desk(Letter::Hid(id.into(), on)), if on { "PUT" } else { "DELETE" }, &format!("/api/posts/{id}/hide"), None); }
    }
    pub(super) fn hid(&mut self, id: &str, on: bool, ok: bool) { if ok { return self.news_again(); } if let Some(p) = self.house.posts.iter_mut().find(|p| p.id == id) { p.hidden = !on; } self.web.rev += 1; self.tell("ทำไม่สำเร็จ ลองอีกครั้ง"); }

    // ---- taking back
    /// Says what was done, with the way back beside it.
    pub(super) fn undo(&mut self, t: String, b: Back) { self.notice = Some((t, self.time)); self.back = Some((b, self.time)); }
    /// What the line that stands there now can take back.
    pub(super) fn undoes(&self) -> Option<&Back> { let n = self.notice.as_ref()?; self.back.as_ref().filter(|b| b.1 == n.1).map(|b| &b.0) }
    /// What is written on that way back.
    pub(super) fn undo_word(&self) -> &'static str { self.tr(if matches!(self.undoes(), Some(Back::Roam)) { yours::ROAM_NOT } else { "ย้อน" }) }
    pub(super) fn take_it_back(&mut self) { let Some(b) = self.undoes().cloned() else { return }; (self.notice, self.back) = (None, None); match b { Back::Rest(id) => self.wake(&id), Back::Post(id) => self.hide_post(&id, false), Back::Made(g) => self.have_back(g), Back::Chat(to) => self.put_back(to), Back::Page(p) => self.unshow(*p), Back::Roam => { self.roam(false); self.tell("จะไม่มีใครเห็นว่าคุณอยู่ในห้องเขา เปลี่ยนได้ในตั้งค่า"); } } self.asks.push(Ask::Tick); }

    // ---- how it looks
    /// For how long, and what it means.
    pub(super) fn rest_sheet(&mut self, pen: &mut Pen, i: usize, all: [f32; 4]) {
        let c = self.tone(); let t = self.tr("โพสต์กับสตอรี่ของเขาจะไม่ขึ้นมาให้เห็น อยากดูก็เปิดห้องเขาได้เหมือนเดิม แชทไม่เปลี่ยน และเขาจะไม่รู้"); let w = 340f32.min(all[2] - 20.0); let look = Look { size: 14.0, lead: 1.42, max: w - 48.0, ..Look::default() }; let th = pen.kit.ty.measure(t, None, look).1;
        let r = self.sheet_of(pen, all, 340.0, 64.0 + th + 16.0 + REST.len() as f32 * 48.0 + 12.0); let title = format!("{} {}", self.tr("พักจาก"), self.name(i)); self.top_of(pen, r, &title); let [x, y, w, _] = r; pen.text(x + 24.0, y + 60.0, t, None, look, c.soft, 1.0);
        for (k, (hours, t)) in REST.into_iter().enumerate() { let r = [x + 10.0, y + 60.0 + th + 14.0 + k as f32 * 48.0, w - 20.0, 46.0]; self.glow(pen, r, 12.0); let t = self.tr(t); let now = self.now(); let till = if hours == 0 { String::new() } else { when::until(now + i64::from(hours) * HOUR, now, self.tz, self.lang) }; let nw = if till.is_empty() { 0.0 } else { self.long(pen, &till, 13.5, false) };
            self.label(pen, [r[0] + 14.0, r[1] + 12.0, r[2] - 36.0 - nw], t, 15.5, true, c.ink); if nw > 0.0 { self.label(pen, [r[0] + r[2] - nw - 14.0, r[1] + 14.0, nw + 2.0], &till, 13.5, false, c.soft); } self.hot(pen, r, Act::Desk(Do::Rest(i, hours))); }
    }
    /// Everybody you are having a rest from, each with the way back. Gives back where the list ends.
    pub(super) fn rest_list(&mut self, pen: &mut Pen, [l, y, w]: [f32; 3]) -> f32 {
        let mut at = y; for i in self.resting() { let t = self.rest_till(i); let line = if t.is_empty() { self.tr("จนกว่าจะเลิกเอง").to_string() } else { t }; self.plate_of(pen, i, [l, at, w, 62.0], &line, End::Word("เลิกพัก", false, Act::Desk(Do::Wake(i))), Act::Card(i)); at += 67.0; } at
    }
}
