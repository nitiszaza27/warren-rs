//! What comes next is made ready while nothing moves. A page of some year is hundreds of letters nobody has drawn before, and cut in the one frame in which
//! it opens they took longer than a frame has. So once the app lies still, those of whoever is on the window to be pressed are cut a few at a time, and first of
//! all of whoever a finger or the pointer is on. Nothing of it is seen, nothing is asked for over the net, what was
//! said to each other there is left out of it (`unsaid`), and what was there is as it was.
use super::*;

/// How much of it is done in one frame (`Type::made`), a little under two thousandths of a second on an M5, and four times that in a browser; and while somebody holds a finger on it.
pub(super) const FEW: u32 = 60; const HELD: u32 = 180;
/// For how many people at the most, until the sheet of letters is thrown away.
const MANY: usize = 8;

#[derive(Default)]
pub(super) struct Early { /// whose letters are all there, and on which sheet, in which window
    pub done: Vec<usize>, pub of: (u32, [u32; 2]), /// where one was in the last frame
    at: Option<Place>, /// there is more to do, so one more frame is asked for: each says so for itself
    pub on: bool, /// when anything last went somewhere (what only stirs where it is, as pictures on a page do, does not count)
    pub moved: f32, /// no picture is asked for
    pub hush: bool }

impl App {
    /// Whose page this opens.
    fn leads_to(&self, a: Act) -> Option<usize> { match a { Act::Card(i) | Act::Who(i) | Act::Visit(i) if i < self.house.rooms.len() => Some(i), _ => None } }
    /// At the start of a frame, while what there was to press in the last one is still known.
    pub(super) fn make_early(&mut self) {
        self.early.on = false; let of = (self.kit().turn, [self.w, self.full].map(f32::to_bits)); if self.early.of != of { self.early.of = of; self.early.done.clear(); }
        // the frame in which one comes somewhere is the one all of this is for: it does nothing else, and what there was to press belongs to where one was
        if self.early.at.replace(self.place) != Some(self.place) { self.early.moved = self.time; return; }
        if self.stand.is_some() || self.cover.x != self.cover.to || self.kit().full || self.kit().heard.is_some() { return; }
        let held = self.press.filter(|p| !p.moved && p.mode == Drag::Tap && self.time - p.t > 0.03).and_then(|p| self.leads_to(self.hit(p.from)));
        let new = |a: &App, i: &usize| !a.early.done.contains(i);
        if let Some(i) = held { if new(self, &i) { self.early.on = true; if self.letters(i, HELD, true) { self.early.done.push(i); } } return; }
        if self.press.is_some() || self.near.who.is_some() || self.over.is_some() || self.time - self.early.moved < 0.1 || self.early.done.len() >= MANY || !self.kit().roomy() { return; }
        let near = self.leads_to(self.hit(self.mouse)); let Some(i) = near.into_iter().chain(self.hits.iter().filter_map(|h| self.leads_to(h.act))).find(|i| new(self, i)) else { return };
        self.early.on = true; if self.letters(i, FEW, false) { self.early.done.push(i); }
    }
    /// Cuts some of the letters on somebody's page. True when it has all of them. `bodies`: names of gold or light as well, one a frame, and each takes as long as it takes.
    pub(super) fn letters(&mut self, i: usize, few: u32, bodies: bool) -> bool {
        let (was, pane) = (self.place, Pane::Window(i)); let rolled = self.rolls.get(&pane).copied(); let (flow, laid, photos) = (self.web.flow.remove(&i), self.web.laid.remove(&i), self.photos.len()); if was != Place::Swipe { self.place = Place::Page(i); }
        self.kit().few = Some(few); self.kit().bodies = bodies; self.early.hush = true;
        self.unsaid(i, |a| if a.worn(i).is_some() { let web = a.web.hold(); a.compose(i); a.web.put_back(web); } else { a.pen(|a, pen| a.page(pen, i, false)); });
        self.early.hush = false; self.place = was; match rolled { Some(r) => { self.rolls.insert(pane, r); } None => { self.rolls.remove(&pane); } }
        self.web.flow.remove(&i); self.web.flow.extend(flow.map(|f| (i, f))); self.web.laid.remove(&i); self.web.laid.extend(laid.map(|l| (i, l)));
        // (a photo nobody asked for has no number yet)
        self.photos.truncate(photos); self.ratios.retain(|p, _| !matches!(p, Pic::Photo(n) if (photos..EMOJI as usize).contains(&(*n as usize))));
        let kit = self.kit(); kit.few = None; !std::mem::take(&mut kit.short)
    }
    #[cfg(test)] pub(super) fn ready_early(&self, i: usize) -> bool { self.early.done.contains(&i) }
}
