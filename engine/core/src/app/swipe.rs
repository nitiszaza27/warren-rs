//! One whole page after another, the way short videos are looked at: a flick, and you are at somebody else's. Beside it who
//! they are and what you can do about it. This is how strangers are met: by what they made, not by a list of names.
use super::{suit::Suit, *};

/// How wide what lies beside the page is.
pub(super) const CARD: f32 = 292.0;
/// How far what lies under it stands from the five, and from the edges.
pub(super) const GAP: f32 = 10.0;
/// Of how many people the app remembers that you came by their page.
const PASSED: usize = 600;
/// How high the card under a page is: one line, and what you can do. The page itself says who they are.
const LOW: f32 = 102.0;
/// Why somebody is shown to you. A house keeps it as it is written here, and the app says it in the language it speaks.
pub(super) const WHY: [&str; 7] = ["มีเพื่อนร่วมกัน 1 คน", "มีเพื่อนร่วมกัน {} คน", "เปิดให้คนใหม่เจอได้", "เพื่อนของ {}", "เจอคุณจาก Top 8 ของ {}", "แต่งห้องแนวเดียวกับ {}", "ฟังเพลงเดียวกับคุณบ่อย"];

impl App {
    /// Whom you were looking at when you left.
    pub(super) fn swipe_from(&self) -> usize { self.swiped }
    /// Everybody there is to look at, starting from `at` when it is somebody. First whose page you have not come by yet, or not since they dressed it: one stranger after every friend. Then
    /// those you went past, the longest ago first; and last whom you have asked already.
    pub(super) fn strangers_and_friends(&self, at: usize) -> Vec<usize> {
        let r = &self.house.rooms; let seen = |i: &usize| self.house.passed.get(&r[*i].id).copied().filter(|t| r[*i].bond != Bond::Friend || *t >= r[*i].fresh);
        let (mut near, mut again): (Vec<usize>, Vec<usize>) = (1..r.len()).filter(|i| r[*i].bond == Bond::Friend && !self.rests(*i)).partition(|i| seen(i).is_none()); near.sort_by_key(|i| -r[*i].fresh);
        let (asked, all): (Vec<usize>, Vec<usize>) = self.strangers().into_iter().partition(|i| r[*i].bond == Bond::Asked); let (far, met): (Vec<usize>, Vec<usize>) = all.into_iter().partition(|i| seen(i).is_none()); again.extend(met); again.sort_by_key(|i| seen(i));
        let mut far = far.into_iter(); let mut v = vec![]; if let Some(f) = far.next() { v.push(f); } for i in near { v.push(i); v.extend(far.next()); } v.extend(far); v.extend(again); v.extend(asked);
        if v.is_empty() { v.push(0); } if let Some(k) = v.iter().position(|i| *i == at) { v.rotate_left(k); } v
    }
    /// You came by this page: the next time others come first.
    fn came_by(&mut self, i: usize) {
        let now = self.now().max(1); let Some(id) = self.house.rooms.get(i).filter(|r| i != 0 && !r.id.is_empty()).map(|r| r.id.clone()) else { return }; if self.house.passed.get(&id).is_some_and(|t| now - t < 60_000) { return; }
        let p = &mut self.house.passed; p.insert(id, now); if p.len() > PASSED && let Some(old) = p.iter().min_by_key(|e| *e.1).map(|e| e.0.clone()) { p.remove(&old); } self.asks.push(Ask::Save);
    }
    /// Can somebody be talked to in their own page's window? Not by strangers, not while flicking past, not where it would cover the page, and not while there is a small window to talk in: that one stands there now.
    pub(super) fn page_talks(&self, i: usize) -> bool { i != 0 && (self.pop.is_none() || self.pops.to == 0.0) && !self.visitor(i) && self.roomy(i) && !self.shut_up(i) && self.place != Place::Swipe && self.house.rooms[i].bond == Bond::Friend && self.worn(i).is_some_and(|b| b.chat.is_some()) && !self.talk_covers(i) }

    /// What the app puts over somebody's page while one goes past it. In a page there is nothing: what can be done there is in the bar over it.
    pub(super) fn around(&mut self, pen: &mut Pen) {
        if self.place == Place::Swipe { self.swiped = self.cur(); self.came_by(self.swiped); } else if !self.leaving() { return; } let n = self.hits.len();
        if self.wide() { self.beside_page(pen) } else { self.under_page(pen) } if self.place != Place::Swipe { self.hits.truncate(n); }
    }
    /// How high the card comes out, before anything is painted: the page has to know.
    pub(super) fn card_measured(&mut self) {
        if !self.place.paged() || (self.place != Place::Swipe && !self.leaving()) { return; } let i = self.cur(); if i != 0 && !self.wide() { self.touch.card = LOW; return; } let mut h = 0.0; self.pen(|a, pen| { let s = a.dressy(i); h = a.rehearse(pen, |a, pen| a.within(s.as_ref(), |a| if i == 0 { let w = if a.wide() { CARD } else { a.w - GAP * 2.0 }; a.only_you(pen, [0.0, 0.0, w]) } else { a.about(pen, s.as_ref(), i, [0.0, 0.0]) })); }); self.touch.card = h.ceil();
    }
    fn beside_page(&mut self, pen: &mut Pen) {
        let i = self.cur(); let s = self.dressy(i); let h = self.touch.card; let x = self.w - CARD - 24.0 + (CARD + 50.0) * self.out.x.clamp(0.0, 1.0); let busy = self.pop_at().filter(|_| self.pops.to > 0.0 && self.place == Place::Swipe);
        // over the small window one talks in, or in the middle: or as near to that as there is a place where it lies on nothing somebody put there
        let roof = self.top + self.bars_of(i)[0] + GAP; let y = match busy { Some(p) => p[1] - 14.0 - h, None if self.place != Place::Swipe && self.touch.beside.is_some_and(|b| b.0 == i) => self.touch.beside.map_or(roof, |b| b.1), None => self.free_beside(i, h, roof) }.max(roof).round(); if busy.is_none() { self.touch.beside = Some((i, y)); } let r = [x, y, CARD, h];
        self.thrown(pen, r, if s.is_some() { 3.0 } else { 20.0 }); self.hot(pen, r, Act::Panel); self.within(s.as_ref(), |a| { a.sheet_on(pen, s.as_ref(), r); if i == 0 { a.only_you(pen, [x, y, CARD]); } else { a.about(pen, s.as_ref(), i, [x, y]); } });
    }
    fn free_beside(&self, i: usize, h: f32, roof: f32) -> f32 {
        let mid = self.top + (self.h - h) / 2.0; let foot = self.top + self.h - GAP - self.bars_of(i)[1] - h; let x = self.w - CARD - 24.0; let all = self.owners_own(i, false); let on = |y: f32| all.iter().map(|t| era::on_each_other([x - GAP, y - GAP, CARD + GAP * 2.0, h + GAP * 2.0], *t)).sum::<f32>().round();
        if foot <= roof || on(mid) == 0.0 { return mid; } (0..=((foot - roof) / 6.0) as usize).map(|n| roof + n as f32 * 6.0).min_by(|a, b| on(*a).total_cmp(&on(*b)).then((a - mid).abs().total_cmp(&(b - mid).abs()))).unwrap_or(mid)
    }
    /// The shadow of a card on somebody's page. The page may be white however dark the app is.
    pub(super) fn thrown(&mut self, pen: &mut Pen, r: [f32; 4], round: f32) { let was = std::mem::replace(&mut self.dark, false); self.shade(pen, r, round); self.dark = was; }
    /// A card with nothing on it: their paper in a thin border of their cloth, or the app's own.
    fn sheet_on(&mut self, pen: &mut Pen, s: Option<&Suit>, r: [f32; 4]) { let c = self.tone(); pen.flat(r, c.paper, if s.is_some() { 0.0 } else { 20.0 }, 0, 0.0, None); if let Some(s) = s { self.mount(pen, s, r, [7.0; 3], 0.62); } }
    /// Who they are, what you can do about it, and the last photos they put up. Gives back how high it is. (Their face is on the page beside it.)
    fn about(&mut self, pen: &mut Pen, s: Option<&Suit>, i: usize, [x, y]: [f32; 2]) -> f32 {
        let c = self.tone(); let id = &self.house.rooms[i].id; let (l, inner) = (x + 24.0, CARD - 48.0); let photos: Vec<usize> = if self.h < 480.0 { vec![] } else { (0..self.house.posts.len()).filter(|k| self.house.posts[*k].by == *id && self.house.posts[*k].crew.is_empty() && !self.house.posts[*k].photos.is_empty()).take(3).collect() };
        self.dots(pen, [x + CARD - 34.0, y + 38.0], i); let mut at = y + 24.0; at = self.who_is(pen, s, i, [l, at, inner - 26.0]) + 16.0; let (t, strong, act) = self.bonding(i); self.button(pen, [l, at, inner, 42.0], self.tr(t), strong, true, act); at += 50.0;
        let worn = self.worn(i).is_some(); let half = if worn { (inner - 8.0) / 2.0 } else { inner }; self.button(pen, [l, at, half, 36.0], self.tr("เปิดห้อง"), false, true, Act::Card(i)); if worn { self.button(pen, [l + half + 8.0, at, half, 36.0], self.tr("ใช้หน้าตานี้"), false, true, Act::Wear(i)); } at += 36.0;
        if !photos.is_empty() { at += 20.0; let z = ((inner - 16.0) / 3.0).floor(); for (n, k) in photos.iter().enumerate() { let p = self.house.posts[*k].photos[0].clone(); let p = self.pic(&p); let r = [l + n as f32 * (z + 8.0), at, z, z]; self.framed(pen, i, r, p, 10.0); self.hot(pen, r, Act::Post(*k)); } at += z; }
        at += 18.0; pen.flat([l, at, inner, 1.0], c.line, 0.0, 0, 0.0, None); let (n, all) = (self.go.to.round() as usize, self.deck.len()); let cy = at + 23.0; let t = self.tr("เลื่อนเพื่อดูคนต่อไป"); self.label(pen, [l, cy - 9.0, inner - 70.0], t, 12.5, false, c.soft);
        for (path, dx, can, act) in [(icons::UP, 56.0, n > 0, Act::Turn(-1)), (icons::DOWN, 20.0, n + 1 < all, Act::Turn(1))] { let p = [x + CARD - 18.0 - dx, cy]; if can { self.knob(pen, p, path, 24.0, c.ink, act); } else { pen.icon(p, path, 24.0, c.soft, 0.4); } }
        at + 52.0 - y
    }
    /// On a phone it lies along the foot, over the five, and goes down with them.
    fn under_page(&mut self, pen: &mut Pen) {
        let i = self.cur(); let s = self.dressy(i); let (x, w, h) = (GAP, self.w - GAP * 2.0, self.touch.card); let base = self.full - bar::FOOT - self.safe[1]; let y = (base - GAP - h + (self.full - base + GAP + h + 30.0) * self.out.x.clamp(0.0, 1.0)).round(); let r = [x, y, w, h]; self.thrown(pen, r, if s.is_some() { 3.0 } else { 20.0 }); self.hot(pen, r, Act::Panel);
        self.within(s.as_ref(), |a| {
            a.sheet_on(pen, s.as_ref(), r); if i == 0 { a.only_you(pen, [x, y, w]); return; } let c = a.tone(); let (l, inner) = (x + 18.0, w - 36.0); let room = inner - 30.0;
            // whose buttons these are, and why you are shown them, in one line
            let (name, line) = (a.name(i), a.reason(i)); let nw = a.label(pen, [l, y + 14.0, if line.is_empty() { room } else { room * 0.62 }], &name, 15.0, true, c.ink); if !line.is_empty() { a.label(pen, [l + nw + 9.0, y + 15.5, room - nw - 9.0], &line, 13.0, false, c.soft); } a.dots(pen, [x + w - 27.0, y + 25.0], i);
            let (t, strong, act) = a.bonding(i); let half = (inner - 8.0) / 2.0; a.button(pen, [l, y + 48.0, half, 38.0], a.tr(t), strong, true, act); a.button(pen, [l + half + 8.0, y + 48.0, half, 38.0], a.tr("เปิดห้อง"), false, true, Act::Card(i));
        });
    }
    /// Why you are shown somebody you do not know; of a friend, what they are up to.
    pub(super) fn reason(&self, i: usize) -> String { let r = &self.house.rooms[i]; if !r.why.is_empty() && r.bond != Bond::Friend { self.because(&r.why) } else { self.whereabouts(To::One(i)) } }

    fn because(&self, why: &str) -> String {
        for t in WHY { if t == why { return self.tr(t).into(); } if let Some((a, b)) = t.split_once("{}") && let Some(who) = why.strip_prefix(a).and_then(|w| w.strip_suffix(b)) { return self.tr(t).replace("{}", who); } } why.into()
    }

    // ---- what the small places share when somebody's style is in them
    /// Their look, unless you asked not to be shown any.
    pub(super) fn dressy(&self, i: usize) -> Option<Suit> { (self.house.quiet != 2).then(|| self.suit(i)) }
    /// Draws something to learn how large it comes out, and keeps nothing of it.
    pub(super) fn rehearse<R>(&mut self, pen: &mut Pen, f: impl FnOnce(&mut App, &mut Pen) -> R) -> R { let (n, m, said) = (pen.items.len(), self.hits.len(), pen.told()); let r = f(self, pen); pen.items.truncate(n); self.hits.truncate(m); if let Some(all) = &mut pen.kit.heard { all.truncate(said); } r }
    /// Their name, in their letters when they have any, and under it what they are up to or why you are shown them. Gives back where it ends.
    pub(super) fn who_is(&mut self, pen: &mut Pen, s: Option<&Suit>, i: usize, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let name = self.name(i); let at = y + match s { Some(s) => self.lettered(pen, s, &name, [x, y, w], 28.0)[1] + 2.0, None => { self.label(pen, [x, y, w], &name, 21.0, true, c.ink); 29.0 } };
        let line = if i == 0 { format!("@{}", self.house.rooms[0].handle) } else { self.reason(i) }; if line.is_empty() || line == "@" { return at; } self.one_line(pen, line, [x, at, w], c.soft)
    }
    fn one_line(&mut self, pen: &mut Pen, line: String, [x, y, w]: [f32; 3], ink: [f32; 3]) -> f32 { let look = Look { size: 13.5, max: w, ..Look::default() }; let line = pen.kit.ty.cut(&line, None, look, 2).unwrap_or(line); y + pen.text(x, y, &line, None, look, ink, 1.0)[1] }
    /// The same where their name is there already: only what they are up to, or why you are shown them, or else what they are found by.
    pub(super) fn whats_up(&mut self, pen: &mut Pen, i: usize, at: [f32; 3]) -> f32 { let c = self.tone(); let (line, h) = (if i == 0 { String::new() } else { self.reason(i) }, &self.house.rooms[i].handle); let line = if !line.is_empty() { line } else if h.is_empty() { return at[1]; } else { self.known_by(i) }; self.one_line(pen, line, at, c.ink) }
    /// The three dots about somebody: sending their page on, and not wanting them here (account.rs).
    pub(super) fn dots(&mut self, pen: &mut Pen, at: [f32; 2], i: usize) { let c = self.tone(); self.knob(pen, at, icons::MORE, 21.0, c.ink, Act::Desk(account::Do::Open(account::Desk::More(account::About::Room(i))))); }
    /// A photo of theirs in the frame they would put it in.
    pub(super) fn framed(&mut self, pen: &mut Pen, i: usize, r: [f32; 4], p: Pic, round: f32) { let s = self.dressy(i); self.hang_up(pen, s.as_ref(), r, p, round); }
    /// A face with their story round it, when there is one.
    pub(super) fn ringed(&mut self, pen: &mut Pen, i: usize, [x, y]: [f32; 2], s: f32) {
        let c = self.tone(); let has = self.house.rooms[i].bond == Bond::Friend && !self.stories_of(i).is_empty(); if has { let new = self.stories_of(i).iter().any(|k| !self.house.stories[*k].seen); let a = if new { self.accent(To::One(i)) } else { c.line }; pen.flat([x - 4.0, y - 4.0, s + 8.0, s + 8.0], a, s / 2.0 + 4.0, 0, 2.5, None); }
        self.portrait(pen, i, [x, y], s, Some(c.paper)); self.hot(pen, [x, y, s, s], if has { Act::Story(i) } else { Act::Card(i) });
    }
}
