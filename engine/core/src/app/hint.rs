//! A word beside a key, for whoever is new. There is no tutorial: when it is quiet, the one key that would do most for somebody now breathes, and a few words
//! stand beside it, as a friend would say them. Nothing is dimmed, nothing counts steps, nothing has to be closed. It goes for good when the thing was done, however
//! that was; whoever goes past it hears no more of it that day, and after three days never again. What was done is read from what is true, not from what was pressed.
use super::{bar::solid, *};

/// What there is to say, in the order in which a life here begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Hint { Dress, Look, Friend, Hello, Mood, Sofa, Crew }
const ALL: [Hint; 7] = [Hint::Dress, Hint::Look, Hint::Friend, Hint::Hello, Hint::Mood, Hint::Sofa, Hint::Crew];
/// So long nothing has to happen before one comes; so long it is there before it counts as seen, and so long at most; so long there is none after one; and so many a day.
const QUIET: f32 = 2.6; const SEEN: f32 = 1.0; const LONG: f32 = 14.0; const APART: f32 = 25.0; const A_DAY: usize = 3; const DAYS: u8 = 3;

/// The one that is shown. `calm`: since when nobody does anything; `went`: when the last one went; `look`: not asked again before that.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Hints { now: Option<(Hint, f32)>, calm: f32, went: Option<f32>, off: f32, look: f32 }

#[cfg(test)] impl Hints { /// For tests of something else: nothing is said beside any key.
    pub(super) fn silent() -> Hints { Hints { look: f32::MAX, ..Hints::default() } } }
impl Hint {
    fn id(self) -> &'static str { match self { Hint::Dress => "dress", Hint::Look => "look", Hint::Friend => "friend", Hint::Hello => "hello", Hint::Mood => "mood", Hint::Sofa => "sofa", Hint::Crew => "crew" } }
    fn words(self) -> &'static str { match self { Hint::Dress => "แต่งห้องของคุณ เริ่มตรงนี้", Hint::Look => "แวะดูห้องคนอื่น", Hint::Friend => "ชวนเพื่อนมาดูห้องคุณ", Hint::Hello => "ทักเพื่อนสักคำ", Hint::Mood => "อารมณ์เปลี่ยน ห้องก็เปลี่ยนตามได้", Hint::Sofa => "ดูหนังด้วยกันได้จากตรงนี้", Hint::Crew => "ตั้งแก๊งกับเพื่อนได้" } }
}
impl App {
    /// It was done, whether anybody spoke of it or not.
    fn did(&self, h: Hint) -> bool {
        let r = &self.house.rooms; match h {
            Hint::Dress => r[0].era.as_ref().is_some_and(|e| !e.id.is_empty() && !e.starter),
            Hint::Look => !self.house.passed.is_empty(), Hint::Friend => r.iter().skip(1).any(|r| matches!(r.bond, Bond::Friend | Bond::Asks | Bond::Asked)),
            Hint::Hello => r.iter().any(|r| r.talk.iter().any(|m| m.me && !m.note)) || self.house.groups.iter().any(|g| g.talk.iter().any(|m| m.me && !m.note)),
            Hint::Mood => self.several(), Hint::Sofa => r.iter().map(|r| &r.talk).chain(self.house.groups.iter().map(|g| &g.talk)).any(|t| t.iter().any(|m| (3..nudge::DID).contains(&m.did))) || self.at_something(), Hint::Crew => !self.house.crews.is_empty() }
    }
    /// Which key it stands beside here, if this is a place to speak of it.
    fn beside_what(&self, h: Hint) -> Option<Act> {
        let front = !self.deep() || self.wide(); let friends = self.house.rooms.iter().skip(1).filter(|r| r.bond == Bond::Friend).count(); match h {
            Hint::Dress => match self.place { Place::Page(0) => Some(Act::Dress), Place::Feed | Place::Chats | Place::People if front => Some(Act::Card(0)), _ => None },
            /* (only where there is somebody to look at) */ Hint::Look => (front && self.place == Place::Feed && self.strangers_and_friends(0).iter().any(|i| *i != 0)).then_some(Act::Tab(Place::Swipe)), Hint::Friend => (front && matches!(self.place, Place::Feed | Place::Chats)).then_some(Act::Tab(Place::People)),
            Hint::Hello => (friends > 0 && front && matches!(self.place, Place::Feed | Place::People)).then_some(Act::Tab(Place::Chats)),
            /* (first a page, then several of them) */ Hint::Mood => (self.place == Place::Page(0) && self.did(Hint::Dress) && self.moods_offered()).then_some(Act::Mood(sides::Do::Open)),
            Hint::Sofa => self.chat.filter(|to| self.place == Place::Chats && matches!(to, To::One(_) | To::Many(_)) && self.house.talk(*to).iter().filter(|m| !m.note).count() >= 4 && !self.sofa_out(*to)).map(|to| Act::Show(show::Do::Sofa(to))),
            Hint::Crew => (friends > 1 && front && matches!(self.place, Place::Feed | Place::Chats | Place::People)).then_some(Act::Tab(Place::Crews)) }
    }
    fn hint_day(&self) -> i64 { when::wall(self.now(), self.tz).day }
    /// It may still be spoken of: not done, not gone past today, and not on three days already.
    fn hint_left(&self, h: Hint) -> bool { !self.did(h) && self.house.own.hints.iter().find(|k| k.0 == h.id()).is_none_or(|k| k.1 < DAYS && k.2 != self.hint_day()) }
    pub(super) fn hint_next(&self) -> Option<(Hint, Act)> { let day = self.hint_day(); if self.house.own.hints.iter().filter(|k| k.2 == day).count() >= A_DAY { return None; } ALL.into_iter().filter(|h| self.hint_left(*h)).find_map(|h| self.beside_what(h).map(|a| (h, a))) }
    /// Nobody does anything, nothing moves, nothing else has something to say.
    fn hint_quiet(&self) -> bool { self.net.on() && self.press.is_none() && self.keys < 40.0 && self.scribbled.is_none() && (self.live.is_empty() || self.text(self.live).trim().is_empty()) && self.over.is_none() && self.menu.is_none() && self.pop.is_none() && self.near.who.is_none() && self.toast.is_none() && self.notice.is_none() && self.together.ring.is_none() && !self.dressing() && !self.touch.moves() && !self.at_something() && !self.net.coming() && !self.picking() && self.wheel.is_none() }
    /// Every step of the clock: is it quiet, has one been seen, is it time for one. Gives back whether anything has to be painted.
    pub(super) fn hint_on(&mut self) -> bool {
        let quiet = self.hint_quiet(); if !quiet { self.advice.calm = self.time; }
        if let Some((h, born)) = self.advice.now {
            let same = self.beside_what(h).is_some() && !self.did(h); if self.time - born > SEEN && self.house.own.hints.iter().find(|k| k.0 == h.id()).is_none_or(|k| k.2 != self.hint_day()) { let day = self.hint_day(); match self.house.own.hints.iter_mut().find(|k| k.0 == h.id()) { Some(k) => (k.1, k.2) = (k.1 + 1, day), None => self.house.own.hints.push((h.id().into(), 1, day)) } self.asks.push(Ask::Save); }
            if !quiet || !same || self.advice.off > 0.0 || self.time - born > LONG { if self.advice.off == 0.0 { self.advice.off = self.time; } if self.time - self.advice.off > 0.25 || self.beside_what(h).is_none() { (self.advice.now, self.advice.off, self.advice.went) = (None, 0.0, Some(self.time)); } } return true;
        }
        // (what is due is waited for awake; whether there is one is not asked with every step)
        if !quiet || self.advice.went.is_some_and(|t| self.time - t <= APART) || self.time < self.advice.look { return false; }
        let Some((h, _)) = self.hint_next() else { self.advice.look = self.time + 1.5; return false }; if self.time - self.advice.calm > QUIET { self.advice.now = Some((h, self.time)); } true
    }
    /// The key breathes, and the words stand beside it: under it at the head of the window, over it at the foot, and never on what else can be pressed there more than they must.
    pub(super) fn hint_shown(&mut self, pen: &mut Pen) {
        let Some((h, born)) = self.advice.now else { return }; let Some(act) = self.beside_what(h) else { return }; let Some(k) = self.hits.iter().rev().find(|k| k.act == act).map(|k| (k.c, k.half)) else { return }; let (c, half) = k; if c[1] < 0.0 || c[1] > self.full { return; }
        let age = self.time - born; let t = (age / 0.5).min(1.0) * if self.advice.off > 0.0 { 1.0 - ((self.time - self.advice.off) / 0.25).min(1.0) } else { 1.0 }; let t = t * t * (3.0 - 2.0 * t); let own = self.bars_in().1; let was = std::mem::replace(&mut pen.op, t);
        // the breath: a ring that grows out of the key and is gone, every two seconds and a half
        let s = half[0].min(half[1]).min(20.0); let ring = |pen: &mut Pen, g: f32, a: f32| { let q = s + g; pen.flat([c[0] - q, c[1] - q, q * 2.0, q * 2.0], [own[0], own[1], own[2], a], q, 0, 2.0, None); }; if self.still { ring(pen, 1.0, 0.7); } else { let b = (age / 2.5).fract(); ring(pen, 12.0 * b, 0.75 * (1.0 - b) * (b * 8.0).min(1.0)); }
        let words = self.tr(h.words()); let look = Look { size: 14.0, bold: true, ..Look::default() }; let tw = pen.kit.ty.measure(words, None, look).0.ceil(); let (bw, bh) = (tw + 26.0, 34.0); let foot = c[1] > self.full * 0.5; let x = (c[0] - bw / 2.0).clamp(10.0, (self.w - bw - 10.0).max(10.0)).round(); let gap = half[1].min(24.0) + 10.0 + (1.0 - t) * 5.0; let y = if foot { c[1] - gap - bh } else { c[1] + gap }.round();
        self.shade(pen, [x, y, bw, bh], 17.0); pen.flat([x, y, bw, bh], solid(own), 17.0, 0, 0.0, None); let ink = bar::on(solid(own)); let tip = c[0].clamp(x + 18.0, x + bw - 18.0); for n in 0..5 { let q = 10.0 - n as f32 * 2.0; let ty = if foot { y + bh + n as f32 } else { y - 1.0 - n as f32 }; pen.flat([tip - q / 2.0, ty, q, 1.0], solid(own), 0.0, 0, 0.0, None); }
        pen.text(x + 13.0, y + bh / 2.0 - 10.0, words, None, look, ink, 1.0); self.hot(pen, [x, y, bw, bh], act); pen.op = was;
    }
    /// Somebody does something: whatever it is, they need no telling now.
    pub(super) fn hint_by(&mut self) { self.advice.calm = self.time; if self.advice.now.is_some() && self.advice.off == 0.0 { self.advice.off = self.time.max(0.001); } }
    /// All of them once more, for whoever wants to hear it again.
    pub(super) fn hints_again(&mut self) { self.house.own.hints.clear(); self.advice = Hints::default(); self.advice.calm = self.time; self.asks.push(Ask::Save); self.tell("คำแนะจะขึ้นมาทีละอัน"); }
}
