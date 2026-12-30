//! A face, yours, a group's or a crew's: which piece of the photo it is. It is chosen before the photo is used, by moving the photo itself, as with one
//! that hangs on a page (dress/theirs.rs). Yours is round in some places and square in others, so one square is chosen and the round one is seen in it; a
//! group's is round everywhere, a crew's square. What goes to the server is that piece and nothing beside it: everybody, everywhere, sees the same face.
//! No face moves anywhere in the app (`net::media`), so of a GIF its first picture is cut like a photo, and that is said. What goes round it is the year's.
use super::{account::{Desk, Do}, bar::solid, over::Over, *};
use warren_page::{CLOSER, Fit};

/// Whose face it is to be: a group and a crew by their number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Whose { Mine, Group(usize), Crew(usize) }
/// A photo that is to be a face, and what of it.
#[derive(Clone, Debug)]
pub(super) struct Piece { key: String, whose: Whose, fit: Fit, /// how large the square is on the window, where the line for coming closer lies, and two fingers where they were last
    side: f32, line: [f32; 2], two: Option<([f32; 2], f32)> }

#[cfg(test)] impl Piece { pub(super) fn cut(&self, have: f32) -> [f32; 4] { self.fit.piece(have, 1.0) } }
/// The piece after the photo went `by` (in times the place it is seen in) and came `k` times closer. The middle of what is seen stays where it is meanwhile.
pub(super) fn moved(was: &Fit, have: f32, want: f32, by: [f32; 2], k: f32) -> Fit {
    let a = was.piece(have, want); let near = (was.s * k).clamp(1.0, CLOSER); let b = Fit { s: near, ..was.clone() }.piece(have, want);
    let go = |n: usize| { let c = a[n] + a[n + 2] / 2.0 - by[n] * a[n + 2]; let free = 1.0 - b[n + 2]; if free < 0.001 { if n == 0 { 0.5 } else { 0.0 } } else { ((c - b[n + 2] / 2.0) / free).clamp(0.0, 1.0) } };
    Fit { x: go(0), y: go(1), s: near, ..was.clone() }
}

impl App {
    /// The picture the shell is about to bring moves (a GIF). It brings its first picture for it, as for any other.
    pub fn photo_moves(&mut self, key: &str) { self.mine.moves.insert(super::clip::place(key).into()); }
    fn does_move(&self, key: &str) -> bool { self.mine.moves.contains(super::clip::place(key)) }
    /// A picture was chosen while your name and face were open: now which piece of it.
    pub(super) fn new_face(&mut self, key: &str) {
        if !self.net.on() { self.house.rooms[0].face = key.into(); self.mine.face = Some(key.into()); self.stale[0] = true; self.asks.push(Ask::Save); return; }
        self.lay_face(key, Whose::Mine);
    }
    /// The same for a group or a crew. A crew's is chosen on a page, so the sheet comes over it by itself.
    pub(super) fn lay_face(&mut self, key: &str, whose: Whose) {
        if matches!(whose, Whose::Crew(_)) { self.act(Act::Desk(Do::Open(Desk::Piece))); }
        self.mine.piece = Some(Piece { key: key.into(), whose, fit: Fit::default(), side: 1.0, line: [0.0, 1.0], two: None }); self.asks.push(Ask::Tick);
    }
    /// It is used, or this piece of it. Nothing is drawn anew where nothing is cut off, but for one that moves: that would go up with all its pictures, and nobody sees more than the first.
    fn cut_of(&self, key: &str, c: [f32; 4]) -> Option<[f32; 4]> { Some(c).filter(|c| c[2] < 0.999 || c[3] < 0.999 || self.does_move(key)) }
    pub(super) fn face_up(&mut self, key: &str, c: [f32; 4]) { self.mine.face = Some(key.into()); self.mine.busy = true; let cut = self.cut_of(key, c); self.put_piece(net::Want::Desk(account::Letter::FaceUp), "avatar", key, cut); }
    pub(super) fn use_piece(&mut self) {
        let Some(p) = self.mine.piece.take() else { return }; let have = self.shape_of(&p.key); let c = p.fit.piece(have, 1.0); let cut = self.cut_of(&p.key, c); self.asks.push(Ask::Tick);
        match p.whose { Whose::Mine => self.face_up(&p.key, c), Whose::Group(g) => self.crowd_face(g, Some((&p.key, cut))), Whose::Crew(k) => { self.act(Act::Shut); self.crew_face(k, &p.key, cut); } }
    }
    /// How much wider than high a photo is, as far as it is known.
    fn shape_of(&mut self, key: &str) -> f32 { let p = self.pic(key); self.ratios.get(&p).copied().or_else(|| key.split_once('#').and_then(|k| k.1.parse().ok())).filter(|r: &f32| r.is_finite() && *r > 0.0).unwrap_or(1.0) }
    pub(super) fn has_piece(&self) -> bool { self.mine.piece.is_some() && matches!(self.over, Some(Over::Desk(Desk::Me | Desk::Faces | Desk::Called(_) | Desk::Piece))) }

    // ---- the hand
    /// Is this something that goes with a finger?
    pub(super) fn face_held(&mut self, act: Act, at: [f32; 2]) -> bool { if let Some(p) = &mut self.mine.piece { p.two = None; } match act { Act::Desk(Do::Lay) => self.has_piece(), Act::Desk(Do::Near) if self.has_piece() => { self.face_to(act, at, [0.0; 2]); true } _ => false } }
    pub(super) fn face_to(&mut self, act: Act, at: [f32; 2], step: [f32; 2]) {
        let Some(p) = &self.mine.piece else { return }; let (by, k) = if act == Act::Desk(Do::Near) { ([0.0; 2], (1.0 + ((at[0] - p.line[0]) / p.line[1].max(1.0)).clamp(0.0, 1.0) * (CLOSER - 1.0)) / p.fit.s.max(0.01)) } else { (step.map(|v| v / p.side), 1.0) }; self.face_goes(by, k);
    }
    fn face_goes(&mut self, by: [f32; 2], k: f32) { let Some(p) = self.mine.piece.clone() else { return }; let have = self.shape_of(&p.key); if let Some(o) = &mut self.mine.piece { o.fit = moved(&p.fit, have, 1.0, by, k); } self.asks.push(Ask::Tick); }
    /// Two fingers on a trackpad spread, `k` times further each time: the photo that is being laid comes closer, here or on a page. False: there is none.
    pub fn closer(&mut self, k: f32) -> bool { let k = if k.is_finite() { k.clamp(0.5, 2.0) } else { 1.0 }; if self.has_piece() { self.face_goes([0.0; 2], k); true } else if self.lays_photo() { self.lay_photo([0.0; 2], k); true } else { false } }
    /// A wheel over it, as everywhere one looks closer with a wheel: up is nearer. What glides on after the fingers let go is nothing.
    pub(super) fn face_wheel(&mut self, at: [f32; 2], dy: f32, phase: u32) -> bool { if !self.has_piece() || !matches!(self.hit(at), Act::Desk(Do::Lay | Do::Near)) { return false; } if phase < 2 { self.closer((dy * 0.0025).exp()); } true }
    /// Two fingers on it: nearer, and along with them.
    pub(super) fn face_pinch(&mut self, a: [f32; 2], b: [f32; 2]) -> bool {
        if !self.has_piece() { return false; } let Some(p) = self.mine.piece.clone() else { return false }; let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]; let far = (a[0] - b[0]).hypot(a[1] - b[1]).max(1.0);
        let have = self.shape_of(&p.key); let fit = p.two.map(|(m, f)| moved(&p.fit, have, 1.0, [(mid[0] - m[0]) / p.side, (mid[1] - m[1]) / p.side], far / f)); if let Some(o) = &mut self.mine.piece { o.two = Some((mid, far)); if let Some(f) = fit { o.fit = f; } }
        if let Some(p) = &mut self.press { (p.at, p.moved, p.mode) = (a, true, Drag::Face); } true
    }

    // ---- painted
    /// How close a photo is, on a line: far at its left, `CLOSER` at its right.
    pub(super) fn near_line(&mut self, pen: &mut Pen, on: bool, b: [f32; 4], near: f32, act: Act) {
        let c = self.tone(); pen.icon([b[0] - 22.0, b[1] + 2.0], icons::IMAGE, 15.0, c.soft, 1.0); pen.icon([b[0] + b[2] + 23.0, b[1] + 2.0], icons::IMAGE, 23.0, c.soft, 1.0); pen.flat(b, c.line, 2.0, 0, 0.0, None); let at = b[0] + (near - 1.0) / (CLOSER - 1.0) * b[2]; pen.flat([b[0], b[1], at - b[0], b[3]], solid(c.ink), 2.0, 0, 0.0, None);
        let z = 12.0; pen.flat([at - z - 1.0, b[1] + 2.0 - z, z * 2.0 + 2.0, z * 2.0 + 2.0], [0.0, 0.0, 0.0, 0.3], z + 1.0, 0, 0.0, None); pen.flat([at - z, b[1] + 2.0 - z, z * 2.0, z * 2.0], [1.0; 4], z, 0, 0.0, None); if on { self.hot(pen, [b[0] - 14.0, b[1] - 20.0, b[2] + 28.0, 46.0], act); }
    }
    pub(super) fn piece_sheet(&mut self, pen: &mut Pen, all: [f32; 4]) {
        let Some(p) = self.mine.piece.clone() else { return }; let c = self.tone(); let z = (380f32.min(all[2] - 20.0) - 48.0).min(all[3] - 316.0).clamp(150.0, 300.0).round(); let title = self.tr("จัดรูป"); let (round, square) = (!matches!(p.whose, Whose::Crew(_)), !matches!(p.whose, Whose::Group(_)));
        let [x, y, w, h] = self.sheet_of(pen, all, 380.0, 90.0 + z + 172.0); self.top_of(pen, [x, y, w, h], title); let t = self.tr(if self.does_move(&p.key) { "รูปโปรไฟล์อยู่นิ่ง จึงใช้ภาพแรกของ GIF" } else { "ลากรูปให้เข้าที่" }); let look = Look { size: 13.5, ..Look::default() }; let t = self.fit(pen, t, look, w - 48.0); pen.text(x + 24.0, y + 56.0, &t, None, look, c.soft, 1.0);
        let have = self.shape_of(&p.key); let uv = Some(p.fit.piece(have, 1.0)); let pic = self.pic(&p.key); let at = [(x + (w - z) / 2.0).round(), y + 86.0, z, z]; pen.flat(at, c.lift, 14.0, 0, 0.0, None); pen.art(at, pic, uv, 14.0, Fix::default(), None, None);
        // what is outside the round one is seen a little less, as the round places do not have it
        if round { pen.flat([at[0] + 1.0, at[1] + 1.0, z - 2.0, z - 2.0], [0.0, 0.0, 0.0, 0.35], z / 2.0, 0, 3.0, None); pen.flat([at[0] + 2.0, at[1] + 2.0, z - 4.0, z - 4.0], [1.0; 4], z / 2.0, 0, 1.5, None); } self.hot(pen, at, Act::Desk(Do::Lay));
        // and how it looks as small as it will mostly be
        let foot = at[1] + z + 14.0; let s = 40.0; for (n, r) in [s / 2.0, 6.0].into_iter().skip(usize::from(!round)).take(1 + usize::from(round && square)).enumerate() { let q = [x + w - 24.0 - s - n as f32 * (s + 10.0), foot, s, s]; pen.art(q, pic, uv, r, Fix::default(), None, None); }
        let line = [x + 24.0 + 24.0, foot + s / 2.0 - 2.0, w - 48.0 - 24.0 - (s * 2.0 + 10.0) - 56.0, 4.0]; self.near_line(pen, true, line, p.fit.s, Act::Desk(Do::Near)); if let Some(o) = &mut self.mine.piece { (o.side, o.line) = (z, [line[0], line[2]]); }
        let go = self.tr("ใช้รูปนี้"); self.button(pen, [x + 24.0, foot + s + 16.0, w - 48.0, 46.0], go, true, true, Act::Desk(Do::Use));
        let t = self.tr("เลือกรูปอื่น"); let tw = self.long(pen, t, 14.0, true); let (from, ty) = (x + (w - tw) / 2.0, foot + s + 76.0); pen.text(from, ty, t, None, Look { size: 14.0, bold: true, ..Look::default() }, c.ink, 1.0); self.hot(pen, [from - 16.0, ty - 12.0, tw + 32.0, 40.0], Act::Desk(Do::Face));
    }
}
