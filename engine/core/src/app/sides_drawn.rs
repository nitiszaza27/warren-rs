//! Where moods are chosen. It comes up from the foot and leaves the page in sight, because the page is the answer: whatever is pressed is worn that
//! moment, there, behind it, and there is nothing to confirm. Who has only one page sees moods that are ready to be put on. The same few signs stand at
//! the foot of one's own page, for whoever does not want to open anything.
use super::{super::{bar::{Slot, solid}, over::Over, *}, DOOR, MOODS, MOST, READY, TIMES};
use crate::data::Begins;

/// What one can open in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Leaf { /// which one now, and for how long
    #[default] Now, /// the ones that are ready to be put on
    Ready, /// when they begin; one of those times
    Times, Time, /// what one is called
    One }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Do { Open, Go(Leaf), /// this one is worn, by its number
    Wear(usize), /// one of those that are ready; what is worn now, once more
    Ready(usize), Copy, /// for how long (`LONG`)
    For(usize), /// what one is called: its emoji, out of `MARKS`; it is let go, once it was asked whether that is meant
    Mark(usize), Drop, Sure, Not, /// a time: a new one or this one, whose it is, on which day, on which days, a row of one of the wheels
    Time(Option<usize>), Whose(usize), Day(u8), Days(u8), Turn(u8, usize), /// it is kept, or let go; two of them at once; a way back in the morning
    Keep, Away, Both, Home }

#[derive(Default)]
pub(in crate::app) struct Sheet { leaf: Leaf, /// which one is looked at more closely
    one: String, sure: bool, /// the time that is being chosen: which it was, whose, on which days
    which: Option<usize>, whose: String, days: u8, /// each thing that comes to rest at a row of its own: how it was last, since when nobody moves it, and at which row it was felt
    rests: [(f32, f32, i32); 4], /// a row that was pressed: there it goes
    aim: [Option<f32>; 2], /// the row a mouse or two fingers began to roll it from, until it rests
    push: [Option<f32>; 2] }
/// What somebody can be: enough of it to find oneself.
const MARKS: [&str; 24] = ["🙂", "☀️", "🌙", "🌧️", "🎧", "🪩", "📚", "🔥", "💾", "🖤", "💖", "🥀", "😴", "😎", "🥺", "😤", "🫠", "🤍", "🌸", "🎀", "☕", "🍃", "🎮", "✨"];
const LONG: [&str; 4] = ["จนกว่าจะเปลี่ยน", "1 ชั่วโมง", "ถึงเที่ยงคืน", "ถึงเช้า"];
/// A card with a page on it, what is between two of them, and what stands under one.
const CARD: [f32; 2] = [126.0, 150.0];
const GAP: f32 = 12.0;
const UNDER: f32 = 34.0;
/// A row on the wheels, and how many of them are seen; minutes go by fives.
const ROW: f32 = 38.0;
const SEEN: f32 = 5.0;
const FIVE: usize = 5;
/// The signs at the foot of a page: how high they stand, and how far apart.
const PILL: f32 = 46.0;
const SIGN: f32 = 42.0;
const HOUR: i64 = 3_600_000;

impl App {
    // ---- doing
    pub(in crate::app) fn mood_deed(&mut self, d: Do) {
        match d {
            Do::Open => { if self.place != Place::Page(0) { self.show(Place::Page(0)); self.cover.set(0.0); } if self.several() && self.house.sides.all.iter().any(|s| s.bare) { self.ask_sides(); } self.moods.sheet = Sheet::default(); self.lift_up(Over::Moods); self.rolls.remove(&Pane::Over); self.mood_in_sight(); }
            Do::Go(l) => { self.mood_named(); let s = &mut self.moods.sheet; (s.leaf, s.sure) = (l, false); self.rolls.remove(&Pane::Over); if l == Leaf::One { let k = self.side_at(); let Some(o) = self.house.sides.all.get(k) else { return }; self.moods.sheet.one = o.id.clone(); let n = o.name.clone(); self.texts.insert("mood", n); } self.asks.push(Ask::Blur); }
            Do::Wear(k) => { let Some(id) = self.house.sides.all.get(k).map(|s| s.id.clone()) else { return }; if id != self.side_on() { self.put_on(&id, 0); } else if self.over.is_none() { self.mood_deed(Do::Open); } }
            Do::Ready(n) => if let Some((name, mark, _)) = MOODS.get(n) { let (name, page) = (self.tr(name).to_string(), self.ready_page(n)); self.one_more(name, (*mark).into(), Some(page)); self.new_one(); },
            Do::Copy => { let name = self.tr("อารมณ์ใหม่").to_string(); self.one_more(name, "✨".into(), None); self.new_one(); if self.moods.sheet.leaf == Leaf::Now { self.mood_deed(Do::Go(Leaf::One)); } }
            Do::For(k) => { let id = self.side_on().to_string(); let until = self.long_until(k); self.put_on(&id, until); }
            Do::Mark(n) => if let Some(k) = self.one_open() { let m = MARKS[n.min(MARKS.len() - 1)].to_string(); self.call_side(k, None, Some(m)); self.asks.push(Ask::Tick); },
            Do::Drop => { self.moods.sheet.sure = true; self.asks.extend([Ask::Blur, Ask::Tick]); } Do::Not => self.moods.sheet.sure = false,
            Do::Sure => { let k = self.one_open(); self.texts.remove("mood"); self.moods.sheet.leaf = Leaf::Now; if let Some(k) = k { self.drop_side(k); } self.mood_in_sight(); }
            Do::Time(n) => self.time_opened(n),
            Do::Whose(k) => if let Some(s) = self.house.sides.all.get(k) { self.moods.sheet.whose = s.id.clone(); self.asks.push(Ask::Tick); },
            Do::Day(d) => { let s = &mut self.moods.sheet; let new = s.days ^ (1 << d.min(6)); if new != 0 { s.days = new; } self.asks.push(Ask::Tick); }
            Do::Days(b) => { self.moods.sheet.days = b; self.asks.push(Ask::Tick); }
            Do::Turn(k, n) => { self.fling = None; self.moods.sheet.aim[usize::from(k)] = Some(n as f32 * ROW); }
            Do::Keep => { let (at, s) = (self.wheels_at(), &self.moods.sheet); let new = Begins { side: s.whose.clone(), at, days: s.days }; let which = s.which; self.keeps(which, new); }
            Do::Away => { let mut v = self.house.sides.times.clone(); if let Some(n) = self.moods.sheet.which.filter(|n| *n < v.len()) { v.remove(n); self.set_times(v); } self.moods.sheet.leaf = Leaf::Times; self.asks.push(Ask::Tick); }
            Do::Both => if let Some([a, b]) = self.two_times() { self.set_times(vec![a, b]); self.asks.push(Ask::Tick); },
            Do::Home => if let Some(b) = self.way_home() { self.keeps(None, b); },
        }
    }
    /// It is there and it is worn: what is under it is what one can do with it.
    fn new_one(&mut self) { if self.moods.sheet.leaf == Leaf::Ready { self.moods.sheet.leaf = Leaf::Now; } self.rolls.remove(&Pane::Over); self.mood_in_sight(); }
    /// The one that is worn stands in the row where it can be seen.
    fn mood_in_sight(&mut self) { let k = self.side_at() as f32; let room = self.w - 40.0; let at = (k * (CARD[0] + GAP) + CARD[0] / 2.0 - room / 2.0).max(0.0); let n = self.house.sides.all.len() as f32 + 1.0; self.rolls.insert(Pane::Moods(0), [at, (n * (CARD[0] + GAP) - GAP - room).max(0.0)]); self.moods.sheet.rests[0] = (at, 1.0, 0); }
    fn one_open(&self) -> Option<usize> { self.house.sides.all.iter().position(|s| s.id == self.moods.sheet.one) }
    /// What was typed is what it is called.
    pub(in crate::app) fn mood_named(&mut self) { if self.moods.sheet.leaf != Leaf::One { return; } let Some(t) = self.texts.get("mood").cloned() else { return }; if let Some(k) = self.one_open() { self.call_side(k, Some(t), None); } }
    pub(in crate::app) fn mood_enter(&mut self) { self.mood_named(); self.asks.push(Ask::Blur); }
    /// One leaf back; false on the first of them.
    pub(in crate::app) fn mood_back(&mut self) -> bool { let to = match self.moods.sheet.leaf { Leaf::Now => return false, Leaf::Time => Leaf::Times, _ => Leaf::Now }; self.mood_deed(Do::Go(to)); true }

    /// Until when that is, by the clock on the wall.
    fn long_until(&self, k: usize) -> i64 {
        let now = self.now(); let w = when::wall(now, self.tz); let into = i64::from(w.h) * HOUR + i64::from(w.min) * 60_000 + now.rem_euclid(60_000); let midnight = now - into; let day = 24 * HOUR;
        match k { 0 => 0, 1 => now + HOUR, 2 => midnight + day, _ => if into < 6 * HOUR { midnight + 7 * HOUR } else { midnight + day + 7 * HOUR } }
    }
    fn long_now(&self) -> usize { let u = self.house.sides.until; if u == 0 { 0 } else if u == self.long_until(2) { 2 } else if u == self.long_until(3) { 3 } else { 1 } }
    /// What is worn, until when, and what comes then.
    fn mood_line(&self) -> String {
        let s = &self.house.sides; let on = self.side_on(); let now = self.now(); let name = self.called_side(self.side_at()); let mut from = now; let next = if s.until != 0 { s.next.clone() } else { let mut n = None; for _ in 0..200 { match super::next_of(&s.times, from, self.tz) { Some((at, to)) if to == on => from = at, Some((at, to)) => { n = Some((at, to.to_string())); break; } None => break } } n };
        let Some((at, to)) = next else { return format!("{name} {}", self.tr("จนกว่าคุณจะเปลี่ยน")) }; let till = when::until(at, now, self.tz, self.lang); match s.all.iter().position(|a| a.id == to).filter(|_| to != on) { Some(k) => format!("{name} {till} {}", self.tr("แล้วเป็น {}").replace("{}", &self.called_side(k))), None => format!("{name} {till}") }
    }

    // ---- times
    fn time_opened(&mut self, n: Option<usize>) {
        let s = &self.house.sides; if s.all.is_empty() { return; } let old = n.and_then(|n| s.times.get(n)).cloned(); let n = n.filter(|_| old.is_some());
        // (a new one: whoever has no time yet, at an hour that is not taken)
        let new = old.unwrap_or_else(|| { let side = s.all.iter().rev().find(|a| !s.times.iter().any(|t| t.side == a.id)).or(s.all.iter().find(|a| a.id != self.side_on())).unwrap_or(&s.all[0]).id.clone(); let at = [20, 7, 12, 17, 22, 9, 15].into_iter().map(|h| h * 60).find(|m| !s.times.iter().any(|t| t.at == *m)).unwrap_or(19 * 60); Begins { side, at, days: 127 } });
        let (h, m) = (usize::from(new.at / 60), usize::from(new.at % 60) / FIVE); let sh = &mut self.moods.sheet; (sh.leaf, sh.which, sh.whose, sh.days) = (Leaf::Time, n, new.side, new.days); for (k, row, of) in [(0u8, h, 24), (1, m, 60 / FIVE)] { self.rolls.insert(Pane::Wheel(k), [row as f32 * ROW, (of - 1) as f32 * ROW]); self.moods.sheet.rests[k as usize] = (row as f32 * ROW, 1.0, row as i32); } self.rolls.remove(&Pane::Over); self.asks.push(Ask::Blur);
    }
    /// The mouse over a wheel. One notch is one row, however far a notch goes on this machine; two fingers roll it as far as they go.
    pub(in crate::app) fn sheet_wheel(&mut self, k: u8, dy: f32) {
        let n = usize::from(k); let Some([x, end]) = self.rolls.get(&Pane::Wheel(k)).copied() else { return };
        if dy.abs() < ROW * 1.25 { self.moods.sheet.aim[n] = None; self.moods.sheet.push[n].get_or_insert((x / ROW).round()); self.slide(Pane::Wheel(k), [0.0, dy]); return; }
        self.fling = None; self.moods.sheet.push[n] = None; let now = (self.moods.sheet.aim[n].unwrap_or(x) / ROW).round(); self.moods.sheet.aim[n] = Some(((now - dy.signum()) * ROW).clamp(0.0, end));
    }
    fn wheel_row(&self, k: u8) -> usize { let end = if k == 0 { 23.0 } else { (60 / FIVE - 1) as f32 }; (self.rolls.get(&Pane::Wheel(k)).map_or(0.0, |r| r[0]) / ROW).round().clamp(0.0, end) as usize }
    fn wheels_at(&self) -> u16 { (self.wheel_row(0) * 60 + self.wheel_row(1) * FIVE) as u16 }
    /// It is kept. Two cannot begin in the same minute of a day: the one said last is meant.
    fn keeps(&mut self, which: Option<usize>, new: Begins) { let mut v = self.house.sides.times.clone(); if let Some(n) = which.filter(|n| *n < v.len()) { v.remove(n); } for t in v.iter_mut().filter(|t| t.at == new.at) { t.days &= !new.days; } v.retain(|t| t.days != 0); if v.len() >= TIMES { return self.tell("ตั้งได้ 24 เวลา ลบอันที่ไม่ใช้ก่อน"); } v.push(new); self.set_times(v); self.moods.sheet.leaf = Leaf::Times; self.rolls.remove(&Pane::Over); self.asks.push(Ask::Tick); }
    /// Two that need nothing said: the page they had in the morning, and the other in the evening.
    fn two_times(&self) -> Option<[Begins; 2]> { let s = &self.house.sides; if !s.times.is_empty() { return None; } let other = s.all.iter().find(|a| a.id == self.side_on() && a.id != s.all[0].id).or(s.all.get(1))?; Some([Begins { side: s.all[0].id.clone(), at: 7 * 60, days: 127 }, Begins { side: other.id.clone(), at: 20 * 60, days: 127 }]) }
    /// Every time is for the same one: then nothing ever changes back. The way home, on the morning after.
    fn way_home(&self) -> Option<Begins> { let s = &self.house.sides; let one = &s.times.first()?.side; if s.times.iter().any(|t| t.side != *one) { return None; } let home = s.all.iter().find(|a| a.id != *one)?; let at = [7 * 60, 9 * 60, 12 * 60].into_iter().find(|m| !s.times.iter().any(|t| t.at == *m))?; Some(Begins { side: home.id.clone(), at, days: 127 }) }
    fn days_said(&self, d: u8) -> String { match d & 127 { 127 => self.tr("ทุกวัน").into(), 31 => self.tr("จันทร์ถึงศุกร์").into(), 96 => self.tr("เสาร์อาทิตย์").into(), d => (0..7).filter(|k| d & (1 << k) != 0).map(|k| when::short(k, self.lang)).collect::<Vec<_>>().join(" ") } }

    // ---- moving
    /// What is thrown in it comes to rest with one of its rows, or cards, where it belongs. True while it does.
    pub(super) fn sheet_moves(&mut self, dt: f32) -> bool {
        if !matches!(self.over, Some(Over::Moods)) { return false; } let mut on = false; let leaf = self.moods.sheet.leaf;
        for (n, (pane, step)) in [(Pane::Wheel(0), ROW), (Pane::Wheel(1), ROW), (Pane::Moods(0), CARD[0] + GAP), (Pane::Moods(2), CARD[0] + GAP)].into_iter().enumerate() {
            let wheel = n < 2; if wheel != (leaf == Leaf::Time) || self.touch.pull.is_some_and(|p| p.k == pane) { continue; } let Some([x, end]) = self.rolls.get(&pane).copied() else { continue }; let (was, still, felt) = self.moods.sheet.rests[n];
            let held = matches!(self.press, Some(p) if p.mode == Drag::Scroll(pane)) || self.fling.is_some_and(|f| f.0 == pane && f.1.abs() > step * 1.4);
            let aim = if wheel && !held { self.moods.sheet.aim[n] } else { if wheel { self.moods.sheet.aim[n] = None; } None }; let still = if held || (x - was).abs() > 0.01 { 0.0 } else { still + dt }; let mut x = x;
            if let Some(to) = aim { let d = to - x; if d.abs() < 0.4 || self.still { x = to; self.moods.sheet.aim[n] = None; } else { x += d * (1.0 - (-dt * 15.0).exp()); } on = true; } else if !held && still > 0.05 { if self.fling.is_some_and(|f| f.0 == pane) { self.fling = None; } let near = (x / step).round(); /* (a small push, such as one slow notch of a mouse on a Mac, is a row as well: it does not fall back) */ let near = match if wheel { self.moods.sheet.push[n].take() } else { None } { Some(from) if from == near && (x - from * step).abs() >= 2.0 => { let to = from + (x - from * step).signum(); self.moods.sheet.aim[n] = Some((to * step).clamp(0.0, end)); to } _ => near }; let to = if x >= end - 1.0 && !wheel { x } else { (near * step).clamp(0.0, end) }; let d = to - x; if d.abs() < 0.4 || self.still { x = to; } else { x += d * (1.0 - (-dt * 15.0).exp()); on = true; } } else { on = true; }
            let row = (x / step).round() as i32; if wheel && row != felt { self.asks.push(Ask::Tick); } self.moods.sheet.rests[n] = (x, still.min(9.0), row); if let Some(r) = self.rolls.get_mut(&pane) { r[0] = x; }
        } on
    }

    // ---- painted
    pub(in crate::app) fn mood_sheet(&mut self, pen: &mut Pen, all: [f32; 4]) {
        let (c, wide) = (self.tone(), self.wide()); let w = if wide { 726f32.min(all[2] - 40.0) } else { all[2] }; let x = ((all[2] - w) / 2.0).round(); let low = if self.keys > 40.0 { self.keys } else if wide { 22.0 } else { 0.0 }; let safe = if wide || self.keys > 40.0 { 14.0 } else { self.safe[1].max(14.0) }; let foot = all[3] - low;
        const HEAD: f32 = 58.0; let tall = self.rehearse(pen, |a, pen| a.mood_leaf(pen, [x, 0.0, w])); let room = (foot - self.safe[0].max(8.0) - 6.0 - HEAD - safe).max(80.0); let body = tall.min(room); let h = HEAD + body + safe; let up = 1.0 - self.lift.x.clamp(0.0, 1.0); let y = (foot - h + up * up * h * 0.5).round();
        let r = [x, y, w, h + if wide { 0.0 } else { 30.0 + low }]; self.shade(pen, r, 24.0); pen.flat(r, c.paper, 24.0, 0, 0.0, None); self.hot(pen, r, Act::Panel);
        let leaf = self.moods.sheet.leaf; let title = self.tr(match leaf { Leaf::Now => "วันนี้อารมณ์ไหน", Leaf::Ready => "เพิ่มอารมณ์", Leaf::Times => "เปลี่ยนเองตามเวลา", Leaf::Time => "เริ่มตอนไหน", Leaf::One => "อารมณ์นี้" });
        let l = if leaf == Leaf::Now { x + 20.0 } else { let to = if leaf == Leaf::Time { Leaf::Times } else { Leaf::Now }; self.knob(pen, [x + 26.0, y + 32.0], icons::LEFT, 20.0, c.ink, Act::Mood(Do::Go(to))); x + 50.0 }; self.label(pen, [l, y + 19.0, w - 76.0 - (l - x)], title, 19.0, true, c.ink); self.knob(pen, [x + w - 28.0, y + 32.0], icons::CLOSE, 22.0, c.soft, Act::Shut);
        let area = [x, y + HEAD, w, body]; if tall > room { self.hot(pen, area, Act::Pane(Pane::Over)); } let slid = self.roll(Pane::Over, tall - body); let clip = std::mem::replace(&mut pen.clip, [x, area[1] - 8.0, x + w, area[1] + body + if tall > room { 0.0 } else { safe }]); let from = self.hits.len(); self.mood_leaf(pen, [x, area[1] - slid, w]); if tall > room { self.keep_in(from, area); } pen.clip = clip;
    }
    /// What lies in it. Gives back how high that is.
    fn mood_leaf(&mut self, pen: &mut Pen, at: [f32; 3]) -> f32 { match self.moods.sheet.leaf { Leaf::Now if self.several() => self.mood_now(pen, at), Leaf::Now | Leaf::Ready => self.mood_ready(pen, at), Leaf::Times => self.mood_times(pen, at), Leaf::Time => self.mood_time(pen, at), Leaf::One => self.mood_one(pen, at) } }
    fn mood_words(&self, pen: &mut Pen, [x, y, w]: [f32; 3], t: &str) -> f32 { let c = self.tone(); pen.text(x + 20.0, y, t, None, Look { size: 14.0, lead: 1.42, max: w - 40.0, ..Look::default() }, c.soft, 1.0)[1] }
    /// Pages beside each other: on a phone in a row that is pushed along, where there is room in as many rows as they need.
    fn mood_cards(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3], pane: Pane, v: &[(Option<usize>, String, bool, Act)]) -> f32 {
        let pitch = CARD[0] + GAP; let high = CARD[1] + UNDER; if self.wide() {
            let per = (((w - 40.0 + GAP) / pitch).floor() as usize).max(1); let long = per as f32 * pitch - GAP; let l = (x + (w - long) / 2.0).round(); for (n, card) in v.iter().enumerate() { self.mood_card(pen, [l + (n % per) as f32 * pitch, y + (n / per) as f32 * (high + 8.0)], card); } return v.len().div_ceil(per) as f32 * (high + 8.0) - 8.0;
        }
        let area = [x, y - 6.0, w, high + 6.0]; self.hot(pen, area, Act::Pane(pane)); let slid = self.roll(pane, v.len() as f32 * pitch - GAP - (w - 40.0)); for (n, card) in v.iter().enumerate() { let l = x + 20.0 + n as f32 * pitch - slid; if l > x + w || l + CARD[0] < x { continue; } self.mood_card(pen, [l, y], card); } high
    }
    /// One of them: the page as it would be, and under it what it is called. The one that is worn has a line round it.
    fn mood_card(&mut self, pen: &mut Pen, [x, y]: [f32; 2], (door, name, on, act): &(Option<usize>, String, bool, Act)) {
        let c = self.tone(); let r = [x, y, CARD[0], CARD[1]]; let round = 14.0;
        match door {
            Some(d) if *d >= DOOR && *d < READY && self.house.sides.all.get(*d - DOOR).is_some_and(|s| s.bare) => pen.flat(r, c.lift, round, 0, 0.0, None),
            Some(d) if (*d == 0 && self.worn(0).is_none()) || *d >= DOOR && *d < READY && self.house.sides.all.get(*d - DOOR).is_some_and(|s| s.era.as_ref().is_none_or(|e| e.id.is_empty())) => { let p = Pic::Poster(self.world(0) as u32); let u = pen.crop(p, r[2], r[3]); pen.art(r, p, Some(u), round, Fix::default(), None, None); }
            Some(d) => self.window_on(pen, *d, r, round),
            None => { pen.flat(r, c.lift, round, 0, 0.0, None); pen.icon([x + r[2] / 2.0, y + r[3] / 2.0], icons::ADD, 28.0, c.ink, 1.0); }
        }
        pen.flat(r, [c.ink[0], c.ink[1], c.ink[2], 0.12], round, 0, 1.0, None); if *on { pen.flat([x - 4.0, y - 4.0, r[2] + 8.0, r[3] + 8.0], solid(c.ink), round + 4.0, 0, 2.5, None); } self.glow(pen, r, round);
        let look = Look { size: 14.0, bold: true, side: Side::Centre, ..Look::default() }; let t = self.fit(pen, name, Look { side: Side::Left, ..look }, r[2]); pen.text(x + r[2] / 2.0, y + r[3] + 10.0, &t, None, look, if *on { c.ink } else { c.soft }, 1.0); self.hot(pen, [x, y, r[2], r[3] + UNDER], *act);
    }
    fn mood_now(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) -> f32 {
        let line = self.mood_line(); let mut at = y; at += self.mood_words(pen, [x, at, w], &line) + 16.0; let on = self.side_at(); let mut v: Vec<(Option<usize>, String, bool, Act)> = (0..self.house.sides.all.len()).map(|k| (Some(if k == on { 0 } else { DOOR + k }), self.called_side(k), k == on, Act::Mood(Do::Wear(k)))).collect(); if v.len() < MOST { v.push((None, self.tr("เพิ่มอารมณ์").into(), false, Act::Mood(Do::Go(Leaf::Ready)))); } at += self.mood_cards(pen, [x, at, w], Pane::Moods(0), &v) + 14.0;
        // for how long: said of the one that is worn, and changed as often as one likes
        let c = self.tone(); let now = self.long_now(); let by_clock = !self.house.sides.times.is_empty(); let words: Vec<&str> = LONG.iter().enumerate().map(|(k, t)| self.tr(if k == 0 && by_clock { "จนถึงรอบถัดไป" } else { t })).collect(); let long: Vec<f32> = words.iter().map(|t| self.long(pen, t, 14.0, true) + 28.0).collect(); let need = long.iter().sum::<f32>() + 8.0 * 3.0; let area = [x, at, w, 40.0]; let slid = if need > w - 40.0 { self.hot(pen, area, Act::Pane(Pane::Moods(1))); self.roll(Pane::Moods(1), need - (w - 40.0)) } else { 0.0 }; let mut l = x + 20.0 - slid;
        for (k, (t, lw)) in words.into_iter().zip(long).enumerate() { let r = [l, at + 1.0, lw, 38.0]; pen.flat(r, if k == now { solid(c.ink) } else { c.lift }, 19.0, 0, 0.0, None); self.glow(pen, r, 19.0); pen.text(l + lw / 2.0, at + 10.2, t, None, Look { size: 14.0, bold: true, side: Side::Centre, ..Look::default() }, if k == now { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }, 1.0); self.hot(pen, r, Act::Mood(Do::For(k))); l += lw + 8.0; }
        at += 54.0; let few = self.house.sides.times.iter().take(2).map(|t| format!("{:02}:{:02} {}", t.at / 60, t.at % 60, self.house.sides.all.iter().find(|s| s.id == t.side).map_or("", |s| &s.mark))).collect::<Vec<_>>().join("  "); let more = self.house.sides.times.len().saturating_sub(2); let few = if more > 0 { format!("{few}  +{more}") } else { few };
        let name = self.called_side(on); let (a, b) = (self.tr("เปลี่ยนเองตามเวลา").to_string(), self.tr("แก้ชื่อหรือลบ").to_string()); self.rows(pen, [x + 14.0, at, w - 28.0], &[(icons::WAIT, a, few, Act::Mood(Do::Go(Leaf::Times)), false), (icons::PENCIL, b, name, Act::Mood(Do::Go(Leaf::One)), false)], true) - y - 4.0
    }
    fn mood_ready(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) -> f32 {
        let one = !self.several(); let mut at = y; let t = self.tr(if one { "วันเดียวเป็นได้หลายแบบ แต่ละอารมณ์มีหน้าห้อง รูป และชื่อของตัวเอง กดแล้วเปลี่ยนเลย" } else { "กดแล้วใส่เลย แต่งต่อได้ทีหลัง" }); at += self.mood_words(pen, [x, at, w], t) + 16.0;
        let mut v: Vec<(Option<usize>, String, bool, Act)> = if one { vec![(Some(0), self.tr("ที่ใส่อยู่").into(), true, Act::Shut)] } else { vec![] }; /* (what they have is not offered once more) */ v.extend(MOODS.iter().enumerate().filter(|(_, m)| !self.house.sides.all.iter().any(|s| s.mark == m.1 && (s.name == m.0 || s.name == self.tr(m.0)))).map(|(n, m)| (Some(READY + n), format!("{} {}", m.1, self.tr(m.0)), false, Act::Mood(Do::Ready(n))))); v.push((None, self.tr("เหมือนตอนนี้").into(), false, Act::Mood(Do::Copy)));
        at += self.mood_cards(pen, [x, at, w], Pane::Moods(2), &v) + 12.0; let t = self.tr("ชื่ออารมณ์มีแค่คุณที่เห็น"); at += self.mood_words(pen, [x, at, w], t) + 8.0; at - y
    }
    fn mood_times(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let mut at = y; let times = self.house.sides.times.clone(); let (l, inner) = (x + 14.0, w - 28.0); let t = self.tr("ถึงเวลาแล้วห้องเปลี่ยนให้เอง ไม่ต้องเปิดแอปไว้ แล้วอยู่แบบนั้นจนกว่าอันถัดไปจะเริ่ม"); at += self.mood_words(pen, [x, at, w], t) + 16.0;
        if times.is_empty() {
            if let Some([a, b]) = self.two_times() { let say = |a: &App, t: &Begins| format!("{:02}:{:02}  {}", t.at / 60, t.at % 60, a.called_side(a.house.sides.all.iter().position(|s| s.id == t.side).unwrap_or(0))); let (one, two) = (say(self, &a), say(self, &b)); pen.flat([l, at, inner, 84.0], c.lift, 16.0, 0, 0.0, None); for (n, t) in [one, two].iter().enumerate() { self.label(pen, [l + 18.0, at + 15.0 + n as f32 * 30.0, inner - 36.0], t, 17.0, true, c.ink); } at += 96.0; let t = self.tr("ใช้สองเวลานี้"); self.button(pen, [l, at, inner, 46.0], t, true, true, Act::Mood(Do::Both)); at += 54.0; let t = self.tr("ตั้งเอง"); self.button(pen, [l, at, inner, 46.0], t, false, true, Act::Mood(Do::Time(None))); at += 54.0; } return at - y;
        }
        at = self.on_a_card(pen, [l, at, inner], &mut |a, pen, [l, y, w]| { let c = a.tone(); let mut at = y; for (n, t) in times.iter().enumerate() {
            if n > 0 { pen.flat([l + 16.0, at - 0.5, w - 32.0, 1.0], c.line, 0.0, 0, 0.0, None); } let r = [l + 2.0, at + 2.0, w - 4.0, 52.0]; a.glow(pen, r, 12.0); let h = format!("{:02}:{:02}", t.at / 60, t.at % 60); a.label(pen, [l + 16.0, at + 13.0, 72.0], &h, 20.0, true, c.ink); let days = a.days_said(t.days); let dw = a.long(pen, &days, 13.5, false).min(w * 0.36); let name = a.called_side(a.house.sides.all.iter().position(|s| s.id == t.side).unwrap_or(0));
            a.label(pen, [l + 86.0, at + 16.5, w - 86.0 - dw - 48.0], &name, 15.0, false, c.ink); a.label(pen, [l + w - dw - 34.0, at + 18.0, dw + 2.0], &days, 13.5, false, c.soft); pen.icon([l + w - 18.0, at + 28.0], icons::NEXT, 16.0, c.soft, 1.0); a.hot(pen, r, Act::Mood(Do::Time(Some(n)))); at += 56.0; } at });
        if let Some(b) = self.way_home() { let who = self.called_side(self.house.sides.all.iter().position(|s| s.id == b.side).unwrap_or(0)); let t = self.tr("ยังไม่มีเวลาเปลี่ยนกลับ").to_string(); at += self.mood_words(pen, [x, at, w], &t) + 10.0; let t = self.tr("กลับเป็น {} ตอน {t}").replace("{}", &who).replace("{t}", &format!("{:02}:{:02}", b.at / 60, b.at % 60)); let t = self.fit(pen, &t, Look { size: 14.5, bold: true, ..Look::default() }, inner - 24.0); self.button(pen, [l, at, inner, 46.0], &t, true, true, Act::Mood(Do::Home)); at += 54.0; }
        if times.len() < TIMES { let t = self.tr("เพิ่มเวลา"); self.button(pen, [l, at, inner, 46.0], t, false, true, Act::Mood(Do::Time(None))); at += 54.0; } at - y
    }
    fn mood_time(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let mut at = y; let (l, inner) = (x + 20.0, w - 40.0);
        // whose it is: their signs, and under them what the one that is chosen is called
        let all: Vec<(String, bool)> = self.house.sides.all.iter().map(|s| (s.mark.clone(), s.id == self.moods.sheet.whose)).collect(); let per = ((inner + 8.0) / 56.0).floor().max(1.0) as usize; let rows = all.len().div_ceil(per); for (k, (m, on)) in all.iter().enumerate() { let row = k / per; let here = if row + 1 == rows { all.len() - row * per } else { per }; let from = l + (inner - (here as f32 * 56.0 - 8.0)) / 2.0; let r = [from + (k % per) as f32 * 56.0, at + row as f32 * 56.0, 48.0, 48.0]; pen.flat(r, if *on { solid(c.ink) } else { c.lift }, 24.0, 0, 0.0, None); self.glow(pen, r, 24.0); pen.text(r[0] + 24.0, r[1] + 24.0 - 22.0 * 0.71, m, None, Look { size: 22.0, side: Side::Centre, ..Look::default() }, c.ink, 1.0); self.hot(pen, r, Act::Mood(Do::Whose(k))); } at += rows as f32 * 56.0;
        let name = self.house.sides.all.iter().find(|s| s.id == self.moods.sheet.whose).map_or(String::new(), |s| s.name.clone()); pen.text(x + w / 2.0, at, &name, None, Look { size: 14.5, bold: true, side: Side::Centre, ..Look::default() }, c.ink, 1.0); at += 32.0;
        // the clock: two wheels with one line through both
        let high = ROW * SEEN; let mid = x + w / 2.0; pen.flat([mid - 104.0, at + (high - ROW) / 2.0, 208.0, ROW], c.lift, 12.0, 0, 0.0, None); self.wheel_of(pen, 0, [mid - 104.0, at, 100.0, high], 24, 1); self.wheel_of(pen, 1, [mid + 4.0, at, 100.0, high], 60 / FIVE, FIVE); pen.text(mid, at + high / 2.0 - 24.0 * 0.76, ":", None, Look { size: 24.0, bold: true, side: Side::Centre, ..Look::default() }, c.ink, 1.0); at += high + 16.0;
        // the days
        let days = self.moods.sheet.days; let step = (inner / 7.0).min(52.0); let from = mid - step * 3.5; let q = (step - 5.0).min(40.0); for k in 0..7u8 { let on = days & (1 << k) != 0; let r = [from + f32::from(k) * step + (step - q) / 2.0, at + (40.0 - q) / 2.0, q, q]; pen.flat(r, if on { solid(c.ink) } else { c.lift }, q / 2.0, 0, 0.0, None); self.glow(pen, r, q / 2.0); let t = when::letter(k, self.lang); pen.text(r[0] + q / 2.0, at + 20.0 - 14.0 * 0.71, t, None, Look { size: 14.0, bold: true, side: Side::Centre, ..Look::default() }, if on { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }, 1.0); self.hot(pen, [from + f32::from(k) * step, at - 3.0, step, 46.0], Act::Mood(Do::Day(k))); } at += 50.0;
        let ways = [(127u8, "ทุกวัน"), (31, "จันทร์ถึงศุกร์"), (96, "เสาร์อาทิตย์")]; let ways: Vec<(u8, &str, f32)> = ways.into_iter().map(|(b, t)| { let t = self.tr(t); (b, t, self.long(pen, t, 13.5, true) + 22.0) }).collect(); let mut px = mid - ways.iter().map(|v| v.2).sum::<f32>() / 2.0; for (b, t, tw) in ways { let on = days == b; let r = [px, at, tw, 34.0]; self.glow(pen, r, 17.0); pen.text(px + tw / 2.0, at + 7.4, t, None, Look { size: 13.5, bold: true, side: Side::Centre, ..Look::default() }, if on { c.ink } else { c.soft }, 1.0); self.hot(pen, r, Act::Mood(Do::Days(b))); px += tw; } at += 46.0;
        let old = self.moods.sheet.which.is_some(); let half = (inner - 10.0) / 2.0; if old { let t = self.tr("ลบเวลานี้"); self.button(pen, [l, at, half, 46.0], t, false, true, Act::Mood(Do::Away)); } let t = self.tr("ใช้เวลานี้"); self.button(pen, if old { [l + half + 10.0, at, half, 46.0] } else { [l, at, inner, 46.0] }, t, true, true, Act::Mood(Do::Keep)); at + 54.0 - y
    }
    /// One of the two: what stands in the middle of it is meant.
    fn wheel_of(&mut self, pen: &mut Pen, k: u8, r: [f32; 4], n: usize, by: usize) {
        let c = self.tone(); let pane = Pane::Wheel(k); self.hot(pen, r, Act::Pane(pane)); let slid = self.roll(pane, (n - 1) as f32 * ROW); let mid = r[1] + r[3] / 2.0; let k0 = pen.clip; pen.clip = [r[0].max(k0[0]), r[1].max(k0[1]), (r[0] + r[2]).min(k0[2]), (r[1] + r[3]).min(k0[3])];
        for i in 0..n { let y = mid + i as f32 * ROW - slid; let far = ((y - mid) / ROW).abs(); if far > SEEN / 2.0 + 0.4 { continue; } let size = 24.0 - 5.0 * far.min(1.0); let op = (1.0 - far * 0.34).clamp(0.0, 1.0); let was = pen.op; pen.op *= op; pen.text(r[0] + r[2] / 2.0, y - size * 0.71, &format!("{:02}", i * by), None, Look { size, bold: far < 0.5, side: Side::Centre, ..Look::default() }, c.ink, 1.0); pen.op = was; if far > 0.5 { self.hot(pen, [r[0], y - ROW / 2.0, r[2], ROW], Act::Mood(Do::Turn(k, i))); } } pen.clip = k0;
    }
    fn mood_one(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) -> f32 {
        let Some(k) = self.one_open() else { return 0.0 }; let c = self.tone(); let mut at = y; let (l, inner) = (x + 20.0, w - 40.0); let mark = self.house.sides.all[k].mark.clone();
        if self.moods.sheet.sure { let t = self.tr("ลบ {} ไหม หน้าห้องของอารมณ์นี้จะหายไปด้วย เอากลับมาไม่ได้").replace("{}", &self.called_side(k)); at += pen.text(l, at, &t, None, Look { size: 15.5, lead: 1.42, max: inner, ..Look::default() }, c.ink, 1.0)[1] + 20.0; let half = (inner - 10.0) / 2.0; let (a, b) = (self.tr("ไม่ลบ"), self.tr("ลบเลย")); self.button(pen, [l, at, half, 46.0], a, false, true, Act::Mood(Do::Not)); self.button(pen, [l + half + 10.0, at, half, 46.0], b, true, true, Act::Mood(Do::Sure)); return at + 54.0 - y; }
        pen.flat([l, at, inner, 50.0], c.lift, 14.0, 0, 0.0, None); if self.live == "mood" && self.typing { pen.flat([l, at, inner, 50.0], solid(c.ink), 14.0, 0, 1.5, None); } pen.text(l + 28.0, at + 25.0 - 22.0 * 0.71, &mark, None, Look { size: 22.0, side: Side::Centre, ..Look::default() }, c.ink, 1.0); let hint = self.tr("เรียกว่าอะไร"); self.slot(pen, Slot { id: "mood", at: [l + 54.0, at + 13.0, inner - 70.0, 24.0], hit: [l, at, inner, 50.0], hint, size: 16.0, lines: false, secret: false }); at += 64.0;
        /* (as many as leave no row half empty) */ let per = if inner > 520.0 { 12 } else if inner > 336.0 { 8 } else { 6 }; let step = inner / per as f32; for (n, m) in MARKS.iter().enumerate() { let r = [l + (n % per) as f32 * step + (step - 42.0) / 2.0, at + (n / per) as f32 * 46.0, 42.0, 42.0]; if *m == mark { pen.flat(r, c.lift, 21.0, 0, 0.0, None); pen.flat(r, solid(c.ink), 21.0, 0, 2.0, None); } else { self.glow(pen, r, 21.0); } pen.text(r[0] + 21.0, r[1] + 21.0 - 23.0 * 0.71, m, None, Look { size: 23.0, side: Side::Centre, ..Look::default() }, c.ink, 1.0); self.hot(pen, r, Act::Mood(Do::Mark(n))); } at += MARKS.len().div_ceil(per) as f32 * 46.0 + 12.0;
        if self.several() { let t = self.tr("ลบอารมณ์นี้"); self.button(pen, [l, at, inner, 46.0], t, false, true, Act::Mood(Do::Drop)); at += 54.0; } at - y
    }

    // ---- at the foot of one's own page
    /// Is there something to press for it over the page? (With several of them they stand at its foot.)
    pub(in crate::app) fn moods_offered(&self) -> bool { !self.several() && self.may_have_sides() }
    fn pill_there(&self) -> bool { self.several() && self.place == Place::Page(0) && self.cover.to < 0.5 && self.dress.to == 0.0 && !matches!(self.over, Some(Over::Moods)) }
    /// How much of the window's foot they take: the page ends above that.
    pub(in crate::app) fn moods_low(&self) -> f32 { if self.pill_there() { PILL + 20.0 } else { 0.0 } }
    /// Which of them there is room for: the first ones, and always the one that is worn.
    fn signs(&self) -> Vec<usize> { let n = self.house.sides.all.len(); let room = (((self.w.min(620.0) - 28.0 - 44.0) / SIGN).floor() as usize).max(2); let mut v: Vec<usize> = (0..n).collect(); if n > room { let on = self.side_at(); v.truncate(room); if on >= room { v[room - 1] = on; } } v }
    pub(in crate::app) fn mood_pill(&mut self, pen: &mut Pen) {
        if !self.pill_there() { return; } let (c, _) = self.bars_in(); let was = pen.op; pen.op *= (1.0 - self.cover.x.clamp(0.0, 1.0)) * self.out.x.clamp(0.0, 1.0) * (1.0 - self.dress.x.clamp(0.0, 1.0)); if pen.op < 0.01 { pen.op = was; return; }
        let v = self.signs(); let w = v.len() as f32 * SIGN + 44.0; let x = ((self.w - w) / 2.0).round(); let y = (self.full - self.keys.max(self.safe[1].max(if self.wide() { 0.0 } else { 6.0 })) - PILL - 10.0).round(); let r = [x, y, w, PILL]; let light = self.touch.light.foot.clone(); let coat = self.coat(&light, &c, 0.5, 1.0); self.glass(pen, r, &c, coat, PILL / 2.0); pen.flat(r, [c.ink[0], c.ink[1], c.ink[2], 0.1], PILL / 2.0, 0, 0.75, None); self.mark(self.cover.x < 0.5, [x + w / 2.0, y + PILL / 2.0], [w / 2.0, PILL / 2.0], 0.0, Act::Panel); let on = self.side_at();
        for (n, k) in v.into_iter().enumerate() { let m = [x + 4.0 + SIGN * (n as f32 + 0.5), y + PILL / 2.0]; let r = [m[0] - 19.0, m[1] - 19.0, 38.0, 38.0]; let here = k == on; if here { pen.flat(r, [c.ink[0], c.ink[1], c.ink[2], 0.16], 19.0, 0, 0.0, None); } else if self.pressed() && self.under_mouse(pen, r) { pen.flat(r, [c.ink[0], c.ink[1], c.ink[2], 0.08], 19.0, 0, 0.0, None); } let size = if here { 23.0 } else { 20.0 }; let mark = self.house.sides.all[k].mark.clone(); let op = pen.op; pen.op *= if here { 1.0 } else { 0.82 }; pen.text(m[0], m[1] - size * 0.71, &mark, None, Look { size, side: Side::Centre, ..Look::default() }, c.ink, 1.0); pen.op = op; self.hot(pen, [m[0] - SIGN / 2.0, y - 2.0, SIGN, PILL + 4.0], Act::Mood(Do::Wear(k))); }
        self.knob(pen, [x + w - 22.0, y + PILL / 2.0], icons::UP, 17.0, c.ink, Act::Mood(Do::Open)); pen.op = was;
    }

    // ---- said to whoever does not see it
    pub(in crate::app) fn mood_name(&self, d: Do) -> Option<String> {
        Some(match d { Do::Open => self.tr("วันนี้อารมณ์ไหน").into(), Do::Go(l) => self.tr(match l { Leaf::Now => "กลับ", Leaf::Ready => "เพิ่มอารมณ์", Leaf::Times => "เปลี่ยนเองตามเวลา", Leaf::Time => "เริ่มตอนไหน", Leaf::One => "แก้ชื่อหรือลบ" }).into(), Do::Wear(k) | Do::Whose(k) => self.house.sides.all.get(k)?.name.clone(), Do::Ready(n) => self.tr(MOODS.get(n)?.0).into(), Do::Copy => self.tr("เหมือนตอนนี้").into(), Do::Mark(n) => (*MARKS.get(n)?).into(), Do::Day(k) => when::called(k, self.lang).into(),
            Do::Time(Some(n)) => { let t = self.house.sides.times.get(n)?; format!("{:02}:{:02} {} {}", t.at / 60, t.at % 60, self.called_side(self.house.sides.all.iter().position(|s| s.id == t.side)?), self.days_said(t.days)) } Do::Turn(k, n) => self.tr(if k == 0 { "{} นาฬิกา" } else { "นาทีที่ {}" }).replace("{}", &(if k == 0 { n } else { n * FIVE }).to_string()), _ => return None })
    }
    pub(in crate::app) fn mood_on(&self, d: Do) -> bool { match d { Do::Wear(k) => k == self.side_at(), Do::For(k) => k == self.long_now(), Do::Day(k) => self.moods.sheet.days & (1 << k) != 0, Do::Days(b) => self.moods.sheet.days == b, Do::Whose(k) => self.house.sides.all.get(k).is_some_and(|s| s.id == self.moods.sheet.whose), Do::Mark(n) => self.one_open().is_some_and(|k| self.house.sides.all[k].mark == MARKS[n]), _ => false } }
    /// What may be told on the page about oneself, once there are several: whose name and picture that is.
    pub(in crate::app) fn only_in_this(&self) -> Option<String> { self.several().then(|| self.tr("ชื่อ รูป และข้อความเปลี่ยนเฉพาะในอารมณ์ {}").replace("{}", &self.called_side(self.side_at()))) }
}
