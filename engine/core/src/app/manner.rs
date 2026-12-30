//! How this machine shows Warren to whoever sits at it: the language, light or dark, less that moves, and how large everything is. All of it is kept
//! with the house and stays when somebody signs in or out: it is about the eyes, not about the account. What nobody chose is as the machine has it.
//! Larger is all of it, not only the letters: the window is laid out as a smaller one and painted larger, so everything that fits a small phone fits.
use super::*;

/// (0: nobody chose)
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, serde::Deserialize)]
pub struct Manner { /// 1 Thai, 2 English
    #[serde(default)] pub lang: u8, /// 1 light, 2 dark
    #[serde(default)] pub dark: u8, /// less that moves, whatever the machine says
    #[serde(default)] pub still: bool, /// 1 larger, 2 very large
    #[serde(default)] pub large: u8 }
/// What one thing is set to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Set { Lang(u8), Dark(u8), Still(bool), Large(u8) }
/// How much larger that is. On the narrowest phone there is (320) nothing would fit any more: there it is less.
const LARGE: [f32; 3] = [1.0, 1.13, 1.27];
const LEAST: f32 = 316.0;

/// The machine's own way, and the window as it is.
#[derive(Clone, Copy, Default)]
pub(super) struct Given { thai: bool, dark: bool, still: bool, win: [f32; 2], px: f32, safe: [f32; 2], keys: f32 }

impl App {
    /// How much larger everything is painted than it is laid out.
    pub fn enlarged(&self) -> f32 { let k = LARGE[self.house.manner.large.min(2) as usize]; if self.given.win[0] > 0.0 { k.min((self.given.win[0] / LEAST).max(1.0)) } else { k } }
    /// The window as it is painted: how large it is laid out, and how many dots a point of that is.
    pub fn laid_out(&self, win: [f32; 2], px: f32) -> ([f32; 2], f32) { let k = self.enlarged(); (win.map(|v| v / k), px * k) }
    fn suits(&mut self) {
        let (m, g) = (self.house.manner, self.given); let lang = if m.lang == 1 || m.lang == 0 && g.thai { crate::say::Lang::Thai } else { crate::say::Lang::English }; let dark = if m.dark == 0 { g.dark } else { m.dark == 2 };
        self.still = g.still || m.still; if (lang, dark) != (self.lang, self.dark) { let talks = lang != self.lang; (self.lang, self.dark) = (lang, dark); self.web.rev += 1; if talks { self.net_phone(); } }
    }
    /// How the machine is set.
    pub fn manner(&mut self, lang: &str, dark: bool) { (self.given.thai, self.given.dark) = (lang.starts_with("th"), dark); self.suits(); }
    /// Whoever uses this machine asked it for less that moves: what only decorates stands still.
    pub fn still(&mut self, on: bool) { self.given.still = on; self.suits(); }
    pub fn resize(&mut self, w: f32, h: f32, px: f32, safe: [f32; 2]) { (self.given.win, self.given.px, self.given.safe) = ([w, h], px, safe); self.fit_window(); }
    pub fn keyboard(&mut self, h: f32) { self.given.keys = h; self.keys = h / self.enlarged(); }
    fn fit_window(&mut self) {
        let g = self.given; let k = self.enlarged(); let ([w, h], px) = self.laid_out(g.win, g.px); let safe = g.safe.map(|v| v / k); self.keys = g.keys / k; let kit = self.kit(); if kit.px != px { kit.px = px; kit.clear(); self.web.forget(); }
        let was = self.wide(); (self.w, self.full, self.safe) = (w.max(200.0), h.max(200.0), safe); self.together.roof = safe[0]; self.safe[0] += self.strip_high(); self.mend_ways(was); self.measure_up();
    }
    /// Somebody chose.
    pub(super) fn suit_me(&mut self, s: Set) {
        let m = &mut self.house.manner; let was = *m; match s { Set::Lang(k) => m.lang = k, Set::Dark(k) => m.dark = k, Set::Still(on) => m.still = on, Set::Large(k) => m.large = k.min(2) }
        if *m == was { return; } if m.large != was.large && self.given.win[0] > 0.0 { self.fit_window(); } self.suits(); if self.house.manner.lang != was.lang { self.asks.push(Ask::Lang { lang: ["", "th", "en"][self.house.manner.lang.min(2) as usize].into() }); } self.asks.extend([Ask::Save, Ask::Tick]);
    }
    pub(super) fn is_suited(&self, s: Set) -> bool { let m = self.house.manner; match s { Set::Lang(k) => m.lang == k, Set::Dark(k) => m.dark == k, Set::Still(to) => !to, Set::Large(k) => m.large == k } }
    /// The house is another one now: this is still the same machine.
    pub(super) fn same_eyes(&mut self, was: Manner) { self.house.manner = was; }

    // ---- where things are, for the shell: in points of the window, however large everything is
    pub(super) fn in_window(&self, p: f32) -> f32 { p * self.enlarged() }
    pub(super) fn from_window(&self, p: f32) -> f32 { p / self.enlarged() }
    /// The field that is written in, where it stands on the window.
    pub fn field(&self) -> Option<Field> {
        let mut f = self.field.clone()?; let k = self.enlarged(); if k != 1.0 { for v in [&mut f.x, &mut f.y, &mut f.w, &mut f.h, &mut f.size] { *v *= k; } f.band = f.band.map(|v| v * k); } Some(f)
    }
}
