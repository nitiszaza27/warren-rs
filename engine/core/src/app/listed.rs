//! Your list of chats. One of two can be taken out of it: for you alone, nothing of it is deleted, and it is back as soon as one of you writes
//! (docs/api.md §3, "Out of the list"). Held, or pressed with the mouse's other button, a chat in the list has the same three dots as anywhere else.
use super::{account::{About, Desk, Do, Letter}, net::{Want, s}, *};
use serde_json::{Value, json};

/// What it says beside it, before it is done.
pub(super) const ONLY_YOURS: &str = "หายจากรายการของคุณคนเดียว ข้อความยังอยู่ครบ มีคนทักเมื่อไหร่ก็กลับมา";

impl App {
    /// What the three dots of a talk are about.
    pub(super) fn about_talk(&self, to: To) -> About { match (to, self.host(to)) { (To::Many(g), _) => About::Crowd(g), (To::One(i), _) | (_, Some(i)) => About::Room(i), _ => About::Room(0) } }
    /// Is it in the list, and can it be taken out of there?
    pub(super) fn can_take_off(&self, i: usize) -> bool { let to = To::One(i); self.chat_of(to).is_some() && !self.has_ended(to) && self.talks().contains(&to) }
    pub(super) fn take_off(&mut self, i: usize) {
        self.act(Act::Shut); let to = To::One(i); let Some(id) = self.chat_of(to) else { return }; self.unlist(to); let t = self.tr("เอาออกจากรายการแล้ว").to_string(); self.undo(t, rest::Back::Chat(to));
        self.forget_ways(|w| w.chat == Some(to)); if self.pop == Some(to) { self.pop = None; } if self.chat == Some(to) { self.chat = None; if self.place == Place::Chats { if self.wide() { self.chat = self.talks().first().copied(); if let Some(to) = self.chat { self.read(to); self.net_open(to); } } else { self.show(Place::Chats); } } }
        self.call(Want::Desk(Letter::Unlisted(id.clone())), "DELETE", &format!("/api/channels/{id}"), None);
    }
    /// Not that one after all: it stands where it stood. (To the server that is the same as opening a chat with somebody.)
    pub(super) fn put_back(&mut self, to: To) { let To::One(i) = to else { return }; self.listed(to); self.web.rev += 1; self.asks.push(Ask::Save); let who = self.house.rooms[i].id.clone(); self.call(Want::Desk(Letter::Relisted(to)), "POST", "/api/channels/dm", Some(json!({ "userId": who }))); }
    pub(super) fn put_back_went(&mut self, to: To, ok: bool, status: u32, v: &Value) { if ok { return self.house_channels(&v["channel"]); } self.unlist(to); self.tell(if status == 0 { "ต่อเน็ตไม่ได้ ลองอีกครั้ง" } else { "ทำไม่สำเร็จ ลองอีกครั้ง" }); }
    /// It is out of the list, here or on another machine of yours.
    pub(super) fn unlist(&mut self, to: To) { if let To::One(i) = to { let r = &mut self.house.rooms[i]; (r.unlisted, r.unread) = (true, 0); self.web.rev += 1; self.asks.push(Ask::Save); } }
    /// And back in it.
    pub(super) fn listed(&mut self, to: To) { if let To::One(i) = to { self.house.rooms[i].unlisted = false; } }
    pub(super) fn taken_off(&mut self, id: &str, ok: bool, status: u32) { if ok { return; } if let Some(to) = self.where_is(id) { self.listed(to); } self.web.rev += 1; self.asks.push(Ask::Save); self.tell(if status == 0 { "ต่อเน็ตไม่ได้ ลองอีกครั้ง" } else { "ทำไม่สำเร็จ ลองอีกครั้ง" }); }
    /// Those the server knows of, on whatever machine it was done. Whoever is not known here yet has theirs as soon as they are.
    pub(super) fn unlisted_are(&mut self, list: &[Value]) {
        for o in list { let (id, who, last) = (s(o, "id").to_string(), s(o, "userId").to_string(), net::born(s(o, "lastMessageId"))); match self.house.find(&who) { Some(i) if i != 0 => self.unlisted_is(i, id, last), _ => { self.net.unlisted.insert(who, (id, last)); } } }
    }
    pub(super) fn unlisted_is(&mut self, i: usize, id: String, last: i64) { let r = &mut self.house.rooms[i]; (r.chat, r.unlisted, r.unread) = (Some(id), true, 0); r.last = r.last.max(last); }
    /// The other button on a chat in the list, or a finger that stays on it.
    pub(super) fn dots_at(&mut self, p: [f32; 2]) -> bool {
        if !self.net.on() || self.over.is_some() || self.pane(p, false) != Some(Pane::List) { return false; } let Act::Open(to) = self.aim(p) else { return false }; let about = self.about_talk(to); self.act(Act::Desk(Do::Open(Desk::More(about)))); true
    }
}
