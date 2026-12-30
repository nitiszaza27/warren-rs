//! A call between friends, or in a group: it rings (docs/api.md §17 says how one in a crew does not). Who rings stands at the top of the window on the plate they have in every list, over whatever
//! is open, with yes and no; the page that carries the sound rings too. Whoever is not looking has the server's own notification.
use super::{bar::RED, era::hex, icons, stand::Stands, *};

/// It rings here: in which conversation, who called, and since when.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Rung { pub id: String, by: String, since: f32 }
/// The server gives up after thirty seconds. Where its word on that is lost, it is over here a little later.
const MOST: f32 = 34.0;
const HIGH: f32 = 76.0;
/// To answer: the one green everybody knows from every phone.
const GREEN: u32 = 0x1f9d4d;

impl App {
    /// You and they are close enough to begin something together, there: a friend, or a group you are in.
    pub(super) fn close(&self, to: To) -> bool { !self.has_ended(to) && match to { To::One(i) => i != 0 && self.house.rooms.get(i).is_some_and(|r| r.bond == Bond::Friend), To::Many(g) => self.crew_of(to).is_none() && self.house.groups.get(g).is_some_and(|g| !g.out && !g.far && !g.who.is_empty()), To::Under(_) => false } }
    /// Somebody new to talk to has no conversation yet on the server: it is made as soon as one looks at what there is to do together.
    pub(super) fn ready_for(&mut self, to: To) { if self.net.on() && self.close(to) && self.chat_of(to).is_none() { self.net_begin(to); } }
    /// Whoever is being rung there and has not come.
    pub(super) fn awaited(&self, to: To) -> Vec<usize> { self.call_at(to).map_or(vec![], |c| c.rings.iter().filter(|w| !c.who.contains(w)).filter_map(|w| self.house.find(w)).filter(|i| *i != 0 && self.house.rooms[*i].bond != Bond::Blocked).collect()) }
    pub(super) fn rung_in(&self, to: To) -> bool { self.together.ring.as_ref().is_some_and(|r| self.where_is(&r.id) == Some(to)) }
    /// What is to be heard of it.
    pub(super) fn rings(&self) -> &'static str { if self.together.ring.is_some() { "in" } else if self.call_to().is_some_and(|t| self.crew_of(t).is_none() && self.there(t).len() < 2 && !self.awaited(t).is_empty()) { "out" } else { "" } }
    /// Somebody calls. `d`: the call, and `callerId`.
    pub(super) fn it_rings(&mut self, d: &serde_json::Value) {
        self.call_is(d); let (id, by) = (net::s(d, "channelId").to_string(), net::s(d, "callerId").to_string()); if by == self.house.rooms[0].id || self.together.mine.as_ref().is_some_and(|m| m.id == id) { return; } let Some(i) = self.house.find(&by) else { return }; let to = self.where_is(&id);
        if self.house.rooms[i].bond == Bond::Blocked || to.is_some_and(|t| matches!(t, To::Many(g) if self.house.groups[g].far) || self.hushed(t) == Some(true)) || !self.may_ring("calls") { self.ring_over(&id); return; }
        let (who, text, path) = (self.name(i), self.tr("กำลังโทรหาคุณ").to_string(), self.way_to(to.unwrap_or(To::One(i)))); if self.together.can { self.together.ring = Some(Rung { id, by, since: self.time }); self.together.new = true; self.hush(); self.clip_hushed(); } else { let t = format!("{who} {}", self.tr(if cfg!(target_arch = "wasm32") { "กำลังโทรหาคุณ" } else { "กำลังโทรหาคุณ รับได้บนเว็บ" })); self.notice = Some((t, self.time)); } self.web.rev += 1; self.asks.push(Ask::Ring { who, text, path });
    }
    /// The server's word on a call: is it still ringing for you? (Also when the app was opened while it rang.)
    pub(super) fn rung_by(&mut self, id: &str, who: &[String], rings: &[String]) {
        let me = &self.house.rooms[0].id; let on = rings.contains(me) && !who.contains(me) && self.may_ring("calls"); if !on { return self.ring_over(id); } if self.together.ring.is_some() || !self.together.can || self.together.mine.as_ref().is_some_and(|m| m.id == id) { return; }
        let Some(by) = who.first().cloned().filter(|w| self.house.find(w).is_some_and(|i| self.house.rooms[i].bond != Bond::Blocked)) else { return }; if self.where_is(id).is_none_or(|t| self.crew_of(t).is_some() || matches!(t, To::Many(g) if self.house.groups[g].far) || self.hushed(t) == Some(true)) { return; } self.together.ring = Some(Rung { id: id.into(), by, since: self.time }); self.together.new = true; self.web.rev += 1;
    }
    pub(super) fn ring_over(&mut self, id: &str) { if self.together.ring.as_ref().is_some_and(|r| r.id == id) { self.together.ring = None; self.together.new = true; self.web.rev += 1; } }
    pub(super) fn not_now(&mut self) { let Some(r) = self.together.ring.take() else { return }; self.together.new = true; self.web.rev += 1; let id = self.numbered(net::Want::Show(show::Letter::Said)); self.asks.push(Ask::Call { id, method: "POST".into(), path: format!("/api/calls/{}/decline", r.id), body: None }); }
    /// A call that is written in the chat: how it went, after the name of whoever called. None of it (`end` is null): it still goes on.
    pub(super) fn how_it_went(&self, me: bool, end: &serde_json::Value) -> String {
        if end.is_null() { return self.tr(if me { "โทรไป" } else { "โทรมา" }).into(); } if end["answered"].as_bool() != Some(true) { let mine = end["declined"].as_array().is_some_and(|v| v.iter().any(|w| w.as_str() == Some(&self.house.rooms[0].id))); return self.tr(if me { "โทรไป ไม่มีคนรับ" } else if mine { "โทรมา คุณไม่ว่าง" } else { "โทรมา คุณไม่ได้รับ" }).into(); }
        let m = net::n(end, "talked") / 60_000; if m < 1 { self.tr("โทร คุยกันแป๊บเดียว").into() } else if m < 60 { self.tr("โทร คุยกัน {} นาที").replace("{}", &m.to_string()) } else { self.tr("โทร คุยกัน {} ชั่วโมง").replace("{}", &(m / 60).to_string()) }
    }
    /// Is something of it to be painted?
    pub(super) fn ring_on(&mut self) -> bool { let Some(r) = &self.together.ring else { return self.rings() == "out" && self.awaited_here() }; if self.time - r.since > MOST { let id = r.id.clone(); self.ring_over(&id); } true }
    fn awaited_here(&self) -> bool { self.call_to().is_some_and(|t| self.pop == Some(t) || self.place.talks() && self.chat == Some(t)) }
    /// Who calls, over every screen.
    pub(super) fn ring_shown(&mut self) -> Option<Scene> {
        if self.together.bare { return None; } let r = self.together.ring.clone()?; let to = self.where_is(&r.id)?; let i = self.house.find(&r.by)?; let brow = self.touch.brow; let items = self.pen(|a, pen| a.ringing(pen, to, i, r.since)); self.touch.brow = brow; self.wish(&items);
        Some(Scene { film: DARK, at: [0.0; 2], size: [self.w, self.full], grade: [1.0, 1.0, 1.0, 0.0], focus: 0.5, cut: None, items })
    }
    fn ringing(&mut self, pen: &mut Pen, to: To, i: usize, since: f32) {
        let k = ((self.time - since) / 0.2).min(1.0); let w = (self.w - 20.0).min(420.0); let x = if self.wide() { self.w - w - 16.0 } else { 10.0 }; let y = (self.together.roof.max(if self.wide() { self.top } else { 0.0 }) + 8.0 - (1.0 - k) * 24.0).round(); let r = [x, y, w, HIGH]; let base = std::mem::replace(&mut pen.op, k);
        pen.hush(r); self.shade(pen, r, 14.0); let line = if let To::Many(_) = to { format!("{} {}", self.name(i), self.tr("โทรเข้ากลุ่ม")) } else { self.tr("กำลังโทรหาคุณ").to_string() }; self.stand(pen, to, r, Stands { line: &line, bold: true, act: Some(Act::Open(to)), ..Stands::default() });
        // (both as large as a thumb, and far enough from each other)
        let c = self.tone(); let cy = y + HIGH / 2.0; let p = [c.paper[0], c.paper[1], c.paper[2]]; for (at, path, on, ink, act) in [(x + w - 92.0, icons::HANG, hex(RED), WHITE, Act::Be(together::Do::No)), (x + w - 34.0, icons::CALL, hex(GREEN), WHITE, Act::Be(together::Do::In(to)))] { pen.dot([at, cy], 25.0, p, 1.0); self.round_key(pen, [at, cy], 23.0, path, on, ink, act); } pen.op = base;
    }
}
