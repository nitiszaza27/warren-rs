//! A group: who is in it, what it is called, and whether it says anything.
use super::{account::{Desk, Do, Last, Letter}, net::Want, stand::{End, Stands}, *};
use serde_json::{Value, json};

/// How high each of them is, with what is between two.
const ROW: f32 = 67.0;

impl App {
    /// The friends who are not in it.
    fn outside(&self, g: usize) -> Vec<usize> { let who = &self.house.groups[g].who; (1..self.house.rooms.len()).filter(|i| { let r = &self.house.rooms[*i]; r.bond == Bond::Friend && (!self.net.on() || net::theirs(&r.id)) && !who.contains(&r.id) }).collect() }
    pub(super) fn folk_sheet(&mut self, pen: &mut Pen, g: usize, all: [f32; 4]) {
        if self.house.groups.get(g).is_none_or(|g| g.out) { return self.act(Act::Shut); }
        let c = self.tone(); let mut here: Vec<usize> = vec![0]; here.extend(self.house.groups[g].who.iter().filter_map(|w| self.house.find(w))); let more = self.outside(g); let tall = here.len() as f32 * ROW + if more.is_empty() { 0.0 } else { 46.0 + more.len() as f32 * ROW };
        let [x, y, w, h] = self.sheet_of(pen, all, 400.0, 64.0 + tall.min(560.0) + 14.0); let title = self.title(To::Many(g)); self.top_of(pen, [x, y, w, h], &title); let body = [x, y + 64.0, w, h - 72.0];
        self.hot(pen, body, Act::Pane(Pane::Over)); let clip = std::mem::replace(&mut pen.clip, [x, body[1], x + w, body[1] + body[3]]); let from = self.hits.len(); let slid = self.roll(Pane::Over, tall - body[3]); let mut at = body[1] - slid; let first = here.len();
        for (n, i) in here.into_iter().chain(more).enumerate() {
            if n == first { let t = self.tr("ชวนเพื่อนเข้ามา"); self.label(pen, [x + 24.0, at + 16.0, w - 48.0], t, 14.0, true, c.soft); at += 46.0; }
            let blocked = self.house.rooms[i].bond == Bond::Blocked; let line = if i == 0 { self.tr("คุณ").to_string() } else if blocked { self.tr("คุณบล็อกไว้").to_string() } else { format!("@{}", self.house.rooms[i].handle) }; let own = self.house.groups[g].owner == self.house.rooms[i].id; let line = if own { format!("{line}, {}", self.tr("เจ้าของกลุ่ม")) } else { line };
            self.stand(pen, To::One(i), [x + 12.0, at, w - 24.0, ROW - 5.0], Stands { line: &line, end: if n >= first { End::Word("ชวน", false, Act::Desk(Do::Bring(g, i))) } else if i != 0 && self.owns(g) { End::Word("เอาออก", false, Act::Desk(Do::Open(Desk::Sure(Last::Kick(g, i))))) } else { End::Nothing }, act: (!blocked).then_some(Act::Card(i)), ..Stands::default() }); at += ROW;
        }
        self.keep_in(from, body); pen.clip = clip;
    }
    /// Whoever made it, or whom it was left to. (In the sample everybody's groups are yours.)
    fn owns(&self, g: usize) -> bool { let k = &self.house.groups[g]; !self.has_ended(To::Many(g)) && if self.net.on() { !k.owner.is_empty() && k.owner == self.house.rooms[0].id } else { true } }
    /// They are not in it any more; what was said there until now stays with them.
    pub(super) fn kick(&mut self, g: usize, i: usize) {
        let (Some(k), Some(r)) = (self.house.groups.get(g), self.house.rooms.get(i)) else { return self.act(Act::Shut) }; let (c, id) = (k.id.clone(), r.id.clone()); let was = k.who.clone(); self.house.groups[g].who.retain(|w| *w != id); self.web.rev += 1; self.asks.extend([Ask::Save, Ask::Tick]); self.act(Act::Desk(Do::Open(Desk::Folk(g))));
        if self.net.on() { self.call(Want::Desk(Letter::Kicked(c.clone(), was)), "DELETE", &format!("/api/channels/{c}/members/{id}"), None); }
    }
    pub(super) fn kicked(&mut self, c: &str, was: Vec<String>, ok: bool, status: u32) {
        if ok { return; } if let Some(g) = self.house.groups.iter_mut().find(|g| g.id == c) { g.who = was; } self.web.rev += 1; self.tell(match status { 0 => "ต่อเน็ตไม่ได้ ลองอีกครั้ง", 403 => "เอาออกได้เฉพาะเจ้าของกลุ่ม", _ => "ทำไม่สำเร็จ ลองอีกครั้ง" });
    }
    /// A picture for it, which everybody sees at once; None takes it away.
    pub(super) fn crowd_face(&mut self, g: usize, key: Option<(&str, Option<[f32; 4]>)>) {
        let Some(k) = self.house.groups.get_mut(g) else { return }; self.mine.wrong = None; self.mine.done = None; let id = k.id.clone();
        if !self.net.on() { k.face = key.map_or("", |k| k.0).into(); self.web.rev += 1; return self.asks.extend([Ask::Save, Ask::Tick]); } self.mine.busy = true;
        match key { Some((key, cut)) => { self.mine.face = Some(key.into()); self.put_piece(Want::Desk(Letter::CrowdUp(id)), "icon", key, cut); } None => self.crowd_wears(&id, None) }
    }
    pub(super) fn crowd_wears(&mut self, id: &str, up: Option<&str>) { self.mine.busy = true; self.call(Want::Desk(Letter::Crowd), "PATCH", &format!("/api/channels/{id}"), Some(json!({ "iconUploadId": up }))); }
    /// The name in the field is the group's.
    pub(super) fn call_it(&mut self, g: usize) {
        let name = self.text("a-group").trim().to_string(); let Some(k) = self.house.groups.get_mut(g) else { return self.act(Act::Shut) }; if k.name == name { return self.act(Act::Shut); }
        if !self.net.on() { k.name = name; self.asks.push(Ask::Save); return self.act(Act::Shut); }
        let id = k.id.clone(); self.call(Want::Desk(Letter::Saved("บันทึกแล้ว")), "PATCH", &format!("/api/channels/{id}"), Some(json!({ "name": if name.is_empty() { Value::Null } else { json!(name) } })));
    }
    pub(super) fn hush_chat(&mut self, to: To) {
        let (Some(id), Some(was)) = (self.chat_of(to), self.hushed(to)) else { return }; self.net.hushed.insert(id.clone(), !was); self.act(Act::Shut); self.tell(if was { "เปิดเสียงแล้ว" } else { "ปิดเสียงแล้ว ข้อความยังเข้ามาตามปกติ" }); self.web.rev += 1;
        self.call(Want::Desk(Letter::Hushed(id.clone(), was)), "PATCH", &format!("/api/channels/{id}/mine"), Some(json!({ "muted": !was })));
    }
    pub(super) fn take_in(&mut self, g: usize, i: usize) {
        let (Some(k), Some(r)) = (self.house.groups.get(g), self.house.rooms.get(i)) else { return }; let (c, id) = (k.id.clone(), r.id.clone());
        if self.net.on() { self.call(Want::Desk(Letter::Brought), "PUT", &format!("/api/channels/{c}/members/{id}"), None); } else { self.house.groups[g].who.push(id); self.web.rev += 1; self.asks.push(Ask::Save); }
    }
    /// Whoever left by themselves is asked first, and nobody is told what they answer.
    pub(super) fn brought(&mut self, ok: bool, status: u32, v: &Value) {
        if ok && v["asked"].as_bool() == Some(true) { return self.tell("เคยออกจากกลุ่มนี้เอง เลยถามให้ก่อนว่าอยากกลับมาไหม"); } if ok { self.house_channels(&v["channel"]); return self.tell("ชวนเข้ากลุ่มแล้ว"); }
        self.tell(super::desk::refusal(v).unwrap_or(if status == 0 { "ต่อเน็ตไม่ได้ ลองอีกครั้ง" } else if v["error"]["code"] == "too_many_members" { "กลุ่มนี้เต็มแล้ว" } else { "ชวนไม่ได้ ลองอีกครั้ง" }));
    }
}
