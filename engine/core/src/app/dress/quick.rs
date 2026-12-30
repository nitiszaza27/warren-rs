//! The first minute of a page. Whoever has just come has one look on already, and it is finished as it is; what is asked is a
//! picture, a song and a line or two, in any order, each of them seen on the page at once. One button ends it. Everything else there is
//! to dress a page with is behind another, and whoever comes back to dressing later finds that.
use super::*;

/// The looks somebody begins with, and what they are called where three of them stand side by side.
pub(in crate::app) const EASY: [(&str, &str); 3] = [("2022", "ปกนิตยสาร"), ("2023", "กำลังเล่น"), ("2024", "เติมคำ")];
/// How high one thing that is asked is, with what is between it and the next; the row of looks over them.
const ROW: f32 = 54.0;
const LOOKS: f32 = 54.0;
fn number(id: &str) -> Option<usize> { era::ERAS.iter().position(|e| e.0 == id) }

impl App {
    pub(in crate::app) fn quick(&self) -> bool { self.web.dress.quick && self.dressing() && self.worn(0).is_some() }
    /// Is there nothing on your page but what it came with?
    fn untouched(&self) -> bool { let p = self.my_page(); p.words.is_empty() && p.photos.is_empty() && p.things.is_empty() && p.song.is_none_or(|s| s.url.is_empty()) && self.house.trying.is_none() }
    /// Somebody has just come: their page, and the few things it asks for.
    pub(in crate::app) fn quick_start(&mut self) {
        self.mine.start = false; self.show(Place::Page(0)); self.cover.set(0.0); if !self.untouched() { return; } self.act(Act::Dress);
        if self.worn(0).is_none() && let Some(k) = number(EASY[0].0) { self.act(Act::Era(k)); }
        let d = &mut self.web.dress; (d.quick, d.tray) = (true, Tray::None); self.asks.push(Ask::Tick);
    }
    /// The same for whoever came by its address: as soon as the first screen is there, which has their page in it (or has none). Not when they have gone somewhere else meanwhile.
    pub(in crate::app) fn quick_when_known(&mut self) { if !self.mine.start { return; } if !self.net.on() || self.place != Place::Page(0) { self.mine.start = false; } else if self.net.homed > 0 && (self.worn(0).is_some() || self.now() - self.net.homed > 2500) { self.quick_start(); } }

    /// On a phone the card lies over the lower part of the page: once in each look, the page goes so far up that the name on it is seen whole.
    pub(in crate::app) fn quick_named(&mut self) {
        if !self.quick() || self.web.dress.tray != Tray::None || self.web.edit.is_some() || self.web.dress.brought == self.my_page().id { return; } let Some(c) = self.where_words("title") else { return };
        self.web.dress.brought = self.my_page().id; let (y, half) = (c.1.c[1], c.1.half[1].min(80.0)); self.show_between(y - half - 12.0, y + half + 16.0);
    }
    /// Where these words stand on the window, and in which part of the page.
    pub(in crate::app) fn where_words(&self, slot: &str) -> Option<(String, Stood)> { let l = self.lens()?; l.b.parts.iter().enumerate().find_map(|(k, p)| self.inners(k).into_iter().find(|i| i.0 == Inner::Words(slot.into())).map(|i| (p.id.clone(), i.1))) }

    /// The words it asks for: the ones that make that look.
    fn quick_words(&self) -> &'static [&'static str] { suit::Year::like(&self.my_page().id).asks() }
    fn quick_rows(&self) -> f32 { 1.0 + self.quick_words().len() as f32 }
    /// How high the card is. While something is written on a phone there is only that.
    pub(super) fn quick_tall(&self) -> f32 { if self.web.edit.is_some() && !self.wide() { 0.0 } else { LOOKS + self.quick_rows() * ROW + 6.0 } }
    /// What one of them is for whoever cannot see it.
    pub(super) fn quick_name(&self, n: usize) -> Option<String> { Some(match n { 0 => self.tr(if self.house.rooms[0].face.is_empty() { "ใส่รูป" } else { "เปลี่ยนรูป" }).into(), 1 => self.tr("ใส่เพลง").into(), n => { let slot = *self.quick_words().get(n - 2)?; let ask = self.asked_for(slot).unwrap_or("").replace('\n', " "); match self.my_page().words.get(slot).filter(|t| !t.trim().is_empty()) { Some(t) => format!("{ask}: {}", t.replace('\n', " ")), None => ask } } }) }
    pub(super) fn quick_act(&mut self, n: usize) {
        self.finish(); match n {
            // (all there is to choose from, a photo of theirs among it: app/faces.rs. Where a photo hangs on the page already it is that one that is changed)
            0 if !self.my_page().photos.contains_key("me") => self.act(Act::Faces(super::super::faces::Do::Open)),
            0 => { let d = &mut self.web.dress; (d.photo, d.tray, d.pick, d.ground, d.lay, d.drop) = (None, Tray::None, None, false, None, None); self.web.swap = Some("me".into()); self.asks.extend([Ask::Blur, Ask::Pick { most: 1, from: "any", files: false }]); }
            1 => self.dress_act(Do::Open(Tray::Song)),
            _ => if let Some(slot) = self.quick_words().get(n - 2) { self.quick_write(slot); }
        }
    }
    /// These words, on the page, with the page gone to where they stand.
    fn quick_write(&mut self, slot: &str) {
        let at = self.where_words(slot).map(|(p, s)| (p, s.c));
        if let Some((part, _)) = &at { let d = &mut self.web.dress; (d.pick, d.inner) = (Some((part.clone(), true)), Some(Inner::Words(slot.into()))); } self.start_words(slot.into()); if let Some((_, c)) = at { self.show_between(c[1] - 90.0, c[1] + 120.0); }
    }

    pub(super) fn quick_card(&mut self, pen: &mut Pen, on: bool, [x, y, w, _]: [f32; 4]) {
        let c = self.tone(); let side = if self.wide() { 4.0 } else { 12.0 }; let (x, w) = (x + side, w - side * 2.0); let now = self.my_page();
        // the looks: three of them, and the way to all
        let gap = 7.0; let words: Vec<(&str, Act, bool)> = EASY.iter().filter_map(|(id, t)| Some((self.tr(t), Act::Era(number(id)?), now.id == *id))).chain([(self.tr("แบบอื่น"), Act::Dressing(Do::Open(Tray::Years)), !EASY.iter().any(|e| e.0 == now.id))]).collect();
        let long: Vec<f32> = words.iter().map(|t| self.long(pen, t.0, 13.5, true)).collect(); let room = (w - gap * (words.len() as f32 - 1.0) - long.iter().sum::<f32>()) / words.len() as f32; let size = if room < 12.0 { 12.0 } else { 13.5 }; let mut at = x; let sum: f32 = long.iter().sum::<f32>() + room * words.len() as f32;
        for ((t, act, here), l) in words.into_iter().zip(long) {
            let r = [at, y + 11.0, (l + room) * (w - gap * 3.0) / sum, 36.0]; pen.flat(r, if here { solid(c.ink) } else { c.lift }, 18.0, 0, 0.0, None); let ink = if here { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }; let look = Look { size, bold: true, side: Side::Centre, ..Look::default() }; let t = self.fit(pen, t, look, r[2] - 8.0).to_string();
            pen.text(r[0] + r[2] / 2.0, r[1] + 18.0 - size * 0.71, &t, None, look, ink, 1.0); if on { self.glow(pen, r, 18.0); self.hot(pen, r, if here && !matches!(act, Act::Dressing(_)) { Act::Panel } else { act }); } at += r[2] + gap;
        }
        // a picture and a song beside each other, and under them what is to be written
        let top = y + LOOKS; let half = (w - 8.0) / 2.0; let face = now.photos.get("me").cloned().or_else(|| Some(self.house.rooms[0].face.clone())).filter(|f| !f.is_empty()); let pic = face.map_or(Pic::None, |f| self.pic(&f)); let song = now.song.filter(|s| !s.url.is_empty()).map(|s| s.title);
        self.quick_row(pen, on, [x, top, half], 0, icons::IMAGE, self.tr("ใส่รูป"), pic, (pic != Pic::None).then(|| self.tr("เปลี่ยนรูป").to_string())); self.quick_row(pen, on, [x + half + 8.0, top, half], 1, icons::MUSIC, self.tr("ใส่เพลง"), Pic::None, song);
        for (n, slot) in self.quick_words().iter().enumerate() { let said = now.words.get(*slot).map(|t| t.replace('\n', " ")).filter(|t| !t.trim().is_empty()); let ask = self.asked_for(slot).unwrap_or(""); self.quick_row(pen, on, [x, top + ROW * (n + 1) as f32, w], n + 2, icons::PENCIL, ask, Pic::None, said); }
    }
    /// One of them: what it asks for, or what is there now.
    #[allow(clippy::too_many_arguments)]
    fn quick_row(&mut self, pen: &mut Pen, on: bool, [x, y, w]: [f32; 3], n: usize, icon: &'static str, ask: &str, pic: Pic, there: Option<String>) {
        let c = self.tone(); let h = ROW - 8.0; let r = [x, y, w, h]; pen.flat(r, c.lift, 14.0, 0, 0.0, None); if on { self.glow(pen, r, 14.0); } let m = [x + 24.0, y + h / 2.0];
        if pic == Pic::None { pen.icon(m, icon, 20.0, if there.is_some() { c.ink } else { c.soft }, 1.0); } else { let u = pen.crop(pic, 15.0, 15.0); pen.art([m[0] - 15.0, m[1] - 15.0, 30.0, 30.0], pic, Some(u), 8.0, Fix::default(), None, None); }
        let done = there.is_some(); /* (a picture that is seen needs no tick) */ let tick = done && pic == Pic::None; self.label(pen, [x + 47.0, y + h / 2.0 - 10.6, w - 47.0 - if tick { 34.0 } else { 12.0 }], there.as_deref().unwrap_or(ask), 15.0, done, if done { c.ink } else { c.soft }); if tick { pen.icon([x + w - 19.0, m[1]], icons::TICK, 19.0, c.ink, 1.0); }
        if on { self.hot(pen, r, Act::Dressing(Do::Row(n))); }
    }
    /// Under it: the way to everything, or back from what was opened, and the end.
    pub(super) fn quick_foot(&mut self, pen: &mut Pen, on: bool, [x, y, w, _]: [f32; 4]) {
        let c = self.tone(); let pad = if self.wide() { 14.0 } else { 12.0 }; let tray = self.web.dress.tray; let (t, d) = if tray == Tray::None { ("แต่งเองละเอียด", Do::All) } else { ("กลับ", Do::Open(tray)) }; let t = self.tr(t); let tw = self.long(pen, t, 14.0, true); let r = [x + pad, y + 9.0, tw + 20.0, FOOT - 18.0]; if on { self.glow(pen, r, 14.0); }
        pen.text(r[0] + 10.0, y + FOOT / 2.0 - 10.0, t, None, Look { size: 14.0, bold: true, ..Look::default() }, c.soft, 1.0); if on { self.hot(pen, r, Act::Dressing(d)); }
        let t = self.tr("เสร็จแล้ว"); let bw = (w - pad * 2.0 - r[2] - 12.0).min(210.0); self.button(pen, [x + w - pad - bw, y + 8.0, bw, FOOT - 16.0], t, true, on, Act::Done);
    }
}
