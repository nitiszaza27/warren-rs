//! A conversation is here from its newest message back, with nothing missing in between. Only while somebody is led to something said long ago
//! (quoted.rs, recall.rs) the page around that lies here too, and between it and the rest is a gap: it is drawn as one, and filled from the side one
//! comes to it from. Nothing else has to know of it. Whoever leaves the conversation leaves what lies before the gap, and nothing of that is kept.
use super::{net::{theirs, whole}, *};

/// Which page of a conversation: the newest, what was said before that one or after it, or where it was said (docs/api.md §27).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Piece { New, Before(String), After(String), Around(String) }
/// Sorts after every name the server gives. A gap that ends here: the newest messages are not here (yet).
pub(super) const END: &str = "~";
/// How high a gap is drawn; so many messages are asked for to fill one; and so long after one did not come it is asked for again.
const HIGH: f32 = 44.0;
const FILL: usize = 50;
const AGAIN: i64 = 4_000;

/// What lies between two of the server's names, and neither of them.
type Between = [String; 2];
/// What is still not known once everything from `lo` to `hi` is.
fn without(all: Vec<Between>, lo: &str, hi: &str) -> Vec<Between> {
    all.into_iter().flat_map(|[a, b]| { if hi <= a.as_str() || lo >= b.as_str() { return vec![[a, b]]; } let mut v = vec![]; if lo > a.as_str() { v.push([a, lo.to_string()]); } if hi < b.as_str() { v.push([hi.to_string(), b]); } v }).collect()
}
/// Only what comes after the last gap.
pub(super) fn after_last(talk: &mut Vec<Msg>, gaps: &[String]) { let Some(last) = gaps.iter().max() else { return }; if last == END { talk.retain(|m| !theirs(&m.id)); } else if let Some(k) = talk.iter().position(|m| theirs(&m.id) && whole(&m.id) >= last.as_str()) { talk.drain(..k); } }

fn names(talk: &[Msg]) -> Vec<String> { talk.iter().filter(|m| theirs(&m.id)).map(|m| whole(&m.id).to_string()).collect() }

impl App {
    /// What may have been said there and is not among these (names of messages, oldest first). `tail`: after the last of them too.
    fn unknown(&self, to: To, have: &[String], tail: bool) -> Vec<Between> {
        let (Some(first), Some(last)) = (have.first(), have.last()) else { return vec![[String::new(), END.into()]] }; let mut v = if self.net.whole.contains(&to) { vec![] } else { vec![[String::new(), first.clone()]] };
        for g in self.net.gaps.get(&to).into_iter().flatten().filter(|g| *g != END) { if let Some(m) = have.iter().rev().find(|m| *m < g) { v.push([m.clone(), g.clone()]); } } if tail || self.no_end(to) { v.push([last.clone(), END.into()]); } v
    }
    /// May that one be there, though it is not here?
    pub(super) fn may_be_there(&self, to: To, id: &str) -> bool { let have = names(self.house.talk(to)); self.net.on() && !self.has_ended(to) && self.line_to(to).is_some() && self.unknown(to, &have, true).iter().any(|[a, b]| id > a.as_str() && id < b.as_str()) }
    /// Its newest messages are not here.
    pub(super) fn no_end(&self, to: To) -> bool { self.net.gaps.get(&to).is_some_and(|g| g.iter().any(|g| g == END)) }
    /// Is that the conversation one is in, large or small?
    fn stands_in_it(&self, to: To) -> bool { self.pop == Some(to) || self.place.talks() && self.chat == Some(to) }

    /// Puts a page where it belongs, in the place of what was here of it, and knows what is missing then. `have`: the server's messages that are here, `new`: the page,
    /// both oldest first. `short`: there was less than was asked for, so that is all there is (before, after). Gives back all of it.
    pub(super) fn lay_in(&mut self, to: To, mut have: Vec<Msg>, new: Vec<Msg>, piece: &Piece, short: [bool; 2]) -> Vec<Msg> {
        let of = |m: Option<&Msg>| m.map_or(String::new(), |m| whole(&m.id).to_string()); let (first, last, was) = (of(new.first()), of(new.last()), of(have.last())); let lo = if short[0] { String::new() } else { first.clone() }; let hi = if short[1] { END.into() } else { last.clone() };
        let (lo, hi) = match piece { Piece::New => (lo, END.into()), Piece::Before(x) => (lo, x.clone()), Piece::After(x) => (x.clone(), hi), Piece::Around(_) => (lo, hi) };
        // what does not hang together with the newest goes, but not from under somebody who is reading it. (Under a post there are no gaps.)
        if *piece == Piece::New && lo > was && (matches!(to, To::Under(_)) || !self.stands_in_it(to)) { have.clear(); self.net.gaps.remove(&to); }
        let left = without(self.unknown(to, &names(&have), hi > was), &lo, &hi); if left.iter().any(|b| b[0].is_empty()) { self.net.whole.remove(&to); } else { self.net.whole.insert(to); }
        let gaps: Vec<String> = left.into_iter().filter(|b| !b[0].is_empty()).map(|[_, b]| b).collect(); let had = self.net.gaps.remove(&to).is_some(); if had || !gaps.is_empty() { self.forget_highs_of(to); } if !gaps.is_empty() { self.net.gaps.insert(to, gaps); }
        // (what lies between its ends and did not come was taken away there. One that is said to be deleted goes on saying so, until the newest are read anew)
        let over = |m: &Msg| { let id = whole(&m.id); match piece { Piece::New => id >= first.as_str(), Piece::Before(_) => false, Piece::After(_) | Piece::Around(_) => m.state != State::Gone && id >= first.as_str() && id <= last.as_str() } };
        have.retain(|m| !over(m) && !new.iter().any(|n| whole(&n.id) == whole(&m.id))); let at = have.iter().position(|m| !new.is_empty() && whole(&m.id) > first.as_str()).unwrap_or(have.len()); have.splice(at..at, new); have
    }
    /// Something was said just now: it is the newest there is, whatever is missing before it.
    pub(super) fn end_is(&mut self, to: To, id: &str) { if let Some(g) = self.net.gaps.get_mut(&to) { for g in g { if g == END && theirs(id) { *g = whole(id).into(); } } } }
    /// Before which of them something is missing.
    pub(super) fn gaps_in(&self, to: To) -> Vec<usize> { self.net.gaps.get(&to).map_or(vec![], |g| g.iter().filter_map(|g| self.house.talk(to).iter().position(|m| theirs(&m.id) && whole(&m.id) >= g.as_str())).collect()) }
    pub(super) fn gap_high(gaps: &[usize], k: usize) -> f32 { if gaps.contains(&k) { HIGH } else { 0.0 } }
    /// It says that more is coming here.
    pub(super) fn draw_gap(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) { let c = self.tone(); let look = Look { size: 13.0, side: Side::Centre, max: w - 40.0, ..Look::default() }; let t = self.tr(if self.net.stuck() { "ยังต่อไม่ติด กำลังลองใหม่" } else { "รอข้อความแป๊บนึง..." }); let tw = pen.kit.ty.measure(t, None, look).0; self.laid_under(pen, [x + (w - tw) / 2.0, y + 13.0, tw, 18.0]); pen.text(x + w / 2.0, y + 13.0, t, None, look, c.soft, 1.0); }
    /// The gaps that are near what one sees are filled, from the side one is on. `at`: how far above the foot of the place each lies; `h`: how high the place is, `slid`: how far one has turned back.
    /// (Not on the way somewhere: what is passed by is not read.)
    pub(super) fn fill_gaps(&mut self, to: To, at: &[(usize, f32)], [slid, h]: [f32; 2]) {
        if self.net.gaps.is_empty() || !self.net.on() || self.now() < self.net.gap_wait || self.going() { return; } let id = |a: &App, k: usize| a.house.talk(to).get(k).map(|m| whole(&m.id).to_string());
        for &(k, y) in at { if y < slid - h || y > slid + 2.0 * h { continue; } let p = if y > slid + h / 2.0 { id(self, k).map(Piece::Before) } else { k.checked_sub(1).and_then(|k| id(self, k)).map(Piece::After) }; if let Some(p) = p { return self.ask_piece(to, p, FILL); } }
        if slid < 2.0 * h && self.no_end(to) && let Some(m) = self.house.talk(to).iter().rev().find(|m| theirs(&m.id)) { let id = whole(&m.id).to_string(); self.ask_piece(to, Piece::After(id), FILL); }
    }
    pub(super) fn gap_waits(&mut self) { self.net.gap_wait = self.now() + AGAIN; }
    /// Whoever is not in it any more finds it as it always is: from the newest back.
    pub(super) fn close_gaps(&mut self) { if self.net.gaps.is_empty() { return; } let left: Vec<To> = self.net.gaps.keys().copied().filter(|t| !self.stands_in_it(*t)).collect(); for to in left { self.close_gaps_of(to); } }
    pub(super) fn close_gaps_of(&mut self, to: To) { let Some(g) = self.net.gaps.remove(&to) else { return }; after_last(self.house.talk_mut(to), &g); self.net.whole.remove(&to); self.forget_highs_of(to); for p in [Pane::Talk(to), Pane::Small(to)] { self.rolls.remove(&p); } self.redraw(to); }
}
