//! A nudge: the chat shakes once, for whoever has it open, and it is a line in it. In chats of two and in groups; the talks of a crew have none.
use super::{account::Letter, net::{Want, n, s, theirs}, suit::Suit, *};
use serde_json::{Value, json};

/// How long it shakes. How long one waits before the next, as the server has it (`NUDGE_COOLDOWN_MS`). How old one may be when it comes and still shake something.
const SHAKES: f32 = 0.55;
const WAITS: f32 = 10.0;
const FRESH: i64 = 8_000;
/// What it is among the things that happen in a talk (`Msg.did`).
pub(super) const DID: u8 = 6;

#[derive(Default)]
pub(super) struct Nudges { /// which chat shakes, and since when
    shake: Option<(To, f32)>, /// yours, the last one in each: when, and the line it left
    sent: HashMap<To, (f32, String)>, /// somebody wants none of it: then it is only a line
    pub off: bool }

impl App {
    pub(super) fn can_nudge(&self, to: To) -> bool { !self.has_ended(to) && self.crew_of(to).is_none() && match to { To::One(i) => i != 0 && self.house.rooms[i].bond != Bond::Blocked && (!self.net.on() || self.chat_of(to).is_some()), To::Many(g) => !self.house.groups[g].out && !self.house.groups[g].far, To::Under(_) => false } }
    /// `said`: how the year of an old page says it.
    pub(super) fn nudge(&mut self, to: To, said: Option<String>) {
        if !self.can_nudge(to) { return self.tell("ทักกันก่อน แล้วค่อยสะกิด"); } if let Some(left) = self.nudges.sent.get(&to).map(|t| WAITS - (self.time - t.0)).filter(|l| *l > 0.0) { let t = self.tr("เพิ่งสะกิดไป อีก {} วิสะกิดได้อีก").replace("{}", &(left.ceil() as u32).to_string()); self.notice = Some((t, self.time)); return; }
        let (id, when) = (self.name_it(), self.now()); let text = said.unwrap_or_else(|| self.nudge_line(true, "", Some(to))); self.house.talk_mut(to).push(Msg { id: id.clone(), when, me: true, text, born: self.time, note: true, did: DID, ..Msg::default() }); self.nudges.sent.insert(to, (self.time, id.clone()));
        for p in [Pane::Talk(to), Pane::Small(to)] { self.rolls.remove(&p); } if let To::One(i) = to { self.rolls.remove(&Pane::Window(i)); } self.redraw(to); self.asks.push(Ask::Tick); if self.sees(to) { self.nudges.shake = Some((to, self.time)); } else { self.tell("สะกิดแล้ว"); }
        if let Some(c) = self.chat_of(to).filter(|_| self.net.on()) { self.call(Want::Desk(Letter::Nudged(to, id)), "POST", &format!("/api/channels/{c}/nudge"), None); }
    }
    /// The server's answer. When it did not take it, nobody was nudged, and nothing says so.
    pub(super) fn nudge_went(&mut self, to: To, id: &str, ok: bool, status: u32, v: &Value) {
        if ok { return; } self.house.talk_mut(to).retain(|m| m.id != id); self.redraw(to); let soon = s(&v["error"], "code") == "nudge_cooldown"; if !soon { self.nudges.sent.remove(&to); }
        self.tell(super::desk::refusal(v).unwrap_or(match status { 0 => "ต่อเน็ตไม่ได้ ลองอีกครั้ง", _ if soon => "เพิ่งสะกิดไป รอแป๊บนึง", 429 => "ลองบ่อยไปหน่อย รอสักครู่แล้วลองใหม่", _ => "สะกิดไม่ได้ตอนนี้" }));
    }
    /// The line it leaves, for whoever reads it.
    pub(super) fn nudge_line(&self, me: bool, name: &str, to: Option<To>) -> String { let many = matches!(to, Some(To::Many(_))); if me { return self.tr(if many { "คุณสะกิดทุกคน" } else { "คุณสะกิดเขา" }).into(); } format!("{name} {}", self.tr(if many { "สะกิดทุกคน" } else { "สะกิดคุณ" })) }
    /// The same where the name stands beside it already: in the list, and where one is told of it.
    pub(super) fn nudge_told(&self, to: To, m: &Msg) -> String { if m.me || !matches!(to, To::One(_)) { m.text.clone() } else { self.tr("สะกิดคุณ").into() } }
    /// One came over the line. True when it is yours, and its line stands there already: it only gets its name.
    pub(super) fn nudge_came(&mut self, to: To, d: &Value) -> bool {
        if s(d, "authorId") != self.net.me { return false; } let (is, when) = (s(d, "id").to_string(), n(d, "createdAt")); let Some(id) = self.nudges.sent.get(&to).map(|t| t.1.clone()).filter(|t| !theirs(t)) else { return false };
        let Some(m) = self.house.talk_mut(to).iter_mut().find(|m| m.id == id) else { return false }; m.id = is.clone(); if when > 0 { m.when = when; } self.nudges.sent.insert(to, (self.time, is.clone())); self.latest(to, when); self.read_to(to, &is); self.redraw(to); true
    }
    /// Somebody else's: the chat shakes if it is open; otherwise it is told of like a message.
    pub(super) fn nudged(&mut self, to: To, when: i64) {
        if self.nudges.off { return; } if self.now() - when <= FRESH && self.disturbed() && self.hushed(to) != Some(true) && self.sees(to) { self.nudges.shake = Some((to, self.time)); return self.asks.push(Ask::Tick); } self.it_happened(to, when);
    }
    /// Something happened there that nobody wrote: whoever is elsewhere is told of it like of a message.
    pub(super) fn it_happened(&mut self, to: To, when: i64) {
        if self.now() - when > FRESH || !self.disturbed() || self.hushed(to) == Some(true) || self.sees(to) { return; }
        if matches!(to, To::One(i) if self.house.rooms[i].unlisted || self.house.rooms[i].talks_far) || matches!(to, To::Many(g) if self.house.groups[g].far) { return; }
        self.toast = Some((to, self.time)); if self.may_ring("messages") { let (who, text, path) = (self.title(to), self.last(to).0, self.way_to(to)); self.asks.push(Ask::Ring { who, text, path }); }
    }
    /// How far the chat is from where it belongs, while it shakes.
    pub(super) fn shaking(&self, to: To) -> [f32; 2] { let Some((_, t)) = self.nudges.shake.filter(|s| s.0 == to && !self.still) else { return [0.0; 2] }; let t = self.time - t; let k = 1.0 - t / SHAKES; if k <= 0.0 { return [0.0; 2]; } [(t * 70.0).sin() * 9.0 * k, ((t * 53.0).cos() * 5.0 * k).abs()].map(f32::round) }
    /// Where the chat in `r` begins now. While it shakes, its own ground lies still behind it (what is said lies on another, that keeps still too: `thread`), so nothing else is seen at its edges, and it does not shake over what is beside it.
    pub(super) fn shaken(&mut self, pen: &mut Pen, to: To, s: Option<&Suit>, r: [f32; 4]) -> [f32; 2] {
        let [dx, dy] = self.shaking(to); if [dx, dy] != [0.0; 2] { suit::held(pen, if self.wide() { r } else { [r[0], r[1], r[2], self.full] }); let r = [r[0], r[1], r[2], if self.wide() { r[3] } else { self.full - r[1] }]; self.within(s, |a| match s { Some(s) => a.wall(pen, s, r), None => { let c = a.tone(); pen.flat(r, c.paper, 0.0, 0, 0.0, None); } }); } [r[0] + dx, r[1] + dy]
    }
    pub(super) fn shakes(&self) -> bool { self.nudges.shake.is_some_and(|s| self.time - s.1 < SHAKES + 0.05) }
    /// Whether it may shake yours. The same setting as in the browser's old chat (`appTheme.nudges`).
    pub(super) fn let_shake(&mut self, on: bool) { self.nudges.off = !on; self.asks.push(Ask::Tick); self.call(Want::Desk(Letter::Settings), "PATCH", "/api/me/settings", Some(json!({ "appTheme": { "nudges": if on { "on" } else { "off" } } }))); }
}
