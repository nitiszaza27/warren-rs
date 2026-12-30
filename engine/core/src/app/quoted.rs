//! To something that was said: what an answer repeats, or a line that was found by its words (recall.rs). However far back it is, one is taken to it at once,
//! with what was said around it (gaps.rs); under a post what is not here yet is read page after page until it is. There it stands out for a moment. What is
//! gone is said to be gone. And there is a way back: to the answer that led there, or to the newest.
use super::{gaps::Piece, net::{all, s, theirs, whole}, *};
use serde_json::Value;

/// How long it stands out, and how much of that it takes to fade.
const LIT: [f32; 2] = [2.6, 0.9];
/// So many are read at a time on the way there; the most the server gives. And so many are around one, half of them before it.
pub(super) const STEP: usize = 100;
pub(super) const AROUND: usize = 60;
const GONE: &str = "ข้อความนี้ถูกลบแล้ว";

/// On the way to a message.
struct Seek { to: To, id: String, since: f32, /// what the first of them here was when more was asked for
    was: String, /// what it lies in is on its way
    asked: bool, /// where it will be shown, when that is not on the window yet
    pane: Option<Pane>, /// what leads back from there: the answer that was pressed; without one, the newest there is
    by: Option<String> }
#[derive(Default)]
pub(super) struct Quoted { seeks: Option<Seek>, /// the one that stands out, and since when
    lit: Option<(To, String, f32)>, /// where one was, before one was led away from there. None: at the newest
    from: Option<(Pane, To, Option<String>)> }

impl App {
    /// To what message `k` answers.
    pub(super) fn to_answered(&mut self, to: To, k: usize) {
        let Some(q) = self.house.talk(to).get(k).and_then(|m| m.re.clone()) else { return }; if q.gone { self.notice = Some((q.text, self.time)); return; }
        let by = Some(self.house.talk(to)[k].id.clone()); self.lead(Seek { to, id: q.id, since: self.time, was: String::new(), asked: false, pane: None, by });
    }
    /// To that message of a conversation that is open, or was opened just now, in `pane`.
    pub(super) fn lead_to(&mut self, to: To, id: String, pane: Pane) { self.lead(Seek { to, id, since: self.time, was: String::new(), asked: false, pane: Some(pane), by: None }); }
    fn lead(&mut self, s: Seek) { let to = s.to; self.quoted = Quoted { seeks: Some(s), lit: None, from: self.quoted.from.take() }; self.seek_on(to, 200, false); }
    /// Somebody turned elsewhere: nobody is taken away from there.
    pub(super) fn seek_no_more(&mut self) { self.quoted.seeks = None; }
    /// What lies around one came: is somebody still on the way there, and is it in it? (Without it nothing of the conversation is touched.)
    pub(super) fn awaits_led(&mut self, to: To, ok: bool, piece: &Piece, v: &Value) -> bool {
        let Piece::Around(id) = piece else { return true }; if !self.quoted.seeks.as_ref().is_some_and(|s| s.to == to && whole(&s.id) == id) { return false; } if !ok || all(v, "messages").iter().any(|m| s(m, "id") == id) { return true; }
        self.quoted.seeks = None; self.unquote(to, id); self.tell(GONE); false
    }
    /// A page of it came (`status`: how that went, `ours`: it was the one that was asked for because of this), or none was needed: it is here, or it is asked for, or it is not there.
    pub(super) fn seek_on(&mut self, to: To, status: u32, ours: bool) {
        let Some(mut s) = self.quoted.seeks.take_if(|s| s.to == to) else { return }; let Some(pane) = s.pane.or_else(|| self.pane_of(to)) else { return };
        let (at, first) = { let t = self.house.talk(to); (t.iter().position(|m| whole(&m.id) == whole(&s.id)), t.iter().find(|m| theirs(&m.id)).map_or(String::new(), |m| whole(&m.id).to_string())) };
        if let Some(k) = at { let m = &self.house.talk(to)[k]; if m.state == State::Gone { return self.tell(GONE); } let id = m.id.clone(); self.quoted.lit = Some((to, whole(&id).into(), self.time)); if !self.seen_whole(pane, to, k) { if s.by.is_none() || self.quoted.from.as_ref().is_none_or(|f| (f.0, f.1) != (pane, to)) { self.quoted.from = Some((pane, to, s.by)); } self.goes_to(pane, id); } return; }
        // (another page of it came meanwhile)
        if s.asked && !ours { self.quoted.seeks = Some(s); return; } if !(200..300).contains(&status) { return self.tell(if status == 0 { "ต่อเน็ตไม่ได้ ลองอีกครั้ง" } else { "ทำไม่สำเร็จ ลองอีกครั้ง" }); }
        // (they are named in the order they were said in: whatever is older than the first one here may still come)
        let under = matches!(to, To::Under(_)); let there = if under { first.as_str() >= whole(&s.id) && first != s.was && self.more_before(to) } else { !s.asked && self.may_be_there(to, whole(&s.id)) }; if !theirs(&s.id) || !there { self.unquote(to, &s.id); return self.tell(GONE); }
        let id = whole(&s.id).to_string(); (s.was, s.asked) = (first, true); self.quoted.seeks = Some(s); if under { self.ask_before(to, STEP); } else { self.ask_piece(to, Piece::Around(id), AROUND); }
    }
    /// Is there a way back from here to where one was led from? Not once one has come there, or past it, by oneself.
    pub(super) fn leads_back(&mut self, pane: Pane) -> bool {
        let Some((p, to, by)) = &self.quoted.from else { return false }; if *p != pane { return false; }
        let there = match by { Some(id) => { let at = self.house.talk(*to).iter().position(|m| m.id == *id); let far = self.rows.iter().filter(|r| r.0 == *to).map(|r| r.1).max(); at.is_none() || far.is_none() || far >= at } None => !self.no_end(*to) && self.rolls.get(&pane).is_none_or(|r| r[0] < 24.0) };
        if there { self.quoted.from = None; } !there
    }
    /// What the way back is called.
    pub(super) fn back_says(&self) -> &'static str { if matches!(self.quoted.from, Some((_, _, None))) { "ไปข้อความล่าสุด" } else { "กลับไปที่เดิม" } }
    pub(super) fn to_answer(&mut self, pane: Pane) {
        let Some((_, to, by)) = self.quoted.from.take_if(|f| f.0 == pane) else { return }; let Some(id) = by else { self.quoted = Quoted::default(); return self.to_newest(pane, to) };
        self.quoted = Quoted { lit: Some((to, whole(&id).into(), self.time)), ..Quoted::default() }; self.goes_to(pane, id);
    }
    /// Down to the last thing said. Where that never came, what is here goes, and it is asked for.
    fn to_newest(&mut self, pane: Pane, to: To) { if self.no_end(to) { self.close_gaps_of(to); return self.ask_piece(to, Piece::New, 30); } if let Some(id) = self.house.talk(to).last().map(|m| m.id.clone()) { self.goes_to(pane, id); } }
    /// What it said is gone, and so is what was repeated of it.
    pub(super) fn unquote(&mut self, to: To, id: &str) { let t = self.tr(GONE).to_string(); let mut any = false; for m in self.house.talk_mut(to) { if let Some(q) = m.re.as_mut().filter(|q| whole(&q.id) == whole(id)) { (q.text, q.gone, any) = (t.clone(), true, true); } } if any { self.redraw(to); } }
    /// Where it is shown now.
    fn pane_of(&self, to: To) -> Option<Pane> { self.hits.iter().rev().find_map(|h| match h.act { Act::Pane(p) if match p { Pane::Talk(t) | Pane::Small(t) => t == to, Pane::Post => matches!(to, To::Under(_)), Pane::Over => matches!(to, To::Under(_)) && matches!(self.over, Some(over::Over::Post(_))), _ => false } => Some(p), _ => None }) }
    fn seen_whole(&self, pane: Pane, to: To, k: usize) -> bool { let Some(h) = self.hits.iter().rev().find(|h| matches!(h.act, Act::Pane(p) if p == pane)) else { return false }; self.rows.iter().any(|(t, n, r)| *t == to && *n == k && r[1] >= h.c[1] - h.half[1] && r[1] + r[3] <= h.c[1] + h.half[1]) }
    /// How much a message stands out now.
    pub(super) fn stands_out(&self, to: To, id: &str) -> f32 { match &self.quoted.lit { Some((t, l, since)) if *t == to && whole(id) == l => ((LIT[0] - (self.time - since)) / LIT[1]).clamp(0.0, 1.0), _ => 0.0 } }
    /// How strongly the quoted line is written: it comes and goes while what it repeats is being looked for.
    pub(super) fn quote_ink(&self, to: To, q: &Quote) -> f32 { match &self.quoted.seeks { Some(s) if s.to == to && s.id == q.id => if self.still { 0.5 } else { 0.65 + 0.35 * ((self.time - s.since) * 5.0).cos() }, _ => 1.0 } }
    pub(super) fn quoting(&self) -> bool { self.quoted.seeks.is_some() || self.quoted.lit.as_ref().is_some_and(|l| self.time - l.2 < LIT[0] + 0.05) }
}
