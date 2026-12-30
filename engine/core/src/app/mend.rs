//! What was said is changed afterwards: its words come back to where one writes, in the way they were written, and go out again from there. What was
//! begun in that place meanwhile waits, and is back when it is done.
use super::{net::{Want, theirs, whole}, *};
use crate::words;
use serde_json::{Value, json};

/// Which one, the way it is written, what stood in the field before it, and what its words were.
#[derive(Clone, Debug)]
pub(super) struct Mend { pub to: To, pub id: String, pub hand: String, pub draft: String }

impl App {
    /// Only what you said yourself and everybody has, where one may still write. A GIF, a card or a photo alone has no words to change; and what stands
    /// under a post is taken back or stays as it is.
    pub(super) fn may_mend(&self, to: To, m: &Msg) -> bool { m.me && !m.note && m.state == State::Said && !m.text.is_empty() && !matches!(to, To::Under(_)) && (theirs(&m.id) || !self.net.on()) && !self.has_ended(to) && self.crew_silent(to).is_none() }
    pub(super) fn mend_this(&mut self, to: To, k: usize) {
        self.unmend(); let Some(m) = self.house.talk(to).get(k).filter(|m| self.may_mend(to, m)) else { return }; let (hand, text) = if m.raw.is_empty() { (String::new(), m.text.clone()) } else { words::undone(&m.raw) }; let id = m.id.clone();
        self.re.remove(&to); self.shelf.open = false; self.dyeing = false; let draft = self.drafts.insert(to, text).unwrap_or_default(); self.mends = Some(Mend { to, id, hand, draft }); self.live = self.field_of(to); self.asks.push(Ask::Focus); self.web.rev += 1;
    }
    /// It stays as it was. True: something was being changed.
    pub(super) fn unmend(&mut self) -> bool { let Some(m) = self.mends.take() else { return false }; self.give_back(m); true }
    fn give_back(&mut self, m: Mend) { if m.draft.is_empty() { self.drafts.remove(&m.to); } else { self.drafts.insert(m.to, m.draft); } if self.shelf.of == Some(m.to) { self.shelf.open = false; } self.web.rev += 1; }
    /// The arrow up in a field with nothing in it: the last thing you said there, for changing it without a hand on the mouse. False: the arrow is for
    /// whoever else wants it.
    pub fn mend_last(&mut self) -> bool { let Some(to) = self.taker().filter(|t| self.live == self.field_of(*t) && self.mends.is_none() && self.drafts.get(t).is_none_or(|d| d.is_empty())) else { return false }; let k = self.house.talk(to).iter().rposition(|m| m.me && !m.note).filter(|k| self.may_mend(to, &self.house.talk(to)[*k])); if let Some(k) = k { self.mend_this(to, k); } k.is_some() }
    /// Done: it says this now, for everybody.
    pub(super) fn mend(&mut self, text: &str) {
        let text = text.trim().to_string(); let Some(m) = self.mends.clone() else { return }; let to = m.to; let Some(k) = self.house.talk(to).iter().position(|o| o.id == m.id) else { self.mends = None; self.drafts.insert(to, text); return self.tell("ข้อความนี้ถูกลบแล้ว") };
        // (with nothing left of it, it would have to be taken back: that has a sign of its own)
        if text.is_empty() && self.house.talk(to)[k].photo.is_none() && self.house.talk(to)[k].paper.is_none() { return; } self.mends = None; let raw = if text.is_empty() || m.hand.is_empty() || !words::is_way(&m.hand) { text.clone() } else { words::written(&m.hand, &text) }; let same = { let o = &self.house.talk(to)[k]; raw == if o.raw.is_empty() { o.text.as_str() } else { o.raw.as_str() } }; let id = m.id.clone(); self.give_back(m); if same { return; }
        let (plain, kept) = (words::plain(&raw), words::kept(&raw)); let calls = self.calls_out(to, &plain); let o = &mut self.house.talk_mut(to)[k]; let was = Box::new(o.clone()); (o.text, o.raw, o.calls, o.edited) = (plain, kept, calls, true); self.redraw(to); self.asks.extend([Ask::Save, Ask::Tick]);
        if self.net.on() && let Some(p) = self.line_to(to) { self.call(Want::Mended { to, was }, "PATCH", &format!("{p}/{}", whole(&id)), Some(json!({ "content": raw }))); }
    }
    pub(super) fn mended_there(&mut self, to: To, was: Msg, status: u32, v: &Value) {
        if (200..300).contains(&status) { return; } let id = was.id.clone(); let Some(o) = self.house.talk_mut(to).iter_mut().find(|m| m.id == id) else { return }; let new = std::mem::replace(o, was); self.redraw(to); self.asks.push(Ask::Save);
        // what was written is not lost: it stands where it was written, and one press sends it again
        if self.mends.is_none() && self.taker() == Some(to) && self.drafts.get(&to).is_none_or(|d| d.is_empty()) && let Some(k) = self.house.talk(to).iter().position(|m| m.id == id) { self.mend_this(to, k); if self.mends.is_some() { let (hand, text) = if new.raw.is_empty() { (String::new(), new.text) } else { words::undone(&new.raw) }; self.drafts.insert(to, text); if let Some(m) = &mut self.mends { m.hand = hand; } } }
        self.tell(if status == 0 { "ต่อเน็ตไม่ได้ ยังไม่ได้แก้" } else { desk::refusal(v).unwrap_or("แก้ไม่สำเร็จ ลองอีกครั้ง") });
    }
}
