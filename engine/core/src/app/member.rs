//! The card. Not a plan: what the comics shop and the video rental gave out, with one's face on it, one's name written on it, and stamps. It is made of whoever
//! holds it: their cloth, their letters, their photo. Every month one holds it there is that month's stamp, which can only be had that month and stays.
//! Nothing is sold yet, and the page says so: taking it turns on what belongs to it on this machine, and nobody is asked for anything.
use super::{bar::solid, *};

/// That somebody holds it, since when, and the stamps they have: year, month, day. The stamps stay when the card is given back.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Member { pub on: bool, #[serde(default)] pub since: i64, #[serde(default)] pub stamps: Vec<(i64, u8, u8)> }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Do { Take, Give }
/// What it would cost, and for how long. None of them goes on by itself: everybody here has once been caught by one that did.
const PRICES: [(&str, &str, &str); 3] = [("7 วัน", "฿19", "เอาไว้ลอง"), ("เดือนเดียว", "฿59", "ได้สแตมป์ของเดือนนั้น"), ("ทั้งปี", "฿490", "ตกเดือนละ 41 บาท")];
/// As wide as it is high, as every card in a pocket.
const SHAPE: f32 = 1.586;

impl App {
    /// The stamps somebody has, as they are put on a page: the latest first. They stay theirs when the card is given back.
    pub(super) fn stamps(&self) -> Vec<warren_page::Thing> {
        if !self.net.on() { return vec![]; } self.house.own.member.stamps.iter().rev().filter_map(|s| { let of = warren_page::stamp(s.1.into())?; Some(warren_page::Thing { kind: warren_page::Kind::Sticker, of: of.id.into(), text: format!("{:04}-{:02}", s.0, s.1), w: 118.0, r: -0.06, ..Default::default() }) }).collect()
    }
    /// "ธ.ค. 2569"
    pub(super) fn month_said(&self, (y, m): (i64, usize)) -> String { format!("{} {}", when::month(m - 1, self.lang), if self.lang == crate::say::Lang::Thai { y + 543 } else { y }) }
    /// The month on a slip of paper over the foot of the thing, as the shop dated what it lent. `at` is where the thing stands.
    pub(super) fn slip(&mut self, pen: &mut Pen, [x, y, w, h]: [f32; 4], month: (i64, usize)) {
        let t = self.month_said(month); let z = w.min(h * 1.1).max(h * 0.62); let look = Look { size: z * 0.15, ..Look::default() }; let face = "elite"; let tw = pen.kit.ty.measure(&t, Some(face), look).0; let (sw, sh) = (tw + z * 0.13, z * 0.225); let r = [x + (w - sw) / 2.0, y + h - sh, sw, sh];
        pen.flat([r[0] - z * 0.012, r[1] + z * 0.012, sw + z * 0.024, sh + z * 0.012], [0.0, 0.0, 0.0, 0.28], z * 0.02, 0, 0.0, None); pen.flat(r, [0.985, 0.972, 0.94, 1.0], z * 0.012, 0, 0.0, None); pen.line(x + (w - tw) / 2.0, r[1] + sh * 0.5 + look.size * 0.33, &t, face, look, [0.66, 0.09, 0.17, 1.0], [0.0; 2], None, None);
    }
    pub(super) fn on_the_card(&self) -> bool { self.net.on() && self.house.own.member.on }
    pub(super) fn member_deed(&mut self, d: Do) {
        let now = self.now(); let m = &mut self.house.own.member; match d { Do::Take => { m.on = true; if m.stamps.is_empty() { m.since = now; } self.stamp_month(); } Do::Give => { m.on = false; self.stamped = None; self.keys_given(); self.tell("คืนบัตรแล้ว สแตมป์ยังเป็นของคุณ"); } }
        self.web.rev += 1; self.asks.extend([Ask::Tick, Ask::Save]);
    }
    /// The stamp of the month one is in, once. Asked for with every step of the clock, so nobody has to come by for it.
    pub(super) fn stamp_month(&mut self) { if !self.on_the_card() { return; } let w = when::wall(self.now(), self.tz); let s = &mut self.house.own.member.stamps; if s.iter().any(|s| (s.0, s.1) == (w.y, w.m as u8)) { return; } s.push((w.y, w.m as u8, w.d as u8)); self.stamped = Some(self.time); self.asks.push(Ask::Save); }
    pub(super) fn member_name(&self, d: Do) -> String { self.tr(match d { Do::Take => "หยิบบัตรมาลอง", Do::Give => "คืนบัตร" }).into() }
    /// How it stands in the list of the settings.
    pub(super) fn member_now(&self) -> String { if self.on_the_card() { format!("{} {}", self.house.own.member.stamps.len(), self.tr("ดวง")) } else { String::new() } }

    fn stamp_drawn(&mut self, pen: &mut Pen, k: usize, c: [f32; 2], size: f32, turn: f32) { let Some(s) = warren_page::stamp(k + 1) else { return }; let p = self.pic(s.art); let f = size / s.w.max(s.h); let (w, h) = (s.w * f, s.h * f); pen.art([c[0] - w / 2.0, c[1] - h / 2.0, w, h], p, Some([0.0, 0.0, 1.0, 1.0 / stuck::strip(s.art).0 as f32]), 0.0, Fix::default(), None, Some([c[0], c[1], turn])); }
    /// The card itself. Gives back how high it is.
    fn member_card(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) -> f32 {
        let h = (w / SHAPE).round(); let r = [x, y, w, h]; let s = self.dressy(0).filter(|_| self.worn(0).is_some()); let k = w / 340.0; let c = self.tone(); let has = self.house.own.member.on; self.shade(pen, r, 16.0 * k);
        match &s { Some(s) => self.weave(pen, s, r, r, 1.0, 16.0 * k), None => pen.flat(r, solid(c.ink), 16.0 * k, 0, 0.0, None) }
        // the shop's name along the top, on a strip of its own: cloth is loud, and this is to be read
        let head = 40.0 * k; pen.flat([x, y + 12.0 * k, w, head - 12.0 * k], [0.0, 0.0, 0.0, 0.62], 0.0, 0, 0.0, None); pen.icon([x + 26.0 * k, y + 26.0 * k], icons::MARK, 19.0 * k, WHITE, 1.0); let look = Look { size: 13.0 * k, bold: true, ..Look::default() }; pen.text(x + 42.0 * k, y + 26.0 * k - 9.3 * k, "Warren", None, look, WHITE, 1.0); pen.text(x + w - 16.0 * k, y + 26.0 * k - 9.3 * k, self.tr("บัตรสมาชิก"), None, Look { side: Side::Right, ..look }, WHITE, 1.0);
        // the paper with what is written on it
        let p = [x + 12.0 * k, y + head + 8.0 * k, w - 24.0 * k, h - head - 20.0 * k]; let paper = [0.975, 0.97, 0.96]; let (ink, soft) = ([0.09; 3], [0.4; 3]); pen.flat(p, solid(paper), 7.0 * k, 0, 0.0, None);
        let z = p[3] - 20.0 * k; let ph = [p[0] + 10.0 * k, p[1] + 10.0 * k, z * 0.82, z]; pen.flat(ph, [0.88, 0.87, 0.85, 1.0], 2.0 * k, 0, 0.0, None);
        if self.house.rooms[0].face.is_empty() { let t = self.initial(0); pen.text(ph[0] + ph[2] / 2.0, ph[1] + ph[3] / 2.0 - 34.0 * k, &t, None, Look { size: 48.0 * k, bold: true, side: Side::Centre, ..Look::default() }, soft, 1.0); } else { let f = self.face(0); let u = pen.crop(f, ph[2] / 2.0, ph[3] / 2.0); pen.art(ph, f, Some(u), 2.0 * k, Fix::default(), None, None); }
        let tx = ph[0] + ph[2] + 14.0 * k; let tw = p[0] + p[2] - tx - 12.0 * k; let line = |pen: &mut Pen, y: f32| pen.flat([tx, y, tw, 1.0], [0.0, 0.0, 0.0, 0.16], 0.0, 0, 0.0, None); let small = 10.5 * k;
        let said = |a: &App, pen: &mut Pen, y: f32, t: &str, v: &str| { a.label(pen, [tx, y, tw], t, small, false, soft); a.label(pen, [tx, y + 13.0 * k, tw], v, 14.0 * k, true, ink); };
        self.label(pen, [tx, p[1] + 9.0 * k, tw], self.tr("ชื่อ"), small, false, soft); let name = self.name(0); let at = [tx, p[1] + 25.0 * k, tw];
        // (their own letters, on a strip of their label: some of them are only to be read on their own ground)
        match &s { Some(s) => { let size = 17.0 * k; let nw = self.rehearse(pen, |a, pen| a.lettered(pen, s, &name, [at[0] + 6.0 * k, at[1], tw - 12.0 * k], size)[0]).ceil(); self.tab(pen, s, [tx, at[1] - 1.0 * k, nw + 12.0 * k, 27.0 * k]); self.lettered(pen, s, &name, [at[0] + 6.0 * k, at[1] + 1.0 * k, tw - 12.0 * k], size); } None => { self.label(pen, at, &name, 17.0 * k, true, ink); } }
        line(pen, p[1] + 54.0 * k); let handle = format!("@{}", self.house.rooms[0].handle); let half = p[1] + 59.0 * k; said(self, pen, half, self.tr("เรียกว่า"), &handle); let last = half + 37.0 * k; if last + 30.0 * k < p[1] + p[3] { line(pen, half + 33.0 * k); let since = if has { let w = when::leaf(when::wall(self.house.own.member.since, self.tz), self.lang); format!("{} {}", w[1], w[2]) } else { self.tr("ยังไม่ได้หยิบ").to_string() }; said(self, pen, last, self.tr("เป็นสมาชิกตั้งแต่"), &since); }
        // this month's stamp comes down on the corner of it
        if has && let Some(m) = self.house.own.member.stamps.last().copied() { let t = if self.still { 1.0 } else { self.stamped.map_or(1.0, |t| ((self.time - t) / 0.32).clamp(0.0, 1.0)) }; let size = 78.0 * k * (1.0 + (1.0 - t) * (1.0 - t) * 1.3); let was = pen.op; pen.op *= (t * 3.0).min(1.0); self.stamp_drawn(pen, m.1 as usize - 1, [p[0] + p[2] - 34.0 * k, p[1] + p[3] - 34.0 * k], size, 0.16); pen.op = was; }
        h
    }
    /// The page about it, in the settings.
    pub(super) fn member_page(&mut self, pen: &mut Pen, [l, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let on = self.on_the_card(); let cw = w.min(400.0); let mut at = y + 4.0; at += self.member_card(pen, [l + (w - cw) / 2.0, at, cw]) + 20.0;
        let say = |a: &App, pen: &mut Pen, at: f32, t: &'static str, size: f32, bold: bool, ink: [f32; 3]| -> f32 { pen.text(l + 4.0, at, a.tr(t), None, Look { size, bold, lead: 1.45, max: w - 8.0, ..Look::default() }, ink, 1.0)[1] };
        at += say(self, pen, at, "เหมือนบัตรร้านเช่าการ์ตูนเมื่อก่อน มีหน้าคุณ ชื่อคุณ แล้วก็สแตมป์เดือนละดวง", 15.5, true, c.ink) + 8.0;
        at += say(self, pen, at, "สแตมป์ของเดือนไหน ได้เฉพาะคนที่ถือบัตรเดือนนั้น ย้อนกลับมาเอาไม่ได้ แต่ได้แล้วเป็นของคุณ คืนบัตรไปก็ไม่หาย", 14.0, false, c.soft) + 16.0;
        if !on { let t = self.tr("หยิบบัตรมาลอง"); self.button(pen, [l, at, w, 48.0], t, true, true, Act::Member(Do::Take)); at += 58.0; at += say(self, pen, at, "ตอนนี้ยังไม่ขาย ลองได้ทุกอย่างบนบัตร ไม่ต้องจ่ายและไม่ต้องกรอกอะไร", 13.5, false, c.soft) + 20.0; } else { at += say(self, pen, at, "ช่วงลองใช้ ไม่มีค่าอะไรทั้งนั้น", 13.5, false, c.soft) + 16.0; }
        // the one that is to be had now, for whoever has not got it
        if !on { let w0 = when::wall(self.now(), self.tz); let r = [l, at, w, 92.0]; pen.flat(r, c.lift, 16.0, 0, 0.0, None); self.stamp_drawn(pen, w0.m - 1, [l + 52.0, at + 46.0], 70.0, -0.08); let t = format!("{} {}", self.tr("สแตมป์"), when::leaf(when::wall(self.now(), self.tz), self.lang)[2]); self.label(pen, [l + 104.0, at + 24.0, w - 118.0], &t, 15.5, true, c.ink); let t = self.tr("เดือนหน้าเป็นดวงอื่น"); self.label(pen, [l + 104.0, at + 47.0, w - 118.0], t, 13.5, false, c.soft); at += 112.0; }
        // a year of them: what is there is there, what was missed stays empty, and what comes nobody knows
        let m = self.house.own.member.clone(); if on || !m.stamps.is_empty() {
            let from = when::wall(m.since, self.tz); let now = when::wall(self.now(), self.tz); let gap = 8.0; let cols = if w > 480.0 { 6 } else { 4 }; let z = ((w - gap * (cols - 1) as f32) / cols as f32).floor(); let first = ((now.y - from.y) * 12 + now.m as i64 - from.m as i64) / 12 * 12;
            for n in 0..12i64 { let k = from.m as i64 - 1 + first + n; let (yr, mo) = (from.y + k.div_euclid(12), k.rem_euclid(12) as usize); let b = [l + (z + gap) * (n as usize % cols) as f32, at + (z + gap) * (n as usize / cols) as f32, z, z]; pen.flat(b, c.lift, 12.0, 0, 0.0, None); let got = m.stamps.iter().find(|s| (s.0, s.1 as usize) == (yr, mo + 1)); let past = (yr, mo + 1) < (now.y, now.m); let t = match got { Some(g) => format!("{} {}", g.2, when::month(mo, self.lang)), None => when::month(mo, self.lang).into() }; if got.is_some() { self.stamp_drawn(pen, mo, [b[0] + z / 2.0, b[1] + z / 2.0 - 8.0], z * 0.58, [-0.1, 0.07, -0.04, 0.1][n as usize % 4]); } else { pen.flat([b[0] + z / 2.0 - z * 0.2, b[1] + z / 2.0 - 8.0 - z * 0.2, z * 0.4, z * 0.4], [c.ink[0], c.ink[1], c.ink[2], 0.13], z * 0.2, 0, 1.5, None); } pen.text(b[0] + z / 2.0, b[1] + z - 24.0, &t, None, Look { size: 12.0, bold: got.is_some(), side: Side::Centre, ..Look::default() }, if got.is_some() { c.ink } else { c.soft }, if past && got.is_none() { 0.5 } else { 1.0 }); }
            at += (z + gap) * 12usize.div_ceil(cols) as f32 + 12.0;
        }
        // (shown, and not only named)
        self.over_line(pen, l, &mut at, "ของที่มากับบัตร"); let (glass, icons_too) = (self.glass_here, self.icons_here); at = self.on_a_card(pen, [l, at, w], &mut |a, pen, [l, y, w]| {
            let c = a.tone(); let mut at = y; let step = ((w * 0.46) / 5.0).min(34.0); let row = |a: &mut App, pen: &mut Pen, at: f32, t: &'static str, room: f32| -> f32 { let look = Look { size: 15.0, max: w - room - 50.0, lead: 1.35, ..Look::default() }; let t = a.tr(t); let th = pen.kit.ty.measure(t, None, look).1; let h = (th + 28.0).max(60.0); if at > y + 1.0 { a.between(pen, l - 34.0, at, w + 34.0); } a.glow(pen, [l + 2.0, at + 2.0, w - 4.0, h - 4.0], 12.0); pen.text(l + 14.0, at + (h - th) / 2.0, t, None, look, c.ink, 1.0); pen.icon([l + w - 20.0, at + h / 2.0], icons::NEXT, 16.0, c.soft, 1.0); a.hot(pen, [l, at, w, h], Act::Set(settings::Set::Keys)); h };
            // (what friends see comes first: the stamps, on one's page)
            { let has = !a.stamps().is_empty(); let room = 92.0; let look = Look { size: 15.0, max: w - room - 50.0, lead: 1.35, ..Look::default() }; let t = a.tr("ติดสแตมป์บนห้องคุณ ใครแวะมาก็เห็น"); let th = pen.kit.ty.measure(t, None, look).1; let h = (th + 28.0).max(84.0); let act = Act::Dressing(super::dress::Do::Stamps); if has { a.glow(pen, [l + 2.0, at + 2.0, w - 4.0, h - 4.0], 12.0); }
                pen.text(l + 14.0, at + (h - th) / 2.0, t, None, look, c.ink, 1.0); let w0 = when::wall(a.now(), a.tz); let m = a.stamps().first().and_then(warren_page::Thing::stamped).unwrap_or((w0.y, w0.m)); if let Some(s) = warren_page::stamp(m.1) { let f = (62.0 / s.w).min(62.0 / s.h); let b = [l + w - 34.0 - (62.0 + s.w * f) / 2.0, at + (h - s.h * f) / 2.0, s.w * f, s.h * f]; let p = a.pic(s.art); pen.art(b, p, Some([0.0, 0.0, 1.0, 1.0 / stuck::strip(s.art).0 as f32]), 0.0, Fix::default(), None, None); a.slip(pen, b, m); }
                if has { pen.icon([l + w - 20.0, at + h / 2.0], icons::NEXT, 16.0, c.soft, 1.0); a.hot(pen, [l, at, w, h], act); } at += h; }
            let h = row(a, pen, at, "ปุ่มเมนูรูปของจริง", step * 5.0); let from = l + w - 34.0 - step * 5.0; let k = keys::SETS.len() - 1; for n in 0..5 { let s = Self::sign_in(&keys::SETS[k], n); a.key_sign(pen, n, s, true, [from + step * (n as f32 + 0.5), at + h / 2.0], 23.0, (c.ink, 1.0)); } at += h;
            // (and what the others see of it: thrown on each other as they fly)
            { let room = 116.0; if at > y + 1.0 { a.between(pen, l - 34.0, at, w + 34.0); } let t = a.tr("ปาของจริงขึ้นจอตอนดูหรือฟังด้วยกัน เพื่อนเห็นหมด").to_string(); let look = Look { size: 15.0, max: w - room - 30.0, lead: 1.35, ..Look::default() }; let th = pen.kit.ty.measure(&t, None, look).1; let h = (th + 28.0).max(68.0); pen.text(l + 14.0, at + (h - th) / 2.0, &t, None, look, c.ink, 1.0); for (r, x, y, z, turn) in [(1, 0.18, 0.36, 26.0, -0.3), (2, 0.42, 0.66, 27.0, 0.25), (0, 0.62, 0.32, 32.0, -0.12), (4, 0.86, 0.6, 31.0, 0.35)].into_iter() { a.flies(pen, rise::REAL[r].2, [l + w - room - 8.0 + room * x, at + h * y], z, turn); } at += h; }
            if icons_too { let h = row(a, pen, at, "ไอคอนแอปจากภาพถ่าย", step * 5.0); let z = step.min(32.0); for (n, i) in keys::ICONS.iter().skip(1).take(5).enumerate() { let p = a.pic(&format!("era/icon_{}.jpg", i.0)); let z = z - 4.0; pen.art([from + step * (n as f32 + 0.5) - z / 2.0, at + h / 2.0 - z / 2.0, z, z], p, None, z * 0.225, Fix::default(), None, None); } at += h; }
            if glass { at += row(a, pen, at, "เมนูกระจกใสของ iPhone", 0.0); } at
        }) + 6.0;
        self.over_line(pen, l, &mut at, "ราคาที่คิดไว้"); at = self.on_a_card(pen, [l, at, w], &mut |a, pen, [l, y, w]| { let c = a.tone(); let mut at = y; for (n, (t, much, why)) in PRICES.iter().enumerate() { if n > 0 { a.between(pen, l - 34.0, at, w + 34.0); } let mw = a.long(pen, much, 19.0, true); pen.text(l + w - 14.0, at + 14.0, *much, None, Look { size: 19.0, bold: true, side: Side::Right, ..Look::default() }, c.ink, 1.0); a.label(pen, [l + 14.0, at + 9.0, w - mw - 40.0], a.tr(t), 15.0, true, c.ink); a.label(pen, [l + 14.0, at + 30.0, w - mw - 40.0], a.tr(why), 13.0, false, c.soft); at += 58.0; } at });
        at += say(self, pen, at, "ครบแล้วจบเอง ไม่มีอันไหนต่ออายุหรือตัดเงินเอง", 14.0, true, c.ink) + 6.0; at += say(self, pen, at, "ตอนนี้ยังไม่มีการเก็บเงินที่ไหนในแอปนี้", 13.5, false, c.soft) + 18.0;
        self.over_line(pen, l, &mut at, "ไม่เกี่ยวกับบัตร ใช้ได้ทุกคน"); at += say(self, pen, at, "ห้องของคุณทุกปีทุกแบบ แชท โทร แก๊ง แล้วก็ดูหนัง ฟังเพลง เปิดเว็บด้วยกัน", 14.0, false, c.soft) + 18.0;
        if on { let t = self.tr("คืนบัตร").to_string(); at = self.rows(pen, [l, at, w], &[(icons::OUT, t, String::new(), Act::Member(Do::Give), false)], false); }
        at
    }
}
