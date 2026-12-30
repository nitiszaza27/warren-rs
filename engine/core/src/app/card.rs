//! The card about somebody: a small window on their real page, whose it is, and what you can do about it. It opens where you
//! rest the pointer on somebody, or press them; on a phone it comes up from the foot.
//!
//! It is alive: what moves on their page moves in the window. That is one page painted twenty times a second at the most, and it
//! is the only one: every other page in the app is a picture. The same goes for a page the pointer rests on among your friends.
use super::{suit::Suit, *};
use crate::board;

/// The picture the living page is painted into (`Pic::Board`), past every room's own.
pub(super) const LIVE: u32 = 1 << 24;
/// How long the pointer rests on somebody before their card opens, and how long it may be elsewhere before it closes.
const REST: f32 = 0.36;
const AWAY: f32 = 0.24;
/// How long an open card moves, in seconds. Most people have read it by then.
const RESTS: f32 = 9.0;
const WIDE: f32 = 332.0;
/// From what size on a name on a page can be found there. In points of the page.
const TOLD: f32 = 12.0;
/// How much of a page a small window on it shows.
const NEAR: f32 = 0.66;

#[derive(Default)]
pub(super) struct Near {
    /// whose card is open, next to what, and whether it was pressed (then it stays until it is sent away)
    pub who: Option<usize>, from: [f32; 4], pub held: bool, /// 0 closed, 1 open; how far it was pulled down on a phone; since when
    pub(super) t: f32, pub pull: f32, born: f32, away: f32, /// where it is
    pub at: [f32; 4], /// the window of the card their page grows out of, once the card itself is gone
    pub grown: Option<(usize, [f32; 4], [f32; 4])>,
    /// everybody who can be pointed at now: whose, where, and how much there was to press before them
    pub spots: Vec<(usize, [f32; 4], usize)>, rest: Option<(usize, f32)>, /// there is a pointer, and not a finger
    pub mouse: bool, /// whose page is alive, among those that can be seen (`panes`), and how it was painted last
    live: Option<usize>, /// whose is when nobody is pointed at: while you are alone here, something moves
    pub main: Option<usize>, pub panes: Vec<(usize, [f32; 4])>, pub(super) seen: Option<(usize, u64, u32, Vec<Item>)>, /// from where to where there is something on it
    pub(super) span: [f32; 2],
}
fn holds([x, y, w, h]: [f32; 4], p: [f32; 2]) -> bool { p[0] >= x && p[0] < x + w && p[1] >= y && p[1] < y + h }

/// From where to where the top of a page has something on it: what is wide is its ground, not something.
fn span(items: &[Item]) -> [f32; 2] { items.iter().map(|t| &t.quad).filter(|q| q.a[2] < 420.0 && q.b[0] > 3.0 && q.b[0] < 400.0 && q.b[3] > 0.1).fold([1440.0, 0.0], |s, q| [s[0].min((q.a[1] - q.b[0]).max(0.0)), s[1].max((q.a[1] + q.b[0]).min(1440.0))]) }

impl App {
    /// Somebody is shown in `r`: pointed at or pressed, their card opens.
    pub(super) fn someone(&mut self, pen: &Pen, i: usize, r: [f32; 4]) { self.hot(pen, r, Act::Who(i)); self.known(pen, i, r); }
    /// The same where a press means something else.
    pub(super) fn known(&mut self, pen: &Pen, i: usize, [x, y, w, h]: [f32; 4]) { let c = pen.clip; let r = [x.max(c[0]), y.max(c[1]), (x + w).min(c[2]) - x.max(c[0]), (y + h).min(c[3]) - y.max(c[1])]; if r[2] > 0.0 && r[3] > 0.0 && pen.op > 0.4 { let n = self.hits.len(); self.near.spots.push((i, r, n)); } }
    pub(super) fn card_up(&mut self, i: usize, held: bool) {
        let m = self.mouse; let from = self.near.spots.iter().rev().find(|s| s.0 == i && holds(s.1, m)).map_or([m[0], m[1], 1.0, 1.0], |s| s.1);
        if self.near.who == Some(i) { self.near.held |= held; return; } let n = &mut self.near; (n.who, n.from, n.held, n.t, n.pull, n.born, n.away, n.rest) = (Some(i), from, held, 0.0, 0.0, self.time, 0.0, None); if held { self.asks.push(Ask::Tick); }
    }
    pub(super) fn card_away(&mut self) { let n = &mut self.near; (n.who, n.held, n.rest, n.t, n.pull) = (None, false, None, 0.0, 0.0); }
    /// Who is pointed at now, unless something lies over them.
    fn pointed(&self) -> Option<usize> { let m = self.mouse; self.near.spots.iter().rev().find(|s| holds(s.1, m)).filter(|s| !self.hits[s.2.min(self.hits.len())..].iter().any(|h| Self::over_hit(h, m))).map(|s| s.0) }
    /// Time goes by for the card. True while it moves, or is about to.
    pub(super) fn card_on(&mut self, dt: f32) -> bool {
        let mut on = false; let m = self.mouse; let free = self.press.is_none(); if free && self.near.pull > 0.0 { self.near.pull *= (-dt * 16.0).exp(); if self.near.pull < 0.5 { self.near.pull = 0.0; } on = true; }
        if self.near.who.is_some() && self.near.t < 1.0 { self.near.t = (self.near.t + dt / 0.16).min(1.0); on = true; }
        if self.near.mouse && self.wide() && free && !self.near.held {
            let who = self.pointed(); let on_it = self.near.who.is_some() && holds(self.near.at, m);
            match who { Some(i) if self.near.who != Some(i) && !on_it => match self.near.rest { Some((k, since)) if k == i => { on = true; if self.time - since > REST { self.card_up(i, false); } } _ => { self.near.rest = Some((i, self.time)); on = true; } }, _ => self.near.rest = None }
            if self.near.who.is_some() { if on_it || who == self.near.who { self.near.away = 0.0; } else { self.near.away += dt; on = true; if self.near.away > AWAY { self.card_away(); } } }
        }
        // one page is alive: the one on the card, else the one that is pointed at
        self.near.live = self.near.who.or(if self.near.mouse && self.over.is_none() { self.near.panes.iter().rev().find(|p| holds(p.1, m)).map(|p| p.0) } else { None }).or(self.near.main.filter(|_| self.over.is_none()));
        // (a page that is alive where it stands is no hurry: it changes twenty times a second at most, and a window paints what goes on by itself at the pace of a film. Only an open card is.)
        on || self.near.who.is_some() && self.stilled() < 1.0
    }
    /// The living page, painted again when something on it moved.
    pub(super) fn come_alive(&mut self) {
        self.ratios.insert(Pic::Board(LIVE), 1.6);
        let Some(i) = self.near.live.filter(|i| *i >= era::TRIED || *i < self.house.rooms.len() && self.worn(*i).is_some()) else { self.near.seen = None; return }; let now = if self.still { 0.0 } else { self.stand.unwrap_or(self.time) }.min(if self.near.who.is_some() { self.near.born + RESTS } else { f32::MAX }); let step = (now * 20.0) as u32; let rev = self.web.rev;
        if self.near.seen.as_ref().is_some_and(|s| (s.0, s.1, s.2) == (i, rev, step)) { return; } let s = if i >= era::TRIED { self.try_on(i - era::TRIED, step as f32 / 20.0) } else { self.era_door(i, step as f32 / 20.0) }; self.wish(&s.items);
        if self.near.seen.as_ref().is_none_or(|o| (o.0, o.1) != (i, rev)) { self.near.span = span(&s.items); }
        if self.near.seen.as_ref().is_none_or(|o| (o.0, o.1) != (i, rev) || o.3 != s.items) { self.web.ready.retain(|r| r.0 != LIVE); let items = s.items.clone(); self.web.ready.push((LIVE, 1.0, s)); self.near.seen = Some((i, rev, step, items)); } else if let Some(o) = &mut self.near.seen { o.2 = step; }
    }
    /// The picture of their page: the living one while it is theirs.
    pub(super) fn now_of(&self, i: usize) -> Pic { if self.near.live == Some(i) && self.near.who.is_none() && self.near.seen.as_ref().is_some_and(|s| s.0 == i) { Pic::Board(LIVE) } else { Pic::Still(i as u32) } }
    /// What is seen of a page in a picture of it, wherever that is (`r`): the page itself, and not the wall beside it, where nothing is.
    pub(super) fn near_part(&self, pen: &Pen, i: usize, r: [f32; 4]) -> [f32; 4] { let [_, _, a, b] = pen.crop(Pic::Still(i as u32), r[2], r[3]); let near = if i >= era::TRIED || self.worn(i).is_some() { NEAR } else { 1.0 }; [0.0, 0.0, a * near, b * near] }
    /// A window on the upper part of somebody's page, near enough to see what it is. It is where the page grows out of when it is pressed, and it is alive under the pointer.
    pub(super) fn window_on(&mut self, pen: &mut Pen, i: usize, r: [f32; 4], round: f32) {
        let c = self.tone(); let u = self.near_part(pen, i, r); self.doors.insert(i); self.covers.push((i, r, u)); let k = pen.clip; self.near.panes.push((i, [r[0].max(k[0]), r[1].max(k[1]), r[2].min(k[2] - r[0]), r[3].min(k[3] - r[1])])); pen.flat(r, c.lift, round, 0, 0.0, None);
        let p = self.now_of(i); pen.art(r, p, Some(u), round, Fix::default(), None, None);
    }

    /// The card, over everything. A page that is footage is its own scene, between what is under its window and what is over it.
    pub(super) fn card(&mut self) -> Vec<Scene> {
        let Some(i) = self.near.who.filter(|i| *i < self.house.rooms.len()) else { return vec![] }; let size = [self.w, self.top + self.h + self.foot]; let mut hole = ([0.0; 4], 0);
        let mut items = self.pen(|a, pen| hole = a.card_drawn(pen, i)); self.wish(&items); let scene = |items| Scene { film: DARK, at: [0.0; 2], size, grade: [1.0, 1.0, 1.0, 0.0], focus: 0.5, cut: None, items };
        if self.worn(i).is_some() || self.near.t < 1.0 || self.near.pull > 0.0 || self.stilled() >= 1.0 { return vec![scene(items)]; }
        // its film, as large as on a door: what stands on it is twice what the card is wide, so it drifts by like any other page
        let ([x, y, w, h], n) = hole; let top = items.split_off(n.min(items.len())); let mut s = self.door(i); let [dx, dy] = self.drift([s.size[0] - w, s.size[1] - h]); (s.at, s.cut) = ([x - dx, y - dy], Some([x, y, x + w, y + h])); self.wish(&s.items); vec![scene(items), s, scene(top)]
    }
    /// How far a window has wandered over a page there is this much more of: out, and back to where the page starts, once.
    fn drift(&self, [a, b]: [f32; 2]) -> [f32; 2] { let t = if self.stand.is_some() || self.still { 0.0 } else { ((self.time - self.near.born - 1.2) / (RESTS - 1.2)).clamp(0.0, 1.0) }; let far = 0.5 - 0.5 * (t * std::f32::consts::TAU).cos(); /* a whole point of the page at a time: its letters are dots, and stay so */ [(a.max(0.0) * 0.45 * far).round(), (b.clamp(0.0, 110.0) * 0.6 * far).round()] }
    /// An open card moves for a few seconds and then lies still, and so does the page on it: 0 while it moves, 1 when nothing on it does. A window nobody touches is not painted again.
    pub(super) fn stilled(&self) -> f32 { if self.still { 1.0 } else if self.near.who.is_some() { ((self.time - self.near.born - RESTS) / 0.5).clamp(0.0, 1.0) } else { 0.0 } }
    fn card_drawn(&mut self, pen: &mut Pen, i: usize) -> ([f32; 4], usize) {
        let wide = self.wide(); let s = self.dressy(i); let end = self.top + self.h + self.foot; let t = self.near.t; let e = 1.0 - (1.0 - t).powi(3); let cw = if wide { WIDE } else { self.w - 16.0 };
        let (h, _) = self.rehearse(pen, |a, pen| a.within(s.as_ref(), |a| a.card_in(pen, s.as_ref(), i, [0.0, 0.0, cw, 400.0])));
        let r = if wide {
            // beside whoever it is about, on the side with more room
            let f = self.near.from; let x = if f[0] + f[2] + 12.0 + cw < self.w - 10.0 && (f[0] < self.w * 0.5 || f[0] - 12.0 - cw < 10.0) { f[0] + f[2] + 12.0 } else if f[0] - 12.0 - cw > 10.0 { f[0] - 12.0 - cw } else { (f[0] + f[2] / 2.0 - cw / 2.0).clamp(10.0, self.w - cw - 10.0) };
            let over = x < f[0] + f[2] && x + cw > f[0]; let least = self.top + 10.0; let most = (end - h - 10.0).max(least); let y = if over { let under = f[1] + f[3] + 10.0; if under <= most { under } else { f[1] - h - 10.0 } } else { f[1] + f[3] / 2.0 - h * 0.36 }.clamp(least, most); [x.round(), (y + (1.0 - e) * 10.0).round(), cw, h]
        } else { [8.0, (end - self.safe[1].max(8.0) - h + (1.0 - e) * (h + 20.0) + self.near.pull).round(), cw, h] };
        self.near.at = r; let all = [0.0, 0.0, self.w, end];
        if !wide { pen.flat(all, [0.02, 0.02, 0.025, 0.5 * e * (1.0 - self.near.pull / 600.0).max(0.0)], 0.0, 0, 0.0, None); } if self.near.held { self.hot(pen, all, Act::Leave); }
        if wide { pen.op = t; } self.thrown(pen, r, if s.is_some() { 3.0 } else { 20.0 });
        self.hot(pen, r, if wide { Act::Panel } else { Act::Pane(Pane::Near) }); self.within(s.as_ref(), |a| a.card_in(pen, s.as_ref(), i, r)).1
    }
    /// Is their page called by their name, for all to read, in this much of it? Then the card, which is a window on just that, does not say it once more.
    fn is_called_in(&self, i: usize, [x, y, w, h]: [f32; 4]) -> bool {
        let r = &self.house.rooms[i]; let Some((e, b)) = r.era.as_ref().and_then(|e| Some((e, board::of(warren_page::like(&e.id))?))) else { return false };
        let bare = |t: &str| { let v: String = t.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect(); if v.is_empty() { t.trim().to_string() } else { v } }; let name = bare(&r.name); if name.is_empty() { return false; }
        let ways = stuck::shifts(e, b, &board::Flow::default()); b.words.iter().filter(|k| k.id == "title" && board::holds(&k.on, &|c| self.holds(i, c))).any(|k| {
            let s = k.p.checked_sub(1).and_then(|p| ways.get(p)).copied().unwrap_or_default(); let c = s.way.at([k.at[0], k.at[1] + k.at[3] / 2.0]); // (it begins there, whatever is behind it)
            !s.off && k.style.s * s.way.s >= TOLD && c[0] >= x && c[0] < x + w * 0.6 && c[1] > y && c[1] < y + h && bare(&e.words.get(&k.id).cloned().unwrap_or_else(|| self.unwritten(i, &k.id))).contains(&name) })
    }
    /// What is on it, from the top. Gives back how high that is, where the window lies, and how many things are under it.
    fn card_in(&mut self, pen: &mut Pen, s: Option<&Suit>, i: usize, r: [f32; 4]) -> (f32, ([f32; 4], usize)) {
        let c = self.tone(); let wide = self.wide(); let m = if s.is_some() { 13.0 } else { 6.0 }; let (round, inner) = if s.is_some() { (0.0, 0.0) } else { (20.0, 15.0) }; pen.flat(r, c.paper, round, 0, 0.0, None); if let Some(s) = s { self.mount(pen, s, r, [m, m, m], 0.8); }
        let win = [r[0] + m, r[1] + m, r[2] - m * 2.0, if wide { 172.0 } else { 196.0 }]; self.doors.insert(i); pen.flat(win, c.lift, inner, 0, 0.0, None);
        let mut called = false; // two points of the page to one of the window: dot for dot where there are two to a point
        if self.worn(i).is_some() { let page = [1440.0, 900.0]; let z = [win[2] * 2.0, win[3] * 2.0]; let [l, r] = if self.near.span[1] > self.near.span[0] { self.near.span } else { [0.0, page[0]] }; let from = (l - 24.0).min(page[0] - z[0]).max(0.0); called = self.is_called_in(i, [from, 0.0, z[0], z[1]]); let [dx, dy] = self.drift([(r + 24.0).min(page[0]) - z[0] - from, page[1] - z[1]]); let dx = dx + from.round(); let u = [dx / page[0], dy / page[1], z[0] / page[0], z[1] / page[1]]; self.covers.insert(0, (i, win, u)); let p = if self.near.seen.as_ref().is_some_and(|s| s.0 == i) { Pic::Board(LIVE) } else { Pic::Still(i as u32) }; pen.art(win, p, Some(u), inner, Fix::default(), None, None); }
        else { let u = [0.0, 0.0, (win[2] / 640.0).min(1.0), (win[3] / 400.0).min(1.0)]; pen.art(win, Pic::Still(i as u32), Some(u), inner, Fix::default(), None, None); }
        let n = pen.items.len(); let still = self.stilled(); if still > 0.0 && still < 1.0 && self.worn(i).is_none() { /* a film goes over into its still */ let was = pen.op; pen.op *= still; pen.art(win, Pic::Still(i as u32), Some([0.0, 0.0, (win[2] / 640.0).min(1.0), (win[3] / 400.0).min(1.0)]), inner, Fix::default(), None, None); pen.op = was; } self.hot(pen, win, Act::Card(i)); let l = win[0] + 15.0; let w = win[2] - 30.0; let foot = win[1] + win[3];
        // (nothing stands on a picture of their page. Of a film nobody dressed their face is beside their name, under it)
        if s.is_some() { pen.flat([win[0], foot, win[2], 1.0], c.line, 0.0, 0, 0.0, None); } if i != 0 { self.dots(pen, [l + w - 10.0, foot + 30.0], i); }
        let (l0, w0) = (l, w); let (l, w) = if self.worn(i).is_none() { let f = 42.0; self.portrait(pen, i, [l, foot + 14.0], f, None); (l + f + 12.0, w - f - 12.0) } else { (l, w) }; let at = if called { self.whats_up(pen, i, [l, foot + 19.0, w - if i == 0 { 0.0 } else { 36.0 }]).max(foot + if i == 0 { 14.0 } else { 38.0 }) + 14.0 } else { self.who_is(pen, s, i, [l, foot + 14.0, w - if i == 0 { 0.0 } else { 36.0 }]) + 14.0 }; let (l, w) = (l0, w0); let half = (w - 8.0) / 2.0; let (t, strong, act) = if i == 0 { (self.to_dress(), true, Act::Dress) } else { self.bonding(i) }; if self.chat == Some(To::One(i)) && matches!(act, Act::Pop(_)) { /* (one is writing with them already) */ let to = To::One(i); let can = self.can_nudge(to); self.button(pen, [l, at, if can { half } else { w }, 40.0], self.tr("เปิดห้อง"), true, true, Act::Card(i)); if can { self.button(pen, [l + half + 8.0, at, half, 40.0], self.tr("สะกิด"), false, true, Act::Desk(account::Do::Nudge(to))); } } else { self.button(pen, [l, at, half, 40.0], self.tr(t), strong, true, act); self.button(pen, [l + half + 8.0, at, half, 40.0], self.tr("เปิดห้อง"), false, true, Act::Card(i)); }
        (at + 40.0 + 15.0 + m - r[1], (win, n))
    }
}
