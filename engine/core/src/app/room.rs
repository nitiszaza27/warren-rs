//! A room as it was before the eras, for people who have not chosen one: footage, and things pinned over it. It is shown as it
//! was left; dressing begins with choosing a year (dress.rs).
use super::*;
use crate::board;

impl App {
    pub(super) fn room(&mut self, pen: &mut Pen, i: usize) {
        let (w, h) = (self.w, self.view()[1]); if self.world(i) == PLAIN { pen.flat([0.0, 0.0, w, h], [0.055, 0.055, 0.067, 1.0], 0.0, 0, 0.0, None); } else { pen.room(w, h); pen.veil(0.0, h - 200.0, w, 200.0, 0.4, 1.3); } let things = self.house.rooms[i].page.things.clone(); let sheet = self.sheet(); let sheet = self.sheet_clear(pen, i, &things, sheet);
        for t in &things { let s = self.here(t); self.thing(pen, i, t, s, sheet); }
        self.albums_along(pen, i);
    }
    /// The picture on somebody's door: their page, as it opens.
    pub(super) fn door(&mut self, i: usize) -> Scene {
        if self.worn(i).is_some() { return self.era_door(i, 0.0); }
        let things = self.house.rooms[i].page.things.clone(); let (w, h) = (640.0, 400.0); let k = h / 700.0 * 1.08;
        let px = std::mem::replace(&mut self.kit().px, 1.5); // the size a door is painted at
        let wide = std::mem::replace(&mut self.w, 1440.0);
        let items = self.pen(|a, pen| { if a.world(i) == PLAIN { pen.flat([0.0, 0.0, w, h], [0.055, 0.055, 0.067, 1.0], 0.0, 0, 0.0, None); } else { pen.room(w, h); } for t in &things { let s = a.here(t); a.thing(pen, i, t, s, ((w - 810.0 * k) / 2.0, (h - 700.0 * k) / 2.0, k)); } });
        self.w = wide; self.kit().px = px; self.scene(i, [0.0, 0.0], [w, h], None, items)
    }
    /// Hands on your page, or off it again.
    pub(super) fn tinker(&mut self, a: Act) {
        self.web.rev += 1; // (an empty place asks for something only while you dress)
        if a == Act::Dress {
            self.house.offered = true; self.kept.way = None; // (the years are in front of them now)
            (self.over, self.pop, self.menu) = (None, None, None); self.pick_shut(); self.unmend(); let here = self.place == Place::Page(0); if !here { self.show(Place::Page(0)); self.cover.set(0.0); } self.dress.to = 1.0; self.rolls.retain(|k, _| !matches!(k, Pane::Kit(_))); if !here { self.dress.set(1.0); /* it comes the way it is going to be */ } self.web.edit = None; self.try_it(); let new = self.house.rooms[0].era.as_ref().is_none_or(|e| e.starter || board::of(&e.id).is_none()); self.web.dress.begin(self.time, if new { dress::Tray::Years } else { dress::Tray::None }); if self.web.keep.unknown() { self.page_now(); } self.hand_back();
        } else { self.hands_off(true); }
    }
    /// Dressing is over. `show`: that is how the page is from now on; else what was tried waits, and nobody sees it.
    pub(super) fn hands_off(&mut self, show: bool) {
        self.web.rev += 1; self.finish(); self.settle_hand(); if show { self.page_done(); } else { self.put_page_by(); } self.dress.to = 0.0; self.web.dress.begin(self.time, dress::Tray::None); self.asks.extend([Ask::Blur, Ask::Save]);
        // (the sample's own page, looked at and left as it was: then that is how they want it)
        if !self.net.on() && let Some(e) = &mut self.house.rooms[0].era { e.starter = false; } self.keep_now();
    }
    pub(super) fn changed(&mut self) { self.stale[0] = true; self.web.tried.clear(); self.web.rev += 1; self.asks.push(Ask::Save); }
    fn here(&self, t: &Thing) -> Spot { if self.wide() { t.wide.unwrap_or(Spot { x: t.tall.x + 210.0, ..t.tall }) } else { t.tall } }

    // ---- layout: (x, y, scale) of the sheet a room's things are pinned to
    /// The sheet with all of what is on it in what the app leaves of the window (clear.rs): moved as far as it has to be, and smaller only where there is no room.
    fn sheet_clear(&mut self, pen: &mut Pen, i: usize, things: &[Thing], (x, y, k): (f32, f32, f32)) -> (f32, f32, f32) {
        let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN]; for t in things { let s = self.here(t); let (c, h) = self.rehearse(pen, |a, pen| a.thing(pen, i, t, s, (x, y, k))); let h = warren_page::settle::reach(h[0] * 2.0, h[1] * 2.0, s.r); b = [b[0].min(c[0] - h[0]), b[1].min(c[1] - h[1]), b[2].max(c[0] + h[0]), b[3].max(c[1] + h[1])]; }
        if b[0] > b[2] { return (x, y, k); } let c = self.clear(); let c = clear::Clear { foot: c.foot - self.albums_low(i), ..c }; let small = ((c.right - 16.0) / (b[2] - b[0])).min((c.foot - c.top) / (b[3] - b[1])).min(1.0); let (w, h) = ((b[2] - b[0]) * small, (b[3] - b[1]) * small);
        // (what hangs over the side of the window on purpose may go on doing so, where nothing else is there)
        let left = if c.right >= self.w && small >= 1.0 { b[0] } else { (b[0] + (b[2] - b[0] - w) / 2.0).clamp(8.0, (c.right - 8.0 - w).max(8.0)) }; let top = (b[1] + (b[3] - b[1] - h) / 2.0).clamp(c.top, (c.foot - h).max(c.top)); (left - (b[0] - x) * small, top - (b[1] - y) * small, k * small)
    }
    fn sheet(&self) -> (f32, f32, f32) {
        if self.wide() { let s = (self.w / 810.0).min((self.view()[1] - 40.0) / 700.0).max(0.1); ((self.w - 810.0 * s) / 2.0, (self.view()[1] - 700.0 * s) / 2.0, s) } else { let s = self.w / 390.0; (0.0, ((self.view()[1] - 844.0 * s) / 2.0).clamp(-40.0, 60.0), s) }
    }
    /// One thing, where its spot says. Gives back its middle and half its size on the window.
    fn thing(&mut self, pen: &mut Pen, room: usize, t: &Thing, s: Spot, (ox, oy, k): (f32, f32, f32)) -> ([f32; 2], [f32; 2]) {
        let c = [ox + s.x * k, oy + s.y * k];
        let w = s.w * k;
        let water = WORLDS[self.world(room)].water;
        let half = match &t.what {
            What::Word { text, font, of, colour } => { 
                let base = bake(s.w * k);
                let op = pen.op; let empty = text.trim().is_empty(); if empty { pen.op *= 0.4; }
                let half = if let Some(o) = self.house.rooms[room].page.old.filter(|_| !empty) { plainly(pen, c, w, s.r, text, font, o.ink) } else { pen.word(c, w, base, s.r, Some(if empty { "พิมพ์" } else { text }), font, *of, *colour) };
                pen.op = op; half
            }
            What::Photo { key, of } => { let p = self.pic(key); match of {
                Stuff::Glass => { let half = [w / 2.0, w * 0.53]; pen.pic(c, half, s.r, w * 0.115, p, 1.8, 1.0, 1.0); half }
                Stuff::Round => { let half = [w / 2.0; 2]; pen.pic(c, half, s.r, w, p, 2.2, 1.0, 1.0); half }
                of => { let half = [w / 2.0, w * 0.61]; pen.print(c, half, s.r, p, *of); half }
            } }
            What::Note { title, text, of } => {
                let z = (w / 310.0).clamp(0.62, 1.5);
                let look = Look { size: 14.5 * z, max: w - 36.0 * z, side: Side::Centre, ..Look::default() };
                let head = Look { size: 17.0 * z, bold: true, ..look };
                let th = if title.is_empty() { 0.0 } else { pen.kit.ty.measure(title, None, head).1 + 3.0 * z };
                let bh = if text.is_empty() { 0.0 } else { pen.kit.ty.measure(text, None, look).1 };
                let half = [w / 2.0, (th + bh) / 2.0 + 17.0 * z];
                let (tint, dark, frost, ink) = match of { Stuff::Smoke => ([0.03; 3], 0.6, 5.0, WHITE), Stuff::Milk => ([1.0; 3], 0.62, 4.6, BLACK), _ => ([0.04, 0.04, 0.06], 0.3, 2.6, WHITE) };
                pen.slab(c, half, 0.0, Glass { r: 28.0 * z, frost, rim: 18.0, water, tint, dark, shadow: 1.0 });
                pen.text(c[0], c[1] - half[1] + 16.0 * z, title, None, head, ink, 1.0);
                pen.text(c[0], c[1] - half[1] + 16.0 * z + th, text, None, look, ink, 0.92);
                half
            }
            What::Song { title, by, key } => {
                let z = (w / 350.0).clamp(0.6, 1.3); let half = [w / 2.0, 31.0 * z]; let (x, y) = (c[0] - half[0], c[1] - half[1]);
                pen.slab(c, half, 0.0, Glass { r: 20.0 * z, frost: 2.6, rim: 12.0, water, dark: 0.28, ..Glass::default() });
                let p = self.pic(key); pen.pic([x + 31.0 * z, c[1]], [23.0 * z; 2], 0.0, 13.0 * z, p, 0.7, 1.0, 0.0);
                pen.text(x + 66.0 * z, y + 11.0 * z, title, None, Look { size: 14.5 * z, bold: true, ..Look::default() }, WHITE, 1.0);
                pen.text(x + 66.0 * z, y + 33.0 * z, by, None, Look { size: 12.0 * z, ..Look::default() }, WHITE, 0.75);
                half
            }
        };
        (c, half)
    }
}

/// A name in letters of one colour, as wide as its place, and no higher than a short one may be.
fn plainly(pen: &mut Pen, c: [f32; 2], w: f32, rot: f32, t: &str, face: &str, ink: [f32; 3]) -> [f32; 2] {
    let at = |size: f32| Look { size, ..Look::default() }; let wide = pen.kit.ty.measure(t, Some(face), at(100.0)).0.max(1.0); let size = (w / wide * 100.0).min(w * 0.42).round(); let [tw, th] = pen.kit.ty.measure(t, Some(face), at(size)).into();
    let (x, y) = (c[0] - tw / 2.0, c[1] + size * 0.35); let turn = (rot != 0.0).then_some([c[0], c[1], rot]);
    for (d, a) in [(size * 0.012 + 1.0, 0.5), (size * 0.035 + 2.0, 0.28)] { pen.line(x, y + d, t, face, at(size), [0.0, 0.0, 0.0, a], [0.0; 2], None, turn); }
    pen.line(x, y, t, face, at(size), [ink[0], ink[1], ink[2], 1.0], [0.0; 2], None, turn); [tw / 2.0, th.min(size * 1.3) / 2.0]
}
