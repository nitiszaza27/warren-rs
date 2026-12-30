//! What falls over a page when somebody comes by: roses, butterflies, rhinestones, as snow and hearts once fell over everybody's. Photographs of real things,
//! the ones there are as stickers. It is a shower, not weather: it begins when one arrives and is over after a quarter of a minute, so that one can read
//! what is there and nothing is painted for nothing. Whoever asked for less that moves sees none of it.
use super::{dress::Tray, *};
use warren_page::Op;

/// Over whose page it falls, what, and since when.
#[derive(Default)]
pub(super) struct Falls { over: Option<(usize, String)>, since: f32 }
/// So many of them, one after the other this far apart; the last is down after
const MANY: u32 = 22; const APART: f32 = 0.42; const LAST: f32 = MANY as f32 * APART + SLOW; const SLOW: f32 = 7.6; const FAST: f32 = 4.6;

impl App {
    /// Does anything still fall? Asked with every step of the clock; it begins where somebody arrives, and anew where something else is chosen.
    pub(super) fn falls_on(&mut self) -> bool {
        let now = if let Place::Page(i) = self.place && self.cover.x < 0.02 { self.house.rooms.get(i).and_then(|r| r.era.as_ref()).filter(|e| !e.fall.is_empty()).map(|e| (i, e.fall.clone())) } else { None };
        if now != self.falls.over { self.falls = Falls { over: now, since: self.time }; } !self.still && self.falls.over.is_some() && self.time - self.falls.since < LAST
    }
    pub(super) fn falling(&mut self, pen: &mut Pen, i: usize, [w, h]: [f32; 2]) {
        if self.still { return; } let Some((_, id)) = self.falls.over.clone().filter(|o| o.0 == i) else { return }; let t = self.time - self.falls.since; if t > LAST { return; } let Some(s) = warren_page::sticker(&id).filter(|s| s.falls()) else { return }; let p = self.pic(s.art); let k = s.w / s.h; /* (a photograph of few pixels falls as small as it is) */ let size = (w * 0.05).clamp(26.0, 46.0).min(s.w.max(s.h));
        for n in 0..MANY {
            let d = |k| post::dice(n + 7, k); let t = t - n as f32 * APART; let long = FAST + (SLOW - FAST) * d(1); if t < 0.0 || t > long { continue; }
            // (what is nearer is larger and comes down sooner)
            let z = size * (0.62 + 0.76 * (1.0 - (long - FAST) / (SLOW - FAST))); let (tw, th) = if k > 1.0 { (z, z / k) } else { (z * k, z) };
            let y = -z + (h + z * 2.0) * t / long; /* (and a bubble goes up) */ let y = if matches!(s.id, "bubble" | "globe" | "reef") { h - y } else { y }; let x = w * (0.04 + 0.92 * d(2)) + (t * (0.7 + d(3) * 0.6) + d(4) * 6.0).sin() * (18.0 + 30.0 * d(5)); let turn = (d(6) - 0.5) * 2.0 + t * (d(7) - 0.5) * 1.5;
            pen.art([x - tw / 2.0, y - th / 2.0, tw, th], p, None, 0.0, Fix::default(), None, Some([x, y, turn]));
        }
    }
    /// One of the stickers falls over the page, or no more: the one that does already.
    pub(super) fn let_rain(&mut self, k: usize) {
        let Some(s) = warren_page::stickers().get(k) else { return }; let of = (self.my_page().fall != s.id).then(|| s.id.to_string()); if self.does_to_page(vec![Op::Fall { of }]).is_some() { self.web.dress.tray = Tray::Stickers; } self.falls = Falls::default(); self.asks.push(Ask::Tick);
    }
}
