//! The window's own three buttons, where the system leaves drawing them to the app: Windows. They look and answer the way
//! Windows' do; what pressing one does is the shell's (it is asked by the system, which wants to lay its own menu over the middle one).
use super::*;

/// How wide each is, as Windows has them.
pub const EACH: f32 = 46.0;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Knob { Low, Full, Shut }
/// Which of them the mouse is on, whether it is held down there, whether the window fills the screen now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Caption { pub over: Option<Knob>, pub held: bool, pub full: bool }

impl App {
    /// The app draws the buttons of its window, and keeps out of their corner.
    pub fn caption(&mut self, c: Caption) { self.knobs = Some(c); self.corner = [10.0, EACH * 3.0]; }
    /// How far down the top edge belongs to somebody else: a phone's clock and camera, or the buttons of a window whose bar the app draws.
    /// What is laid over everything lies over the bar as well: for that, this is `safe`, and nothing to press goes above it.
    pub(super) fn roof(&self) -> f32 { self.safe[0].max(if self.knobs.is_some() { bar::TOP } else { 0.0 }) }
    /// Which of them is here.
    pub fn caption_at(&self, x: f32, y: f32) -> Option<Knob> { let [x, y] = [x, y].map(|v| self.from_window(v)); self.knobs?; if !(0.0..bar::TOP).contains(&y) || x >= self.w { return None; } match ((self.w - x) / EACH) as i32 { 0 => Some(Knob::Shut), 1 => Some(Knob::Full), 2 => Some(Knob::Low), _ => None } }
    /// Drawn last: a window can be closed whatever lies over the rest.
    pub(super) fn caption_draw(&mut self, pen: &mut Pen) {
        let Some(k) = self.knobs else { return }; let px = pen.kit.px; let at = |v: f32| (v * px).round() / px; let thin = (px.round() / px).max(1.0 / px); let tone = self.tone();
        // under something dark that was opened over everything, they are light
        let dim = match self.over { _ if self.under_sheet().is_some() => 1.0, Some(over::Over::Story(_) | over::Over::Peek(_)) => self.lift.x.clamp(0.0, 1.0), Some(over::Over::New) | None => 0.0, _ => self.lift.x.clamp(0.0, 1.0) * 0.55 }; let ink = if dim > 0.4 { WHITE } else { tone.ink };
        for (i, b) in [Knob::Low, Knob::Full, Knob::Shut].into_iter().enumerate() {
            let x = self.w - EACH * (3 - i) as f32; let on = k.over == Some(b); let red = b == Knob::Shut && on; let (cx, cy) = (at(x + EACH / 2.0), at(bar::TOP / 2.0));
            if red { pen.flat([x, 0.0, EACH, bar::TOP], [0.769, 0.169, 0.110, if k.held { 0.9 } else { 1.0 }], 0.0, 0, 0.0, None); } else if on { pen.flat([x, 0.0, EACH, bar::TOP], [ink[0], ink[1], ink[2], if k.held { 0.06 } else { 0.1 }], 0.0, 0, 0.0, None); }
            let i = if red { WHITE } else { ink }; let c = [i[0], i[1], i[2], if self.front || on { 0.9 } else { 0.4 }];
            match b {
                Knob::Low => pen.flat([cx - 5.0, cy, 10.0, thin], c, 0.0, 0, 0.0, None),
                Knob::Full if k.full => { let (s, d) = (8.0, 2.0); pen.flat([cx - 5.0, cy - 5.0 + d, s, s], c, 1.5, 0, thin, None); pen.flat([cx - 5.0 + d + 0.5, cy - 5.0, s - 1.5, thin], c, 0.0, 0, 0.0, None); pen.flat([cx + 5.0 - thin, cy - 5.0 + 0.5, thin, s - 1.5], c, 0.0, 0, 0.0, None); }
                Knob::Full => pen.flat([cx - 5.0, cy - 5.0, 10.0, 10.0], c, 1.5, 0, thin, None),
                Knob::Shut => for r in [1.0, -1.0] { pen.flat([cx - 6.9, cy - thin * 0.55, 13.8, thin * 1.1], c, 0.0, 0, 0.0, Some([cx, cy, r * std::f32::consts::FRAC_PI_4])); },
            }
        }
        self.mark(true, [self.w - EACH * 1.5, bar::TOP / 2.0], [EACH * 1.5, bar::TOP / 2.0], 0.0, Act::Panel);
    }
}
