//! Before anybody is signed in. The app opens as the site does (worker/door/landing.ts): a room to talk, with nothing asked. One key opens a room, one field
//! takes the number a friend gave you, and whoever is nobody here yet is a guest with that press. An account is at the top for whoever wants one, and the
//! house one can look around in, whose people are made up, is a word at the foot: it is not what one meets first.
use super::{account::{Desk, Do as Deed}, *};

const TERMS: f32 = 44.0;
impl App {
    /// Is that what is shown? Whoever goes to another place looks around, until they have been signed in and out again.
    pub(super) fn out_here(&self) -> bool { !self.around_in && !self.net.on() && self.place == Place::Feed }
    /// What one accepts by going in, and where it stands: two lines, around the middle of `w`.
    pub(super) fn law(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3], t: &'static str) {
        let c = self.tone(); let small = Look { size: 12.0, side: Side::Centre, ..Look::default() }; pen.text(x + w / 2.0, y, self.tr(t), None, small, c.soft, 1.0); let (a, b) = (self.tr("ข้อตกลง"), self.tr("ความเป็นส่วนตัว")); let bold = Look { bold: true, side: Side::Left, ..small };
        let (aw, bw) = (pen.kit.ty.measure(a, None, bold).0, pen.kit.ty.measure(b, None, bold).0); let from = x + (w - aw - bw - 18.0) / 2.0; for (t, tx, tw, to) in [(a, from, aw, "/terms"), (b, from + aw + 18.0, bw, "/privacy")] { pen.text(tx, y + 18.0, t, None, bold, c.ink, 1.0); self.hot(pen, [tx - 6.0, y + 12.0, tw + 12.0, 28.0], Act::Desk(Deed::Read(to))); }
    }
    pub(super) fn outside_drawn(&mut self, pen: &mut Pen) {
        let c = self.tone(); let head = self.safe[0].max(if self.wide() { 0.0 } else { self.top - bar::TOP }); let line = head + bar::TOP / 2.0 + 4.0; /* (the three buttons of a window are at the left on a Mac and at the right on a PC) */ let edge = self.w - self.corner[1] - if self.wide() && self.corner[1] == 0.0 { 24.0 } else { 14.0 };
        self.sign_of_the_house(pen, [if self.wide() { self.corner[0] + 12.0 } else { self.left() + 2.0 }, line - 16.0], 29.0, &c);
        // (the last of them is the one with a ground: an account to keep)
        let mut r = edge; for (t, to, strong) in [("สมัคร", Desk::Up, true), ("เข้าสู่ระบบ", Desk::In, false)] { let t = self.tr(t); let tw = self.long(pen, t, 14.0, true); let bw = tw + if strong { 30.0 } else { 24.0 }; let b = [r - bw, line - 17.0, bw, 34.0]; if strong { self.button(pen, b, t, false, true, Act::Desk(Deed::Open(to))); } else { self.glow(pen, b, 17.0); pen.text(b[0] + 12.0, line - 10.0, t, None, Look { size: 14.0, bold: true, ..Look::default() }, c.ink, 1.0); self.hot(pen, b, Act::Desk(Deed::Open(to))); } r -= bw + 4.0; }
        // what there is to do, in the middle. Over the keys there is only what is typed in
        let up = self.keys > self.safe[1]; let from = head + bar::TOP + 8.0; let foot = if up { self.full - self.keys } else { self.full - self.safe[1] - 56.0 }; let h = foot - from; let cw = (self.w - 40.0).min(400.0); let l = ((self.w - cw) / 2.0).round();
        let size = if self.wide() { 44.0 } else if self.w < 350.0 { 32.0 } else { 38.0 }; let big = Look { size, bold: true, lead: 1.24, max: cw, ..Look::default() }; let title = self.tr("มีเลขห้อง\nก็คุยกันได้เลย"); let told = self.tr("เปิดห้องแล้วส่งเลขให้เพื่อน ไม่ต้องสมัคร ไม่ต้องใช้อีเมล"); let look = Look { size: 16.0, lead: 1.45, max: cw, ..Look::default() };
        let (th, wh) = (pen.kit.ty.measure(title, None, big).1 + 12.0, pen.kit.ty.measure(told, None, look).1 + 26.0); let door = self.number_door(pen, [l, cw], None); let mut left = h - door - 12.0; let mut fits = |k: f32| { let ok = left >= k; if ok { left -= k; } ok };
        let (law, a, b) = (fits(TERMS + 18.0), fits(th), fits(wh)); let tall = door + if law { TERMS + 18.0 } else { 0.0 } + if a { th } else { 0.0 } + if b { wh } else { 0.0 }; let mut at = (from + ((h - tall) * 0.44).max(4.0)).round();
        if a { pen.text(l, at, title, None, big, c.ink, 1.0); at += th; } if b { pen.text(l, at, told, None, look, c.soft, 1.0); at += wh; } at += self.number_door(pen, [l, cw], Some(at));
        if law { self.law(pen, [l, at + 18.0, cw], "กดแล้วถือว่าอายุ 13 ปีขึ้นไป และยอมรับ"); }
        if !up { let t = self.tr("ขอดูข้างในก่อน"); let tw = self.long(pen, t, 14.0, false); let y = self.full - self.safe[1] - 42.0; let x = ((self.w - tw) / 2.0).round(); pen.text(x, y, t, None, Look { size: 14.0, ..Look::default() }, c.soft, 1.0); self.hot(pen, [x - 16.0, y - 12.0, tw + 32.0, 44.0], Act::Number(number::Do::Around)); }
    }
}
