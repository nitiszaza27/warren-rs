//! Fingers. A mouse points and a wheel rolls, both exactly; a finger covers what it presses, throws things, pulls them past
//! their end, drags a screen aside to get back to the last one and pushes a sheet down to be rid of it. What a phone does with
//! all of that is here, so it is the same on every system. A shell says once that it has fingers (`App::fingers`).
use super::*;

/// How far a finger may wander and still be pressing.
const SLOP: f32 = 10.0;
/// How far past the beginning the feed is pulled to be looked at again, and where it waits meanwhile.
const AGAIN: [f32; 2] = [72.0, 46.0];

/// Something pulled past its end: how far it was pulled, how far it shows, how fast it moves by itself.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pull { pub(super) k: Pane, raw: f32, x: f32, v: f32, held: bool, rests: f32 }
/// One screen moving over another. `still` is the one that is no longer (or not yet) lived in; `over`: it is the one on top.
/// `x` 0: the one on top covers the window, 1: it is gone.
struct Slide { still: Vec<Scene>, over: bool, x: Spring, held: bool, turn: u32 }
#[derive(Default)]
pub(super) struct Touch {
    pub on: bool, pub(super) pull: Option<Pull>, slide: Option<Slide>, /// how far what is lifted over everything has been pushed down, and which of the things painted is its first
    sink: Option<Spring>, pub lifted: usize, /// the first of the things painted that is a bar, or lies over the bars
    pub bars: usize, /// the same among the words heard (spoken.rs), and how many of them are where they belong
    pub heard: usize, pub placed: usize, /// how many of the words heard, and of what can be pressed, are somebody's page: the app itself lies over them
    pub page: (usize, usize), /// how high the card came out that lies beside a page one goes past, or under it
    pub card: f32, /// where that card stands beside somebody's page: whose, and how far down
    pub beside: Option<(usize, f32)>, /// since when the feed is being asked for again
    again: Option<f32>, /// the ink of whatever lies at the very top of the window, where a phone has its clock
    pub brow: [f32; 3], /// how light everything is that lies under something (light.rs)
    pub light: light::Light }

/// How fast a finger goes: what it did lately counts, what it did before does not.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Pace { run: [f32; 2], sum: [f32; 2], of: f32 }
impl Touch { /// something crosses the window, or is pushed down
    pub fn moves(&self) -> bool { self.slide.is_some() || self.sink.is_some() } }
impl Pace {
    pub fn moved(&mut self, d: [f32; 2]) { self.run = [self.run[0] + d[0], self.run[1] + d[1]]; }
    pub fn tick(&mut self, dt: f32) { if dt <= 0.0 { return; } let k = (-dt / 0.035).exp(); for a in 0..2 { self.sum[a] = self.sum[a] * k + self.run[a] / dt * (1.0 - k); } self.of = self.of * k + 1.0 - k; self.run = [0.0; 2]; }
    /// Points a second, across and down.
    pub fn speed(&self) -> [f32; 2] { if self.of <= 0.0 { [0.0; 2] } else { self.sum.map(|v| v / self.of) } }
}

/// The further it is pulled the less it gives, and never more than `room`.
fn rubber(raw: f32, room: f32) -> f32 { let a = raw.abs(); raw.signum() * (1.0 - 1.0 / (a * 0.55 / room.max(1.0) + 1.0)) * room }
/// How far it was pulled, when this is how far it shows.
fn drawn(x: f32, room: f32) -> f32 { let a = x.abs().min(room * 0.95); x.signum() * a * room / (room - a) / 0.55 }
fn aside(mut all: Vec<Scene>, dx: f32, [w, h]: [f32; 2]) -> Vec<Scene> {
    for s in &mut all { let c = s.cut.unwrap_or([0.0, 0.0, w, h]); s.at[0] += dx; s.cut = Some([(c[0] + dx).clamp(0.0, w), c[1], (c[2] + dx).clamp(0.0, w), c[3]]); } all
}

impl App {
    /// This machine is used with fingers, or no longer is.
    pub fn fingers(&mut self, on: bool) { self.touch.on = on; if on { self.mouse = [-1.0; 2]; } }
    /// Two fingers on the window, and where they are. True when something is in both; else the first goes on alone.
    pub fn pinch(&mut self, a: [f32; 2], b: [f32; 2]) -> bool { let [a, b] = [a, b].map(|p| p.map(|v| self.from_window(v))); let took = self.face_pinch(a, b) || self.lay_pinch(a, b) || self.two_hands(a, b); if !took { self.goes(a); } took }
    /// The touch was taken away by the system: whatever it was doing did not happen.
    pub fn cancel(&mut self) {
        let Some(p) = self.press.take() else { return }; self.mouse = [-1.0; 2];
        match p.mode { Drag::Hand => self.let_go(), Drag::Browse => self.web_up(p.at, true, p.t), Drag::Thumb => self.thumb_down(), Drag::Pages => self.settle(p.grab.round(), 0.0), Drag::Back => self.leave_go(false), Drag::Sink => if let Some(s) = &mut self.touch.sink { s.to = 0.0; }, Drag::Scroll(Pane::Looks) => self.leaf_go(0.0), Drag::Scroll(_) => self.free(0.0), _ => {} }
    }
    /// Must whatever is drawn at the top of the window be light to be seen? (a phone's clock)
    pub fn top_is_dark(&self) -> bool { if let Some(light) = self.touch.light.top { return light; } /* (what is there has not come yet: what the place itself is written in) */ let i = self.touch.brow; i[0] * 0.3 + i[1] * 0.59 + i[2] * 0.11 > 0.5 || matches!(self.over, Some(over::Over::Story(_) | over::Over::Peek(_))) || self.under_sheet().is_some() }

    pub(super) fn slop(&self) -> f32 { if self.touch.on { SLOP } else { 7.0 } }
    /// What a finger means: the nearest thing to press, when it lies on nothing.
    pub(super) fn aim(&self, p: [f32; 2]) -> Act {
        let act = self.hit(p); let dull = |a: Act| matches!(a, Act::Nothing | Act::Panel | Act::Bar(_) | Act::Pane(_)); if !self.touch.on || !dull(act) { return act; }
        // the nearest one that shows, not the first that is found
        let near = |h: &Hit| { let q = [0, 1].map(|k| p[k].clamp(h.c[k] - (h.half[k] - 1.0).max(0.0), h.c[k] + (h.half[k] - 1.0).max(0.0))); ((q[0] - p[0]).hypot(q[1] - p[1]), q) };
        self.hits.iter().filter(|h| !dull(h.act) && h.act != Act::Shut).map(|h| (near(h), h.act)).filter(|((d, q), a)| *d <= 12.0 && self.hit(*q) == *a).min_by(|a, b| a.0.0.total_cmp(&b.0.0)).map_or(act, |x| x.1)
    }
    /// A finger down on something that glides only stops it.
    /// (Not on the bars: they stay where they are, and what is pressed there is meant.)
    pub(super) fn caught(&mut self, y: f32) -> bool { let roof = self.safe[0] + if self.wide() { 0.0 } else { bar::TOP }; let glides = y > roof && y < self.full - self.foot; let fast = glides && self.touch.on && self.fling.is_some_and(|f| f.1.abs() > 90.0); self.fling = None; if let Some(p) = &mut self.touch.pull { p.held = true; } fast }
    /// Is this being pressed now? Fingers have nothing that shows where they are until they press.
    pub(super) fn pressed(&self) -> bool { if self.touch.on { self.press.is_some_and(|p| !p.moved && p.mode == Drag::Tap && self.time - p.t > 0.05) } else { self.press.is_none() } }

    // ---- throwing and pulling
    /// How much further than it goes something is shown to be.
    pub(super) fn pulled(&self, k: Pane) -> f32 { self.touch.pull.filter(|p| p.k == k).map_or(0.0, |p| p.x) }
    fn room_for(&self, k: Pane) -> f32 { if k.across() { self.w } else { self.h } }
    /// A finger drags `k` by `d`.
    pub(super) fn tug(&mut self, k: Pane, d: [f32; 2]) {
        if !self.touch.on || matches!(k, Pane::Page | Pane::Looks) { self.slide(k, d); return; } let along = if k.across() { d[0] } else { d[1] }; let mut by = if k.hangs() { along } else { -along }; let room = self.room_for(k);
        if let Some(p) = self.touch.pull.filter(|p| p.k == k) { let raw = p.raw + by; if raw * p.raw > 0.0 { let x = rubber(raw, room); if k == Pane::Feed && x < -AGAIN[0] && p.x >= -AGAIN[0] && self.net.on() { self.asks.push(Ask::Tick); } self.touch.pull = Some(Pull { raw, x, held: true, ..p }); return; } self.touch.pull = None; by = raw; }
        let end = self.rolls.get(&k).map_or(0.0, |r| r[1]); let step = if k.hangs() { by } else { -by }; let left = self.slide(k, [step, step]);
        if left != 0.0 && (end > 0.0 || !k.across()) { self.touch.pull = Some(Pull { k, raw: left, x: rubber(left, room), v: 0.0, held: true, rests: 0.0 }); }
    }
    /// Lets go of what is being scrolled, at `v` points a second along it.
    pub(super) fn throw(&mut self, k: Pane, v: [f32; 2]) {
        if k == Pane::Looks { return self.leaf_go(v[0]); } let v = if k.across() { v[0] } else { v[1] }; if self.touch.pull.is_some() { return self.free(if k.hangs() { v } else { -v }); }
        if v.abs() > 60.0 { self.fling = Some((k, v)); }
    }
    fn free(&mut self, v: f32) {
        let Some(p) = self.touch.pull else { return }; let (room, a) = (self.room_for(p.k), p.raw.abs()); let mut p = Pull { v: v * 0.55 / (1.0 + a * 0.55 / room).powi(2), held: false, ..p };
        if p.k == Pane::Feed && p.x < -AGAIN[0] && self.net.on() { p.rests = -AGAIN[1]; p.v = 0.0; self.touch.again = Some(self.time); self.net_fresh(); } self.touch.pull = Some(p);
    }
    /// Moves on what was thrown or pulled. False when nothing was.
    pub(super) fn glide(&mut self, dt: f32) -> bool {
        let mut on = false;
        if let Some((k, v)) = self.fling {
            let slow = if self.touch.on { 2.0 } else { 3.2 }; let u = v * (-slow * dt).exp(); let by = (v - u) / slow; let left = self.slide(k, [by, by]); self.fling = (u.abs() > 12.0 && left == 0.0).then_some((k, u)); on = true;
            if left != 0.0 && self.touch.on && k != Pane::Page && self.rolls.get(&k).is_some_and(|r| r[1] > 0.0) { self.touch.pull = Some(Pull { k, raw: 0.0, x: 0.0, v: if k.hangs() { u } else { -u }, held: false, rests: 0.0 }); }
        }
        if let Some(since) = self.touch.again && self.time - since > 0.7 && !self.net_looking() { self.touch.again = None; if let Some(p) = &mut self.touch.pull { p.rests = 0.0; } }
        let room = self.touch.pull.map_or(1.0, |p| self.room_for(p.k));
        if let Some(p) = &mut self.touch.pull && !p.held {
            const B: f32 = 11.0; let (x, a) = (p.x - p.rests, (-B * dt).exp()); let c = p.v + B * x; p.x = (x + c * dt) * a + p.rests; p.v = (p.v - B * c * dt) * a; p.raw = drawn(p.x, room); on = true;
            if (p.x - p.rests).abs() < 0.3 && p.v.abs() < 6.0 { if p.rests == 0.0 { self.touch.pull = None; } else { p.x = p.rests; p.v = 0.0; } }
        }
        if let Some(s) = &mut self.touch.slide && !s.held { on = true; if !s.x.step(dt) { self.touch.slide = None; } }
        if let Some(s) = self.touch.sink && !matches!(self.press, Some(p) if p.mode == Drag::Sink) { let mut s = s; on = true; let there = !s.step(dt); let gone = s.to > 0.0 && s.x > s.to * 0.8; self.touch.sink = (!there && !gone).then_some(s); if gone { self.act(Act::Shut); } }
        on
    }
    /// Three dots where the feed was pulled away from the bar.
    pub(super) fn looking_again(&self, pen: &mut Pen) {
        let x = -self.pulled(Pane::Feed); if self.under != Place::Feed || x < 8.0 || self.cover.x < 1.0 || !self.net.on() { return; } let c = self.tone(); let t = (x / AGAIN[0]).min(1.0); let y = self.top + x / 2.0; let now = (self.time * 3.0) as usize % 3;
        for k in 0..3 { let dx = (k as f32 - 1.0) * 12.0 * t; let a = if self.touch.again.is_some() { if k == now { 1.0 } else { 0.35 } } else if t >= 1.0 { 1.0 } else { t * 0.5 }; pen.flat([self.w / 2.0 + dx - 3.5, y - 3.5, 7.0, 7.0], [c.ink[0], c.ink[1], c.ink[2], a], 3.5, 0, 0.0, None); }
    }

    // ---- from one screen to another
    /// Does a finger going `across` (or down) from here do more than scroll?
    pub(super) fn swept(&self, p: &Press, across: bool, d: [f32; 2]) -> Option<Drag> {
        if !self.touch.on || self.dress.to > 0.0 || matches!(p.act, Act::Grab(_)) { return None; }
        if let Some(o) = &self.over { return match o { over::Over::New => None, over::Over::Story(_) if across => Some(Drag::Hop), _ if across || d[1] < 0.0 => None, /* (a wheel that is at its first row has nothing further up: it stays, and so does what it is on) */ _ if matches!(self.pane(p.from, false), Some(Pane::Wheel(_))) => None, _ => self.pane(p.from, false).is_none_or(|k| !k.hangs() && self.rolled(k) <= 0.0).then_some(Drag::Sink) }; }
        (across && d[0] > 0.0 && self.can_back() && (p.from[0] < 24.0 || self.pane(p.from, true).is_none_or(|k| k == Pane::Looks && self.leaf_first()))).then_some(Drag::Back)
    }
    pub(super) fn sweep(&mut self, mode: Drag, d: [f32; 2]) {
        match mode {
            Drag::Sink => { let y = if d[1] > 0.0 { d[1] } else { 0.0 }; self.touch.sink = Some(Spring::at(y, 260.0)); }
            Drag::Back => { if self.touch.slide.as_ref().is_none_or(|s| !s.held) { if self.wide() { return; } let still = self.behind(); let turn = self.kit().turn; self.touch.slide = Some(Slide { still, over: false, x: Spring::at(0.0, 300.0), held: true, turn }); }
                let w = self.w; if let Some(s) = &mut self.touch.slide { s.x.set((d[0].max(0.0) / w).min(1.0)); } }
            _ => {}
        }
    }
    /// The finger that was sweeping lets go. `d`: how far it went, `v`: how fast it goes.
    pub(super) fn swept_to(&mut self, mode: Drag, d: [f32; 2], v: [f32; 2]) {
        match mode {
            Drag::Sink => { let h = self.top + self.h + self.foot; let go = d[1] + v[1] * 0.15 > 150.0; if let Some(s) = &mut self.touch.sink { s.to = if go { h } else { 0.0 }; s.v = v[1]; } if go { self.asks.push(Ask::Blur); } }
            Drag::Hop => if d[0].abs() > 40.0 { self.hop(if d[0] < 0.0 { 1 } else { -1 }); self.asks.push(Ask::Tick); },
            Drag::Back => { let go = d[0] + v[0] * 0.2 > self.w * 0.42; if self.wide() { if go { self.act(Act::Back); } } else { let w = self.w; if let Some(s) = &mut self.touch.slide { s.x.v = v[0] / w; } self.leave_go(go); } }
            _ => {}
        }
    }
    fn leave_go(&mut self, go: bool) {
        let Some(mut s) = self.touch.slide.take() else { return }; s.held = false;
        if go { let still = self.frame_as_it_is(); s.x.to = 1.0; let turn = self.kit().turn; self.act(Act::Back); self.cover.set(self.cover.to); self.out.set(self.out.to); self.touch.slide = Some(Slide { still, over: true, turn, ..s }); } else { s.x.to = 0.0; self.touch.slide = Some(s); }
    }
    /// Does it, and moves the screens the way it leads: into something from the right, out of it to the right.
    pub(super) fn step_into(&mut self, a: Act) {
        let moves = self.touch.on && !self.still && !self.wide() && (self.over.is_none() || matches!(a, Act::Card(_) | Act::Who(0) | Act::Set(_) | Act::Dress)) && !matches!(a, Act::Nothing | Act::Panel | Act::Bar(_) | Act::Pane(_) | Act::Type(_) | Act::Tab(_) | Act::Like(_) | Act::Pick(_) | Act::Call(_) | Act::Menu(..) | Act::React(..) | Act::Marked(..) | Act::Burst(..) | Act::Own(_) | Act::Mend(..) | Act::Paper(..) | Act::Fetch(..) | Act::Reply(..) | Act::NoReply | Act::Unsay(..) | Act::Again(..) | Act::Before(_) | Act::Answered(..) | Act::Latest(_) | Act::Alone(_) | Act::Leaf(_) | Act::Hand(_) | Act::Bare(_) | Act::Drop(_) | Act::Send | Act::Attach | Act::Quiet(_) | Act::Dressing(_) | Act::Mood(_)); if !moves { return self.act(a); }
        let was = (self.way(), self.trail.len(), self.deck[0]); let still = self.frame_as_it_is(); let turn = self.kit().turn; self.act(a);
        // a page one was already looking at stays where it is: it needs no other way in
        if (was.0, was.2) == (self.way(), self.deck[0]) || self.out.x != self.out.to || self.over.is_some() && a != Act::Back { return; }
        let back = self.trail.len() < was.1 || a == Act::Back; let mut x = Spring::at(if back { 0.0 } else { 1.0 }, 300.0); x.to = 1.0 - x.x; self.touch.slide = Some(Slide { still, over: back, x, held: false, turn });
    }
    #[cfg(test)] pub(super) fn slides(&self) -> Option<f32> { self.touch.slide.as_ref().map(|s| s.x.x) }
    /// The window with nothing moving across it, and without what lies over every screen (a talk's strip, somebody's words): that stays where it is.
    pub(super) fn frame_as_it_is(&mut self) -> Vec<Scene> { let (slide, sink) = (self.touch.slide.take(), self.touch.sink.take()); let was = std::mem::replace(&mut self.together.bare, true); let all = self.frame(); self.together.bare = was; self.touch.slide = slide; self.touch.sink = sink; all }
    /// Puts what is moving across the window where it is now.
    pub(super) fn slid(&mut self, mut all: Vec<Scene>) -> Vec<Scene> {
        let (px, turn) = (self.kit().px, self.kit().turn); let size = [self.w, self.full]; let whole = |v: f32| (v * px).round() / px;
        if let Some(s) = self.touch.sink && self.over.is_some() && let Some(mut last) = all.pop() {
            // the dusk behind a sheet stays, and thins out
            let y = whole(s.x); let mut up = last.items.split_off(self.touch.lifted.min(last.items.len())); if !matches!(self.over, Some(over::Over::Story(_))) && !up.is_empty() { let mut dusk = up.remove(0); dusk.quad.b[3] *= 1.0 - (y / size[1]).clamp(0.0, 1.0); last.items.push(dusk); }
            let lifted = Scene { film: last.film, at: [0.0, y], size, grade: last.grade, focus: 0.5, cut: None, items: up }; all.extend([last, lifted]); self.fields(|f| f.sink(y));
        }
        // letters drawn before the sheets were cleared are no longer where they were
        if self.touch.slide.as_ref().is_some_and(|s| s.turn != turn || self.touch.sink.is_some()) { self.touch.slide = None; }
        let Some(s) = &self.touch.slide else { return all }; let t = s.x.x.clamp(0.0, 1.0); let (over, under) = (whole(t * size[0]), whole((t - 1.0) * 0.3 * size[0])); let mine = if s.over { under } else { over };
        let still = aside(s.still.iter().map(|s| Scene { items: s.items.clone(), ..*s }).collect(), if s.over { over } else { under }, size); let live = aside(all, mine, size); let (below, above) = if s.over { (live, still) } else { (still, live) };
        self.fields(|f| f.x += mine);
        let shade = self.pen(|_, pen| { pen.flat([0.0, 0.0, over, size[1]], [0.0, 0.0, 0.0, 0.16 * (1.0 - t)], 0.0, 0, 0.0, None); pen.fade([over - 14.0, 0.0, 14.0, size[1]], [0.0; 3], [0.0, 0.16], [0.0, 1.0], [1.0, 0.0], 0.0); });
        let mut out = below; out.push(Scene { film: DARK, at: [0.0; 2], size, grade: [1.0, 1.0, 1.0, 0.0], focus: 0.5, cut: None, items: shade }); out.extend(above); out
    }
}
