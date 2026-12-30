//! What the app lays over somebody's page, and what that leaves of the window. One rule, for every year there is and will be, at
//! every size: **a page lives in what the app leaves it, and its wallpaper goes on under all the rest.** It begins where that
//! begins and can be turned until its end is where that ends; what stands beside a page stands there only where there is room.
//! Whoever lays something new over a page says so in `clear`, and nowhere else: everything that has to know asks there. No year
//! says where its free places are, they follow from its board (tests_clear.rs goes through all of them, and looks at what is painted).
use super::*;
use crate::board::{self, Board, Seam};

/// So far a page keeps from what the app has there.
const AIR: f32 = 6.0;
/// And its end from the edge of a phone.
const END: f32 = 14.0;

/// In points, from the top left of where the page is drawn (`App::view`): it begins at `top`, ends at `foot`, and has the window as far as `right`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Clear { pub top: f32, pub right: f32, pub foot: f32 }

impl App {
    /// The strip along the top that is the machine's own: a phone's clock, or the buttons of a window without a bar.
    pub(super) fn brow_high(&self) -> f32 { if self.wide() { 0.0 } else if self.corner[1] > 0.0 || self.left() > 40.0 { self.safe[0].max(bar::TOP) } else { self.safe[0] } }
    /// What is left for a page now. Between going past pages and being in one of them (`out`) it is something in between: that is all that moves then.
    pub(super) fn clear(&self) -> Clear {
        let t = self.out.x.clamp(0.0, 1.0); if t <= 0.0 { return self.clear_at(false); } let b = self.clear_at(true); if t >= 1.0 { return b; } let a = self.clear_at(false); let m = |a: f32, b: f32| a + (b - a) * t; Clear { top: m(a.top, b.top), right: if self.place == Place::Swipe { a.right } else { b.right }, foot: m(a.foot, b.foot) }
    }
    /// `lived`: in a page, and not only going past it.
    pub(super) fn clear_at(&self, lived: bool) -> Clear {
        let high = self.view()[1]; let wide = self.wide();
        match (wide, lived) {
            // the card about them has a column of its own beside the page
            (true, false) => Clear { top: 0.0, right: self.w - swipe::CARD - 24.0, foot: high },
            // the small window one talks in stands in a corner: the page can be turned until its end is above it
            (true, true) => { let foot = if self.dressing() { self.foot_top() - self.top - 24.0 } else if let Some([x, y, ..]) = self.pop_at().filter(|_| self.pops.to > 0.0) && self.edge_of(self.cur()) > x { y - self.top - AIR } else { high }; Clear { top: 0.0, right: self.w, foot: foot - (self.strip_high * self.strip.x).max(self.moods_low()) } }
            // on a phone the card lies along the foot, over the five
            (false, false) => Clear { top: self.brow_high() + AIR, right: self.w, foot: self.full - bar::FOOT - self.safe[1] - swipe::GAP - self.strangers_card() - AIR },
            // the way back and what can be done there have a strip of their own at the top
            (false, true) => { let foot = if self.dressing() { self.foot_top() - 24.0 } else { self.full - self.safe[1].max(self.keys) - END }; Clear { top: self.roof_of_page(), right: self.w, foot: foot - (self.strip_high * self.strip.x).max(self.moods_low()) } }
        }
    }
    /// How far over its beginning a page rests, in its own points. What its owner put over its upper edge is seen, too.
    pub(super) fn before(&self, i: usize) -> f32 { ((self.clear().top) / self.zoom_of(i)).round() + self.hangs_over(i) }
    /// Where the page itself ends to the right, on the window.
    fn edge_of(&self, i: usize) -> f32 { self.laid(i).map_or(self.w, |(b, z)| if b.w < 1000.0 { (self.w + b.w * z) / 2.0 } else { b.reach * z }) }
    /// The bars a year has along the top and the foot of the window: what the app lays over the page stands between them.
    pub(super) fn bars_of(&self, i: usize) -> [f32; 2] { self.laid(i).filter(|l| l.0.w >= 1000.0).map_or([0.0; 2], |(b, z)| b.bars().map(|v| v * z)) }
    fn hangs_over(&self, i: usize) -> f32 { self.web.laid.get(&i).map_or(0.0, |l| -l.top().min(0.0)).round() }
    /// How far it can be turned: until all of it is there.
    pub(super) fn end(&self, i: usize) -> f32 { let Some(b) = self.worn(i) else { return 0.0 }; (self.all_long(i, b) - self.clear().foot / self.zoom_of(i)).max(-self.before(i)) }
    /// How long a page is, with what was put on it and what stands under it for want of room.
    pub(super) fn all_long(&self, i: usize, b: &Board) -> f32 { self.its_long(i, b) + if self.albums_there(i) { self.albums_high(i) / self.zoom_of(i) } else { 0.0 } }
    /// The same without its owner's albums (kept.rs), which the app puts under all that.
    pub(super) fn its_long(&self, i: usize, b: &Board) -> f32 { let own = self.long_page(i, b); own + self.under_it(i, b).map(|g| b.groups[g].at[3] + 24.0).sum::<f32>() }
    fn long_page(&self, i: usize, b: &Board) -> f32 { (b.h + self.web.flow.get(&i).map_or(0.0, board::Flow::end)).max(self.web.laid.get(&i).map_or(0.0, stuck::Lay::end) + 12.0 + if b.w < 1000.0 { 0.0 } else { b.bars()[1] }) }
    pub(super) fn down_to(&self, i: usize) -> f32 {
        let rest = -self.before(i); let Some(y) = self.web.down.get(&i).copied() else { return rest }; if self.place != Place::Swipe { return y.clamp(rest, self.end(i)); }
        // whoever goes past sees where it begins
        let t = self.out.x.clamp(0.0, 1.0); if t <= 0.0 { rest } else { let from = -((self.clear_at(true).top / self.zoom_of(i)).round() + self.hangs_over(i)); rest + (y - from).max(0.0) * t }
    }
    pub(super) fn turn_page(&mut self, dy: f32) { let i = self.cur(); let y = (self.down_to(i) - dy / self.zoom()).clamp(-self.before(i), self.end(i)); self.web.down.insert(i, y); }

    // ---- what a year has beside its page
    /// Windows of the year itself (its player, its friends) that keep to the right side, where there is no room for them now: they would lie on the page.
    /// (And those the small window one talks in would lie on.)
    fn no_room<'a>(&'a self, b: &'a Board) -> impl Iterator<Item = usize> + 'a { let pop = if self.place == Place::Swipe { None } else { self.pop_at().filter(|_| self.pops.to > 0.0) }; let (z, high) = (self.zoom_for(b), self.view()[1]); let right = self.clear().right / self.zoom_for(b); let w = self.w / self.zoom_for(b); (0..b.groups.len()).filter(move |g| b.beside(*g) && { let r = b.groups[*g].at; let x = r[0] + (w - b.w) * b.groups[*g].ax; x < b.reach - 6.0 || x + r[2] > right || pop.is_some_and(|p| { let y = (r[1] + (high / z - b.tall) * b.groups[*g].ay) * z + self.top; (x + r[2]) * z > p[0] && y + r[3] * z > p[1] }) }) }
    /// Those of them that are there now. (Most years have a second version of such a window for this, in the page itself: what says "narrow" on their boards. What has none is what is left here.)
    fn under_it<'a>(&'a self, i: usize, b: &'a Board) -> impl Iterator<Item = usize> + 'a { self.no_room(b).filter(move |g| self.is_there(i, b, *g)) }
    /// Is anything of this window drawn now?
    pub(super) fn is_there(&self, i: usize, b: &Board, g: usize) -> bool { b.draw.iter().any(|d| d.g == g + 1 && board::holds(&d.on, &|w| self.holds(i, w))) }
    /// Has a page to do without what its year keeps beside it?
    pub(super) fn narrow(&self, i: usize) -> bool { !self.roomy(i) || self.worn(i).is_some_and(|b| self.no_room(b).next().is_some()) }
    fn zoom_for(&self, b: &Board) -> f32 { if b.w < 1000.0 { 1.0 } else if self.w >= 2160.0 { 1.5 } else { 1.0 } }
    /// What has no room beside the page stands under it, and goes along when it is turned. (How far that is from where it would be.)
    pub(super) fn stands_under(&self, i: usize, b: &Board, g: usize) -> Option<[f32; 2]> {
        if b.w < 1000.0 { return None; } let size = self.sight(i); let at = b.groups[g].at; let o = b.off(g + 1, size, 0.0, &[]); let scroll = self.down_to(i).round();
        if self.under_it(i, b).any(|k| k == g) { let mut y = self.long_page(i, b); for k in self.under_it(i, b) { if k == g { break; } y += b.groups[k].at[3] + 24.0; } return Some([(b.reach - at[2] - 12.0).max(0.0) - at[0] - o[0], y - at[1] - o[1] - scroll]); }
        // what keeps to the left is the page's own first column: higher than the window it could not be read to its end
        (b.column(g) && at[1] + o[1] + at[3] > self.clear().foot / self.zoom_of(i)).then_some([0.0, -scroll])
    }

    /// How wide a page may be. (Beside a page that is opened the card is on its way out, and what it covered is there already.)
    pub(super) fn space(&self) -> f32 { if self.wide() && self.place == Place::Swipe { self.w - swipe::CARD - 24.0 } else { self.w } }
    /// The same while the card comes or goes: what stands in the middle of it moves over with it.
    pub(super) fn space_now(&self) -> f32 { if self.wide() && self.place.paged() { self.w - (swipe::CARD + 24.0) * (1.0 - self.out.x.clamp(0.0, 1.0)) } else { self.w } }
    /// How high the card is that lies there while one goes past pages.
    pub(super) fn strangers_card(&self) -> f32 { self.touch.card }
    /// From going past a page into it, or back: the page stays, and what lay over it goes, or comes.
    pub(super) fn leaving(&self) -> bool { self.place.paged() && self.out.x != self.out.to }
    /// Does a page lie in the window the same way whether one goes past it or is in it? Where it does not, there is nothing that could stay.
    pub(super) fn lies_as(&self, i: usize) -> Option<(f32, f32)> { self.laid(i).map(|(b, z)| (b.w, z)) }
    /// Was it turned so far that going back to its beginning would be a journey?
    pub(super) fn far_down(&self, i: usize) -> bool { self.down_to(i) + self.before(i) > self.view()[1] / self.zoom_of(i) * 0.5 }
    /// The other way round: the same part of the page (`v`) on its picture, so that the one can turn into the other. None when they are not laid out alike.
    pub(super) fn shown_part(&self, i: usize, v: [f32; 4]) -> Option<[f32; 4]> { let (b, z) = self.laid(i)?; if b.w < 1000.0 { return None; } let (x, y) = (self.w / z / 1440.0, self.view()[1] / z / 900.0); Some([v[0] * x, v[1] * y, (v[2] * x).min(1.0), (v[3] * y).min(1.0)]) }
    /// Which part of the page as it is painted now a picture of it shows (`u`, as in `covers`: that is a page 1440 wide and 900 high).
    pub(super) fn part_shown(&self, i: usize, u: [f32; 4], tall: f32) -> [f32; 4] {
        let [w, h] = [self.w, self.view()[1]]; let Some((b, z)) = self.laid(i) else { return [0.0, 0.0, 1.0, 1.0] }; if b.w < 1000.0 { return [0.0, 0.0, 1.0, (tall * w / h).min(1.0)]; }
        let r = [u[0] * 1440.0 * z / w, u[1] * 900.0 * z / h, u[2] * 1440.0 * z / w, u[3] * 900.0 * z / h]; let s = 1f32.min(1.0 / r[2]).min(1.0 / r[3]); [r[0] * s, r[1] * s, r[2] * s, r[3] * s]
    }

    // ---- where nothing can be turned
    /// From where to where a page is seen by whoever goes past it, in its own points. It is the same in every moment of opening it, so that nothing goes away to come again. None for whoever can turn it.
    fn not_turned(&self, i: usize) -> Option<[f32; 2]> { if self.wide() || !self.place.paged() || self.out.x >= 1.0 { return None; } let (c, z) = (self.clear_at(false), self.zoom_of(i)); let rests = -((c.top / z).round() + self.hangs_over(i)); Some([rests + c.top / z, rests + c.foot / z]) }
    /// Where the parts of a page are: where its owner put them, and a face not under the card.
    pub(super) fn parts_lie(&self, i: usize, e: &warren_page::Page, b: &Board, flow: &board::Flow, hide: &HashSet<usize>, prints: &HashMap<usize, board::Rect>) -> (Vec<board::Shift>, HashSet<usize>) {
        let mut ways = stuck::shifts(e, b, flow); let fit = self.not_turned(i).map(|[_, foot]| b.faces(foot, self.out.x, flow, &mut ways, &|w: &str| self.holds(i, w), hide, prints)).unwrap_or_default(); (ways, fit)
    }
    /// Going past, a page stands still, so nothing of it is shown by half: what has to be read or pressed and would end under the card is not begun. Pictures go on under it.
    pub(super) fn seam(&self, i: usize, b: &Board, flow: &board::Flow, lay: &stuck::Lay, hide: &HashSet<usize>, prints: &HashMap<usize, board::Rect>) -> Option<Seam> {
        let [top, foot] = self.not_turned(i)?; let has = |w: &str| self.holds(i, w);
        let things: Vec<(String, board::Rect, bool)> = lay.all.iter().filter(|s| s.part.is_none() && s.g == 0).map(|s| { let r = s.reach(); (s.id.clone(), [s.c[0] - r[0], s.c[1] - r[1], r[0] * 2.0, r[1] * 2.0], s.read) }).collect();
        Some(b.seam([top, foot], self.out.x.clamp(0.0, 1.0), flow, &lay.shifts, &has, hide, prints, &lay.fit, &things))
    }
}
