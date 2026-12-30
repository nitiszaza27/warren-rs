//! One stays where one reads. Whoever turned back to what was said before has the same words before them while others talk on, while a picture gets its
//! size, while an older page of words comes in above; and something small at the foot says that there is more, and leads there. Whoever is at the end
//! stays at the end. The same in a talk, in a crew's, on the window of a page (what hangs from its foot) and under a post (what is read from its top).
use super::{bar::solid, *};
use crate::icons;

/// So far off the end of a talk one is still at its end.
const NEAR: f32 = 24.0;
/// How long the way to what is new takes.
const GOES: f32 = 0.28;
/// And how much of it is seen, however long it is: so many times what one sees at once.
const WAY: f32 = 1.6;
/// So many of those far below what one sees are measured anew each time it is drawn.
const AGAIN: usize = 48;

#[derive(Default)]
pub(super) struct Stays { /// the first of them that can be seen, and how far its top is from what does not move: the foot of a talk, the head of a post
    at: HashMap<Pane, Mark>, /// until when everything that came was seen
    seen: HashMap<To, f32>, /// what is further on and nobody has seen: how many, and the first of them
    new: HashMap<Pane, (u32, String)>, goes: Option<Goes>, /// when the post was opened
    since: f32, high: HashMap<Pane, Highs> }
/// How high each of them was, from the first one on (none yet: not a number). Whoever reads thousands of messages back has as many below them, and to measure
/// them all for every picture takes longer than a picture may. What lies more than two windows below is taken from here, and a few of those are measured anew
/// each time: should one have changed meanwhile, nobody sees it, because what one reads stays where it is.
#[derive(Default)]
struct Highs { wide: f32, first: String, all: Vec<f32>, turn: usize }
impl Highs { /// For these messages now: older ones may have come in above, and some at the end.
    fn fits(&mut self, talk: &[Msg], wide: f32) {
        let Some(first) = talk.first().map(|m| &m.id) else { return self.all.clear() }; if self.wide != wide || talk.len() < self.all.len() { self.all.clear(); }
        if *first != self.first { match talk.iter().position(|m| m.id == self.first).filter(|_| !self.all.is_empty()) { Some(by) => drop(self.all.splice(..0, std::iter::repeat_n(f32::NAN, by))), None => self.all.clear() } self.first = first.clone(); }
        self.wide = wide; self.all.resize(talk.len(), f32::NAN); self.turn = if self.turn + AGAIN < talk.len() { self.turn + AGAIN } else { 0 };
    }
    fn known(&self, k: usize) -> Option<f32> { self.all.get(k).copied().filter(|t| !t.is_nan() && !(self.turn..self.turn + AGAIN).contains(&k)) } }
impl App { /// Something came in between, or went: what was measured is of others now.
    pub(super) fn forget_highs_of(&mut self, to: To) { for p in [Pane::Talk(to), Pane::Small(to)] { self.stays.high.remove(&p); } } }
impl Stays { #[cfg(test)] pub(super) fn forget_highs(&mut self) { self.high.clear(); } }
struct Mark { id: String, far: f32, nth: usize }
struct Goes { pane: Pane, id: String, from: f32, since: f32, /// it ends this far under the top of the place: some points, and a part of how high that is
    under: [f32; 2] }
impl Goes { fn left(&self, time: f32) -> f32 { (1.0 - ((time - self.since) / GOES).clamp(0.0, 1.0)).powi(3) } }

impl App {
    /// To the first of what is new; and when nothing is, back to where one was led from (quoted.rs).
    pub(super) fn to_new(&mut self, p: Pane) {
        let Some((_, id)) = self.stays.new.get(&p).cloned() else { return self.to_answer(p) }; self.seek_no_more(); self.go_there(p, id, [12.0, 0.0]);
    }
    /// To this one, with what was said around it.
    pub(super) fn goes_to(&mut self, p: Pane, id: String) { self.go_there(p, id, [0.0, 0.34]); }
    fn go_there(&mut self, p: Pane, id: String, under: [f32; 2]) {
        self.fling = None; self.raised.by_hand();
        self.stays.goes = Some(Goes { pane: p, id, from: self.rolls.get(&p).map_or(0.0, |r| r[0]), since: if self.still { self.time - 1.0 } else { self.time }, under });
    }
    pub(super) fn going(&self) -> bool { self.stays.goes.as_ref().is_some_and(|g| self.time - g.since < GOES + 0.05) }
    /// A hand has it: nothing else moves it now.
    pub(super) fn stays_put(&mut self, p: Pane) { if self.stays.goes.as_ref().is_some_and(|g| g.pane == p) { self.stays.goes = None; } }
    /// Is this one of those somebody would want to know of?
    fn counts(&self, m: &Msg) -> bool { !m.me && !m.note && !self.folded(m) }

    /// Where that one is now: mostly where it was.
    fn where_now(&self, to: To, m: &Mark) -> Option<usize> { let t = self.house.talk(to); if t.get(m.nth).is_some_and(|o| o.id == m.id) { Some(m.nth) } else { t.iter().rposition(|o| o.id == m.id) } }

    // ---- what hangs from its foot
    /// How high each of them is (`high`), from the last one back, as far as one sees; and it is turned to where one was, whatever has grown below that. `wide`, `h`: how
    /// large the place is; `foot`: how much of that is free under the last one; `z`: how large its measure is drawn.
    pub(super) fn hung_back(&mut self, pane: Pane, to: To, [wide, h, foot, z]: [f32; 4], mut high: impl FnMut(&mut App, usize) -> f32) -> Vec<f32> {
        let n = self.house.talk(to).len(); let was = self.rolls.get(&pane).map_or(0.0, |r| r[0]) / z; let mut now = was; let place = |a: &App, id: &str| a.house.talk(to).iter().rposition(|m| m.id == id);
        let goes = self.stays.goes.as_ref().filter(|g| g.pane == pane).and_then(|g| place(self, &g.id).map(|k| (k, g.from / z, g.left(self.time), g.under[0] + g.under[1] * h))); if goes.is_none() { self.stays_put(pane); }
        let mut hold = if now * z < NEAR || goes.is_some() { None } else { self.stays.at.get(&pane).and_then(|m| self.where_now(to, m).map(|k| (k, m.far))) };
        let mut aim = goes.map(|g| g.0); let there = aim.is_some(); let (mut tall, mut far) = (vec![], foot); let mut highs = self.stays.high.remove(&pane).unwrap_or_default(); highs.fits(self.house.talk(to), wide);
        for k in (0..n).rev() {
            if far > now + h + 300.0 && hold.is_none() && aim.is_none() { break; } let t = highs.known(k).filter(|t| far + t < was - 2.0 * h).unwrap_or_else(|| high(self, k)); highs.all[k] = t; tall.push(t); far += t;
            if let Some((_, old)) = hold.filter(|m| m.0 == k) { now = (now + far - old).max(0.0); hold = None; }
            if aim == Some(k) { let (_, from, left, under) = goes.unwrap_or_default(); let end = (far + under - h).max(0.0); /* (a long way: only its last part is seen) */ now = end + (from.clamp(end - WAY * h, end + WAY * h) - end) * left; if left <= 0.0 { self.stays.goes = None; } aim = None; }
        }
        self.stays.high.insert(pane, highs); if there && tall.len() == n { now = now.min((far + 14.0 - h).max(0.0)); }
        if now != was { let r = self.rolls.entry(pane).or_default(); r[0] = now * z; r[1] = r[1].max(r[0]); } tall
    }
    /// It lies as it was drawn: where one is, and what of the new has been seen.
    pub(super) fn hung_so(&mut self, pane: Pane, to: To, [h, foot, z]: [f32; 3], tall: &[f32]) {
        let n = self.house.talk(to).len(); let now = self.rolls.get(&pane).map_or(0.0, |r| r[0]) / z; let mut far = foot; let mut top = None; let ends = now * z < NEAR; let time = self.time; let seen = *self.stays.seen.entry(to).or_insert(time); let mut till = if ends { time } else { seen }; let (mut many, mut first) = (0, String::new());
        for (j, t) in tall.iter().enumerate() {
            let k = n - 1 - j; let m = &self.house.talk(to)[k]; if !ends && m.born > seen && *t > 0.0 && self.counts(m) { if far - now >= 0.0 { till = till.max(m.born); } else { many += 1; first = m.id.clone(); } }
            far += t; if *t > 0.0 && far > now && (top.is_none() || far - now <= h + 0.5) { top = Some(Mark { id: m.id.clone(), far, nth: k }); }
        }
        self.stays.seen.insert(to, till); if let Some(m) = top { self.stays.at.insert(pane, m); } if many > 0 { self.stays.new.insert(pane, (many, first)); } else { self.stays.new.remove(&pane); }
    }

    // ---- what is read from its top
    /// The same under a post: `from` is how far down the first of them begins, `tall` how high each is.
    pub(super) fn read_on(&mut self, pane: Pane, to: To, from: f32, tall: &[f32]) {
        let now = self.rolls.get(&pane).map_or(0.0, |r| r[0]); if self.low { return; } let Some((k, m)) = self.stays.at.get(&pane).and_then(|m| self.where_now(to, m).filter(|k| *k < tall.len()).map(|k| (k, m))) else { return };
        // (at the very top it is the post one looks at: then only older words are put in above, and what grows there grows downwards)
        let by = from + tall[..k].iter().sum::<f32>() - m.far; if by == 0.0 || now <= 0.0 && k == m.nth { return; } let r = self.rolls.entry(pane).or_default(); r[0] = (r[0] + by).max(0.0); r[1] = r[1].max(r[0]); self.raised.grew(by);
    }
    /// On the way to what is new, and there. `end`: as far as it goes.
    pub(super) fn read_to_new(&mut self, pane: Pane, to: To, [from, end, h]: [f32; 3], tall: &[f32]) {
        let Some(g) = self.stays.goes.as_ref().filter(|g| g.pane == pane) else { return }; let Some(k) = self.house.talk(to).iter().position(|m| m.id == g.id).filter(|k| *k < tall.len()) else { self.stays.goes = None; return };
        let left = g.left(self.time); let to = (from + tall[..k].iter().sum::<f32>() - g.under[0] - g.under[1] * h).min(end).max(0.0); let at = to + (g.from - to) * left; if left <= 0.0 { self.stays.goes = None; self.low = to >= end - 1.0; } self.rolls.insert(pane, [at, end]);
    }
    /// `h`: how much of it is seen.
    pub(super) fn read_so(&mut self, pane: Pane, to: To, [from, h]: [f32; 2], tall: &[f32]) {
        let [now, end] = self.rolls.get(&pane).copied().unwrap_or_default(); let ends = now >= end - 1.0; let time = self.time; let seen = *self.stays.seen.entry(to).or_insert(time); let mut till = if ends { time } else { seen }; let (mut many, mut first, mut top, mut far) = (0, String::new(), None, from);
        for (k, t) in tall.iter().enumerate() {
            let m = &self.house.talk(to)[k]; let foot = far + t; if !ends && m.born > seen && *t > 0.0 && self.counts(m) { if foot - now <= h + 1.0 { till = till.max(m.born); } else { if many == 0 { first = m.id.clone(); } many += 1; } }
            if *t > 0.0 && far - now < h && (top.is_none() && far - now >= -0.5) { top = Some(Mark { id: m.id.clone(), far, nth: k }); } far = foot;
        }
        self.stays.seen.insert(to, till); if let Some(m) = top { self.stays.at.insert(pane, m); } else { self.stays.at.remove(&pane); } if many > 0 { self.stays.new.insert(pane, (many, first)); } else { self.stays.new.remove(&pane); }
    }
    /// Another post is opened: nothing in it is new to whoever has not looked yet.
    pub(super) fn opens_new(&mut self, pane: Pane, to: To) { self.stays.at.remove(&pane); self.stays.new.remove(&pane); self.stays.seen.remove(&to); (self.stays.goes, self.stays.since) = (None, self.time); }
    /// Would what comes there now be new to somebody? Not what a post that was only just opened brings along.
    pub(super) fn lately(&self, to: To) -> bool { !matches!(to, To::Under(_)) || self.time - self.stays.since > 4.0 }

    pub(super) fn new_said(&self, p: Pane) -> String { match self.stays.new.get(&p) { Some((n, _)) if *n > 1 => self.tr("ข้อความใหม่ {}").replace("{}", &n.to_string()), Some(_) => self.tr("ข้อความใหม่").into(), None => self.tr(self.back_says()).into() } }
    /// Something came that one has not seen, or an answer led one here: small, over the end of what is seen, whose middle and foot are given.
    pub(super) fn says_new(&mut self, pen: &mut Pen, pane: Pane, [mid, foot]: [f32; 2]) {
        if self.stays.goes.is_some() || !self.leads_back(pane) && !self.stays.new.contains_key(&pane) { return; } let c = self.tone(); let t = self.new_said(pane); let look = Look { size: 13.5, bold: true, ..Look::default() }; let w = pen.kit.ty.measure(&t, None, look).0.ceil() + 48.0; let r = [(mid - w / 2.0).round(), (foot - 44.0).round(), w, 34.0]; let ink = [c.paper[0], c.paper[1], c.paper[2]];
        self.shade(pen, r, 17.0); pen.flat(r, solid(c.ink), 17.0, 0, 0.0, None); pen.icon([r[0] + 21.0, r[1] + 17.0], icons::DOWN, 16.0, ink, 1.0); pen.text(r[0] + 34.0, r[1] + 7.4, &t, None, look, ink, 1.0); self.hot(pen, [r[0] - 6.0, r[1] - 6.0, w + 12.0, 46.0], Act::Latest(pane));
    }
}
