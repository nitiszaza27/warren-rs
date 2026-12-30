//! How somebody stands in a list, and on a card. There is one plate and one card for all of the app, so whoever you know looks the
//! same wherever they are listed.
//!
//! A plate is for a row that IS somebody: you open them, choose them, answer them. It is cut from their page: their cloth at the end
//! where nobody reads, their name in their letters. Whoever only signed something (a comment, a menu), or stands beside something
//! louder (the side of the feed), is a line of the app's own (`person`). Whoever you blocked, and whoever nobody you know knows, brings
//! nothing of theirs along.
//!
//! A card is their page, with nothing laid over it: their face and their name are on it already, the way they made them. Whose it is
//! is said once, under it, in the app's letters.
//!
//! And who is who: one round face is a person. Several are a group, which has as many cloths as people. A crew is a place: it is square.
use super::{bar::solid, people::SHAPE, suit::{self, corners, Suit}, *};

/// What stands at the end of a plate, and under a card.
#[derive(Clone, Copy, Debug, Default)]
pub(super) enum End { #[default] Nothing, /// one thing to do about them, as a sign; is it what one came for
    Deed(&'static str, bool, Act), /// the same in a word
    Word(&'static str, bool, Act), /// no, and yes
    Answer(Act, Act), /// taken, or not yet
    Taken(bool), /// so many new messages
    New(u32), /// there is more about them behind it
    Further }

/// All that can be said on a plate. Most need only `line`, `end` and `act`.
#[derive(Default)]
pub(super) struct Stands<'a> { /// what they are called there, when it is not their name
    pub name: Option<&'a str>, /// a sign behind the name
    pub sign: Option<(&'static str, [f32; 3])>, pub line: &'a str, /// its colour when it is not the quiet one; and whether it is new
    pub ink: Option<[f32; 3]>, pub bold: bool, /// behind the line, and never cut: when that was
    pub after: &'a str, pub end: End, pub act: Option<Act>, /// it is the one that is open
    pub open: bool }

const ROUND: f32 = 13.0;
/// How much of a plate is cloth: of one with room, and of a narrow one.
const CLOTH: [f32; 2] = [0.46, 0.34];
/// How far into the cloth words may go: it is no more than a breath of itself there.
const INTO: f32 = 0.39;
/// What is written under a card is so high.
const UNDER: f32 = 50.0;

impl App {
    // ---- the plate
    /// Somebody, in a list.
    pub(super) fn plate_of(&mut self, pen: &mut Pen, i: usize, r: [f32; 4], line: &str, end: End, act: Act) { self.stand(pen, To::One(i), r, Stands { line, end, act: Some(act), ..Stands::default() }); }
    /// Whoever a conversation is with, or anybody else, in a list.
    pub(super) fn stand(&mut self, pen: &mut Pen, to: To, r: [f32; 4], s: Stands) {
        let [x, y, w, h] = r; if y > pen.clip[3] || y + h < pen.clip[1] { return; } let c = self.tone(); let lies = if s.open { solid(std::array::from_fn(|k| c.ink[k] * 0.1 + c.paper[k] * 0.9)) } else { c.lift };
        let cloths = self.cloths(to); let own = if let To::One(_) = to { cloths.first().copied() } else { None }; pen.flat(r, lies, ROUND, 0, 0.0, None); self.banner(pen, &cloths, r, lies, ROUND); if s.act.is_some() { self.glow(pen, r, ROUND); }
        let f = (h - 20.0).clamp(36.0, 48.0); let tx = x + f + 24.0; if let Some(a) = s.act { self.hot(pen, r, a); } if let To::One(i) = to { self.known(pen, i, [x, y, f + 18.0, h]); }
        // words end where the cloth begins to be one, and before whatever stands at the end
        let mut told = pen.told(); let ew = self.end_of(pen, s.end, [x + w - 12.0, y + h / 2.0], lies); if !matches!(s.end, End::New(_)) { told = pen.told(); } self.crowd(pen, to, [x + 10.0, y + (h - f) / 2.0], f, lies); let free = if cloths.is_empty() { w } else { w - bare(w, cloths.len()) }; let room = (x + (w - ew - 12.0 - if ew > 0.0 { 12.0 } else { 0.0 }).min(free)) - tx;
        // (a group is known by how many are in it, wherever it stands)
        let many = if let To::Many(g) = to { (self.house.groups[g].who.len() + 1).to_string() } else { String::new() }; let look = Look { size: 15.5, ..Look::default() }; let mw = if many.is_empty() { 0.0 } else { pen.kit.ty.measure(&many, None, look).0 + 7.0 }; let sw = if s.sign.is_some() { 22.0 } else { 0.0 };
        let ty = y + h / 2.0 - if s.line.is_empty() && s.after.is_empty() { 11.0 } else { 23.0 }; let t = s.name.map_or_else(|| self.title(to), String::from); let mut at = tx + self.plate_name(pen, own.as_ref(), &t, [tx, ty, room - mw - sw]);
        if mw > 0.0 { pen.text(at + 7.0, ty, &many, None, look, c.soft, 1.0); at += mw; } if let Some((p, ink)) = s.sign { pen.icon([at + 13.0, ty + 10.0], p, 15.0, ink, 1.0); }
        let ly = y + h / 2.0 + 5.0; let (small, late) = (Look { size: 13.5, bold: s.bold, ..Look::default() }, Look { size: 12.5, ..Look::default() }); let aw = if s.after.is_empty() { 0.0 } else { pen.kit.ty.measure(s.after, None, late).0 + if s.line.is_empty() { 0.0 } else { 14.0 } }; let ink = s.ink.unwrap_or(if s.bold { c.ink } else { c.soft });
        let line = self.fit(pen, s.line, small, room - aw); #[cfg_attr(not(test), expect(unused_variables))] let lw = if line.is_empty() { 0.0 } else { pen.text(tx, ly, &line, None, small, ink, 1.0)[0] }; if aw > 0.0 { pen.text(if s.line.is_empty() { tx } else { tx + room - aw + 14.0 }, ly + 1.0, s.after, None, late, if s.bold { c.ink } else { c.soft }, 1.0); }
        // whoever listens hears it in one go, and all of the name
        if pen.told() != usize::MAX { let many = if many.is_empty() { many } else { format!("{many} {}", self.tr("คน")) }; let new = if let End::New(n) = s.end && n > 0 { n.to_string() } else { String::new() }; let all = [&t, many.as_str(), s.line, s.after, &new].into_iter().filter(|t| !t.trim().is_empty()).collect::<Vec<_>>().join(", "); pen.hear_instead(told, [tx, y, room, h], &all); }
        #[cfg(test)] SAID.with_borrow_mut(|v| v.push(([tx, y, room, h], at.max(if aw > 0.0 && !s.line.is_empty() { tx + room } else { tx + lw + aw }))));
    }
    /// The style somebody has where people are listed: one they made, and not when they are blocked or nobody you know knows them.
    pub(super) fn style_of(&self, i: usize) -> Option<Suit> { let r = &self.house.rooms[i]; self.dressy(i).filter(|_| self.worn(i).is_some() && r.bond != Bond::Blocked && !r.far()) }
    /// The same of whoever a conversation is with. A group wears nothing itself, whatever its conversation does: it is the people in it.
    fn cloths(&self, to: To) -> Vec<Suit> {
        let of = |i: usize| self.style_of(i);
        match to { To::One(i) => of(i).into_iter().collect(), To::Many(g) => self.house.groups[g].who.iter().filter_map(|w| self.house.find(w)).filter_map(of).take(3).collect(), To::Under(_) => vec![] }
    }
    /// The cloth somebody is known by, lying at the end of a plate where nobody reads. Of several it is a piece of each.
    pub(super) fn banner(&mut self, pen: &mut Pen, cloths: &[Suit], r: [f32; 4], lies: [f32; 4], round: f32) {
        if cloths.is_empty() { return; } let c = self.tone(); let [x, y, w, h] = r; let clip = suit::held(pen, r); let n = cloths.len(); let cut = reach(w, n); let from = x + w - cut; let was = pen.op; if self.house.quiet == 1 { pen.op *= 0.45; }
        let each = (cut / n as f32).round(); for (k, o) in cloths.iter().enumerate() { let q = [from + k as f32 * each, y, if k + 1 == n { x + w - from - k as f32 * each } else { each - 2.0 }, h]; self.hung_behind(pen, o, q); } pen.op = was;
        let (at, fw) = if n == 1 { ([0.26, 0.92], cut) } else { ([0.0, 1.0], each) }; pen.fade([from - 0.5, y, fw + if n == 1 { 1.0 } else { 0.0 }, h], [lies[0], lies[1], lies[2]], [1.0, 0.0], at, [1.0, 0.0], 0.0); corners(pen, r, round, c.paper); pen.clip = clip;
    }
    /// A piece of their cloth. It hangs behind the list and not on the plate, the way a background was fixed on all of those pages: what goes
    /// past is the plate. So it moves when you do and never by itself, and a list nobody touches is not painted again.
    fn hung_behind(&mut self, pen: &mut Pen, o: &Suit, q: [f32; 4]) { let top = if self.still || self.house.quiet == 1 { q[1] - q[3] } else { self.top }; let clip = suit::held(pen, q); self.swatch(pen, o, q, [q[0], top, q[2], q[3] * 3.0]); pen.clip = clip; }
    /// Somebody's name on a plate of theirs: in their own letters on their own label when they brought a page. Gives back how wide it is.
    pub(super) fn plate_name(&mut self, pen: &mut Pen, own: Option<&Suit>, t: &str, [x, y, room]: [f32; 3]) -> f32 {
        match own { Some(o) => { let (size, room) = (16.0, room - 8.0); let nw = self.rehearse(pen, |a, pen| a.lettered(pen, o, t, [x + 1.0, y, room], size)[0]).ceil(); self.tab(pen, o, [x - 7.0, y - 3.0, nw + 15.0, 26.0]); self.lettered(pen, o, t, [x + 1.0, y, room], size); nw + 7.0 } None => { let c = self.tone(); self.label(pen, [x, y, room], t, 15.5, true, c.ink) } }
    }
    /// What stands at the end of a row, on whatever lies there: `right` is where it ends. Gives back how wide it is.
    fn end_of(&mut self, pen: &mut Pen, e: End, [right, cy]: [f32; 2], lies: [f32; 4]) -> f32 {
        let c = self.tone(); match e {
            End::Nothing | End::New(0) => 0.0, End::New(n) => { self.count(pen, [right - 12.0, cy], n, lies); 30.0 }
            End::Deed(path, strong, act) => { self.pin(pen, [right - 18.0, cy], path, strong, Some(act)); 36.0 }
            End::Answer(no, yes) => { self.pin(pen, [right - 64.0, cy], icons::CLOSE, false, Some(no)); self.pin(pen, [right - 18.0, cy], icons::TICK, true, Some(yes)); 82.0 }
            End::Taken(on) => { let m = [right - 14.0, cy]; if on { pen.flat([m[0] - 15.0, m[1] - 15.0, 30.0, 30.0], c.paper, 15.0, 0, 0.0, None); pen.flat([m[0] - 13.0, m[1] - 13.0, 26.0, 26.0], solid(c.ink), 13.0, 0, 0.0, None); pen.icon(m, icons::TICK, 16.0, [c.paper[0], c.paper[1], c.paper[2]], 1.0); } else { pen.flat([m[0] - 12.0, m[1] - 12.0, 24.0, 24.0], c.paper, 12.0, 0, 0.0, None); pen.flat([m[0] - 12.0, m[1] - 12.0, 24.0, 24.0], [c.ink[0], c.ink[1], c.ink[2], 0.35], 12.0, 0, 1.5, None); } 28.0 }
            End::Further => { pen.flat([right - 26.0, cy - 13.0, 26.0, 26.0], c.paper, 13.0, 0, 0.0, None); pen.icon([right - 13.0, cy], icons::NEXT, 16.0, c.ink, 1.0); 26.0 }
            End::Word(t, strong, act) => { let t = self.tr(t); let bw = self.long(pen, t, 13.0, true) + 28.0; let r = [right - bw, cy - 16.0, bw, 32.0]; pen.flat([r[0] - 2.0, r[1] - 2.0, bw + 4.0, 36.0], c.paper, 18.0, 0, 0.0, None); self.button(pen, r, t, strong, true, act); bw }
        }
    }
    /// One thing to do with somebody, on whatever their page is made of: `strong` is what one came to do.
    fn pin(&mut self, pen: &mut Pen, m: [f32; 2], path: &'static str, strong: bool, act: Option<Act>) {
        let c = self.tone(); let z = if strong { 19.0 } else { 17.5 }; pen.flat([m[0] - z - 2.0, m[1] - z - 2.0, z * 2.0 + 4.0, z * 2.0 + 4.0], c.paper, z + 2.0, 0, 0.0, None); if strong { pen.flat([m[0] - z, m[1] - z, z * 2.0, z * 2.0], solid(c.ink), z, 0, 0.0, None); }
        pen.icon(m, path, if strong { 19.0 } else { 17.0 }, if strong { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }, 1.0); if let Some(a) = act { self.hot(pen, [m[0] - 22.0, m[1] - 22.0, 44.0, 44.0], a); }
    }
    /// What there is to do about somebody, the way you stand: a word where there is room for one.
    pub(super) fn to_do(&self, i: usize, words: bool) -> End {
        let bond = self.house.rooms[i].bond; if i == 0 { return if words { End::Word(self.to_dress(), false, Act::Dress) } else { End::Deed(icons::BRUSH, false, Act::Dress) }; } let (t, _, act) = self.bonding(i);
        match bond { Bond::Asks => End::Answer(Act::Refuse(i), act), Bond::Asked => End::Word(if words { "ยกเลิกคำขอ" } else { "ยกเลิก" }, false, act), _ if words => End::Word(t, false, act), Bond::Friend => End::Deed(icons::TALK, false, act), Bond::None => End::Deed(icons::ADD, true, act), _ => End::Deed(icons::CLOSE, false, act) }
    }

    // ---- the card
    /// How high one is that is `w` wide, with what is written under it.
    pub(super) fn card_high(w: f32) -> f32 { (w / SHAPE).round() + UNDER }
    /// Somebody's page, small, and under it whose it is, what they are up to, and what there is to do. It is where the page grows out of when it is pressed.
    pub(super) fn page_card(&mut self, pen: &mut Pen, i: usize, at: [f32; 3], line: &str, end: End) { let name = if i == 0 { self.tr("ห้องของคุณ").to_string() } else { self.name(i) }; self.window_card(pen, i, at, [&name, line], end, Act::Card(i)); }
    /// The same of any page there can be a picture of, called whatever it is called there. Where nobody dressed it, it is a film and nothing else, and their face stands beside their name: on the picture of it stands nothing.
    pub(super) fn window_card(&mut self, pen: &mut Pen, i: usize, [x, y, w]: [f32; 3], [name, line]: [&str; 2], end: End, act: Act) {
        let r = [x, y, w, (w / SHAPE).round()]; let c = self.tone(); if y > pen.clip[3] || y + r[3] + UNDER < pen.clip[1] { return; } let round = 12.0; self.window_on(pen, i, r, round); let real = i < self.house.rooms.len();
        pen.flat(r, [c.ink[0], c.ink[1], c.ink[2], 0.12], round, 0, 1.0, None); self.glow(pen, r, round); self.hot(pen, [x, y, w, r[3] + UNDER - 4.0], act);
        let y = y + r[3]; let ew = self.end_of(pen, end, [x + w, y + 27.0], c.paper); let told = pen.told(); let w0 = w; let f = 32.0; let faced = real && self.worn(i).is_none() && w - ew > 130.0; let (x, w) = if faced { self.portrait(pen, i, [x, y + 10.0], f, None); (x + f + 8.0, w - f - 8.0) } else { (x, w) }; let room = w - 2.0 - if ew > 0.0 { ew + 8.0 } else { 0.0 }; let here = real && i != 0 && self.house.rooms[i].here; let up = if line.is_empty() { 18.0 } else { 8.0 }; let d = if here { self.lamp(pen, [x + 6.0, y + up + 10.0], 4.0, c.paper); 16.0 } else { 0.0 };
        self.label(pen, [x + 1.0 + d, y + up, room - d], name, 14.5, true, c.ink); if !line.is_empty() { self.label(pen, [x + 1.0, y + 28.0, room], line, 13.0, false, c.soft); }
        if pen.told() != usize::MAX { let all = if line.is_empty() { name.to_string() } else { format!("{name}, {line}") }; pen.hear_instead(told, [x + w - w0, y, room + w0 - w, UNDER - 8.0], &all); }
    }
}
/// How much of a plate `w` wide lies under the cloth of so many.
fn reach(w: f32, n: usize) -> f32 { (w * if w < 340.0 { CLOTH[1] } else { CLOTH[0] } * if n > 1 { 0.62 } else { 1.0 }).round() }
/// And how much of that no word may reach.
fn bare(w: f32, n: usize) -> f32 { let r = reach(w, n); if n > 1 { r } else { r * (1.0 - INTO) } }
// Where words may be on every plate that was drawn, and where they end.
#[cfg(test)] thread_local! { pub(super) static SAID: std::cell::RefCell<Vec<([f32; 4], f32)>> = const { std::cell::RefCell::new(Vec::new()) }; }
