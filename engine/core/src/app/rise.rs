//! An emoji that rises. Whoever presses one that somebody sent lets it go up through the talk, for everybody who has it open; pressing again and
//! again lets more of them go. Nothing of it is kept (shared/bursts.ts).
//! While something is on together there is a row of them to let go, and with the card photographs of real things as well: those are seen by everybody.
use super::{net::Want, suit::Suit, *};
use serde_json::json;

/// One on its way: from where, how far it leans to a side while it goes, how large, and how long it takes.
#[derive(Clone)]
pub(super) struct Up { to: To, e: String, from: Option<[f32; 2]>, x: f32, lean: f32, s: f32, born: f32, takes: f32 }
/// Those on their way; those that wait to be told to the others, with how many of each; and when that was last done.
#[derive(Default)]
pub(super) struct Rise { pub up: Vec<Up>, out: Vec<(To, String, u32)>, told: f32, n: u32, /// while one is held they pour
    poured: f32 }
/// What there is to let go of: emoji for everybody (shared/bursts.ts),
pub(super) const TOSS: [&str; 8] = ["🖤", "😭", "💀", "😂", "🔥", "❤️", "👏", "😮"];
/// and photographs: what the server calls it, the emoji for a Warren that does not have the photograph, the photograph, and its name.
pub(super) const REAL: [(&str, &str, &str, &str); 5] = [("rose", "🌹", "era/rose.png", "กุหลาบ"), ("moon", "🌕", "era/moon.png", "ดวงจันทร์"), ("cd", "💿", "era/cd.png", "แผ่นซีดี"), ("parfait", "🍨", "era/parfait.png", "พาร์เฟต์"), ("flip", "📱", "era/flip.png", "มือถือฝาพับ")];
/// The photograph the server speaks of, if we have it.
pub(super) fn real(name: &str) -> Option<&'static str> { REAL.iter().find(|r| r.0 == name).map(|r| r.2) }
fn tossed(k: usize) -> &'static str { TOSS.get(k).copied().unwrap_or_else(|| REAL[(k - TOSS.len()).min(REAL.len() - 1)].2) }
const CELL: f32 = 44.0;
/// So many at once in all; told no more often than this; and no more of one than this each time (shared/bursts.ts).
const MOST: usize = 70; const EVERY: f32 = 0.9; const MANY: u32 = 30;

impl App {
    /// You let one go. `from`: where it was pressed. (Calls and what is watched together may use this as well.)
    pub(super) fn burst(&mut self, to: To, e: &str, from: Option<[f32; 2]>) {
        self.lift_one(to, e, from, 0.0); self.asks.push(Ask::Tick); if !self.net.on() || matches!(to, To::Under(_)) { return; }
        match self.rise.out.iter_mut().find(|o| o.0 == to && o.1 == e) { Some(o) => o.2 += 1, None => self.rise.out.push((to, e.into(), 1)) }
    }
    /// Those of a message that is nothing but emoji: each of them once.
    pub(super) fn burst_said(&mut self, to: To, k: usize) {
        let Some(m) = self.house.talk(to).get(k) else { return }; let mut v: Vec<String> = vec![]; for e in crate::text::emoji_in(&m.text) { if !v.contains(&e) { v.push(e); } }
        let at = self.rows.iter().find(|r| r.0 == to && r.1 == k).map(|r| r.2); let many = v.len(); for (n, e) in v.into_iter().enumerate() { self.burst(to, &e, at.map(|r| [r[0] + r[2] * (n as f32 + 0.5) / many as f32, r[1] + r[3] / 2.0])); }
    }
    /// Somebody else let `n` of them go: they come over the time in which they were pressed, and not all at once.
    pub(super) fn burst_heard(&mut self, to: To, who: Option<usize>, e: &str, n: u32) {
        if !self.sees(to) || who.is_some_and(|i| self.house.rooms[i].bond == Bond::Blocked) || !REAL.iter().any(|r| r.2 == e) && crate::text::only_emoji(e) != Some(1) { return; }
        let n = n.clamp(1, MANY); let gap = (EVERY / n as f32).min(0.11); for k in 0..n { self.lift_one(to, e, None, k as f32 * gap); } self.asks.push(Ask::Tick);
    }
    fn lift_one(&mut self, to: To, e: &str, from: Option<[f32; 2]>, later: f32) {
        let r = &mut self.rise; r.n = r.n.wrapping_add(1); let d = |k| post::dice(r.n, k); let u = Up { to, e: e.into(), from, x: 0.15 + 0.7 * d(1), lean: (d(2) - 0.5) * 46.0, s: 30.0 * (0.85 + 0.5 * d(3)), born: self.time + later, takes: 2.2 + 1.1 * d(4) };
        if r.up.len() >= MOST { r.up.remove(0); } r.up.push(u);
    }
    /// Is any of them still on its way? And what was pressed is told, gathered.
    pub(super) fn rise_on(&mut self) -> bool {
        let held = if let Some(p) = self.press && let Act::Show(show::Do::Toss(k)) = p.act && !p.moved && self.time - p.t > 0.3 { if self.time - self.rise.poured > 0.09 { self.rise.poured = self.time; self.toss(k); } true } else { false };
        let now = self.time; self.rise.up.retain(|u| now < u.born + u.takes); if !self.rise.out.is_empty() && now - self.rise.told >= EVERY { self.rise.told = now;
            for (to, e, n) in std::mem::take(&mut self.rise.out) { if let Some(c) = self.chat_of(to) { self.call(Want::Quiet, "POST", &format!("/api/channels/{c}/burst"), Some(match REAL.iter().find(|r| r.2 == e) { Some(r) => json!({ "emoji": r.1, "photo": r.0, "n": n.min(MANY) }), None => json!({ "emoji": e, "n": n.min(MANY) }) })); } } }
        held || !self.rise.up.is_empty() || !self.rise.out.is_empty()
    }
    /// Over what was said, between the head and where one writes.
    pub(super) fn rising_in(&mut self, pen: &mut Pen, to: To, [x, y, w, h]: [f32; 4]) {
        if h < 60.0 { return; } let c = pen.clip; let clip = std::mem::replace(&mut pen.clip, [x.max(c[0]), y.max(c[1]), (x + w).min(c[2]), (y + h).min(c[3])]); let op = pen.op;
        let up: Vec<Up> = self.rise.up.iter().filter(|u| u.to == to && u.born <= self.time).cloned().collect(); for u in &up {
            let t = ((self.time - u.born) / u.takes).clamp(0.0, 1.0); let [fx, fy] = u.from.unwrap_or([x + w * u.x, y + h - 6.0]);
            // (whoever asked for less that moves sees it where it was let go)
            let (px, py) = if self.still { (fx, fy - 30.0) } else { let ease = 1.0 - (1.0 - t).powf(1.7); (fx + u.lean * (t * 5.2).sin() * t.min(0.6) * 1.6, fy - ease * (h * 0.72).min(460.0)) };
            let grow = (t / 0.09).min(1.0); let s = u.s * (0.4 + 0.6 * grow) * if t < 0.18 { 1.0 + 0.18 * (t / 0.18 * std::f32::consts::PI).sin() } else { 1.0 };
            pen.op = op * grow * ((1.0 - t) / 0.32).min(1.0); if !u.e.starts_with("era/") { pen.face(&u.e, [px - s / 2.0, py - s / 2.0], s); continue; }
            // (a thing one could hold is larger, and it turns as it goes)
            let turn = u.lean * 0.012 + if self.still { 0.0 } else { t * u.lean * 0.05 }; self.flies(pen, &u.e, [px, py], s * 1.7, turn);
        }
        pen.op = op; pen.clip = clip;
    }
    pub(super) fn flies(&mut self, pen: &mut Pen, e: &str, [x, y]: [f32; 2], z: f32, turn: f32) { let p = self.pic(e); let k = (pen.ratio)(p); let (w, h) = if k > 1.0 { (z, z / k) } else { (z * k, z) }; pen.art([x - w / 2.0, y - h / 2.0, w, h], p, None, 0.0, Fix::default(), None, Some([x, y, turn])); }

    // ---- the row of them, while something is on
    pub(super) fn toss_name(&self, k: usize) -> String { let t = self.tr("ปา"); match TOSS.get(k) { Some(e) => format!("{t} {e}"), None => format!("{t} {}", self.tr(REAL[(k - TOSS.len()).min(REAL.len() - 1)].3)) } }
    /// One goes up where one is. A photograph is seen by the others when whoever let it go has the card, and by oneself either way: it is there to be tried.
    pub(super) fn toss(&mut self, k: usize) {
        let Some(to) = self.show_to() else { return }; let e = tossed(k); if k < TOSS.len() || self.on_the_card() { return self.burst(to, e, None); }
        self.lift_one(to, e, None, 0.0); self.asks.push(Ask::Tick); self.tell("ตอนนี้เห็นคนเดียว มีบัตรสมาชิกแล้วเพื่อนเห็นด้วย");
    }
    /// All of them beside each other, or the photographs under the emoji where that is too much for one line. Gives back how high that is.
    pub(super) fn toss_strip(&mut self, pen: &mut Pen, s: Option<&Suit>, [x, y, w]: [f32; 3]) -> f32 {
        let all = TOSS.len() + REAL.len(); let one = w >= all as f32 * CELL + 28.0; let rows: &[(usize, usize)] = if one { &[(0, TOSS.len() + REAL.len())] } else { &[(0, TOSS.len()), (TOSS.len(), REAL.len())] };
        for (n, (from, many)) in rows.iter().enumerate() {
            let cell = CELL.min((w - 16.0) / *many as f32); let wide = cell * *many as f32 + 12.0; let l = (x + (w - wide) / 2.0).round(); let cy = y + n as f32 * CELL + CELL / 2.0; let r = [l, cy - 20.0, wide, 40.0]; self.slab(pen, s, r);
            for k in 0..*many { let k = from + k; let m = [l + 6.0 + cell * ((k - from) as f32 + 0.5), cy]; let q = [m[0] - cell / 2.0, cy - 20.0, cell, 40.0]; let act = Act::Show(show::Do::Toss(k)); let down = self.press.is_some_and(|p| p.act == act); let z = if down { 0.84 } else { 1.0 }; self.glow(pen, q, 12.0); if k < TOSS.len() { pen.face(TOSS[k], [m[0] - 13.0 * z, cy - 13.0 * z], 26.0 * z); } else { self.flies(pen, tossed(k), m, 31.0 * z, 0.0); } self.hot(pen, q, act); }
        }
        rows.len() as f32 * CELL + 8.0
    }
}
