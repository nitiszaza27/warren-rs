//! The five keys one goes about with, as somebody likes them. What they lead to and the words under them stay, so nobody is lost: only the signs are one's own.
//! Some sets are ready, any emoji can stand on any of them, and one set is photographs of things: that one, and Apple's own glass, belong to the card (member.rs).
use super::{bar::{self, TABS}, *};

/// What stands on them. `glass`: on an iPhone the bar itself is the system's.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Keys { /// the name of a set; empty: Warren's own
    #[serde(default, skip_serializing_if = "String::is_empty")] pub set: String, /// an emoji somebody chose for one of them, where it is not what the set has
    #[serde(default, skip_serializing_if = "bare")] pub own: [String; 5], #[serde(default, skip_serializing_if = "std::ops::Not::not")] pub glass: bool,
    /// what stood there before the set that comes with the card: it is there again when the card is given back
    #[serde(default, skip_serializing_if = "Option::is_none")] pub was: Option<(String, [String; 5])> }
fn bare(v: &[String; 5]) -> bool { v.iter().all(String::is_empty) }

/// One of them is pressed to choose its emoji (again: as the set has it); a set; the glass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Do { Of(usize), Bare(usize), Set(usize), Glass, /// the picture the app has on this machine: 0 is its own
    Icon(usize) }
/// A set: its name in an account, what it is called, what stands on each, and whether it belongs to the card. Home, going past pages, crews, chats, friends.
pub(super) struct Set { id: &'static str, called: &'static str, on: [&'static str; 5], pub card: bool }
pub(super) const SETS: [Set; 6] = [
    Set { id: "", called: "แบบเดิม", on: [""; 5], card: false },
    Set { id: "soft", called: "กระต่ายง่วง", on: ["🏠", "👀", "🐰", "💌", "🫶"], card: false },
    Set { id: "emo", called: "ปีสองพันเจ็ด", on: ["🖤", "🦇", "⛓️", "💀", "🥀"], card: false },
    Set { id: "arcade", called: "ร้านเกม", on: ["🕹️", "💿", "👾", "📟", "⭐"], card: false },
    Set { id: "street", called: "ปากซอย", on: ["🏮", "🛵", "🍢", "🧋", "🌺"], card: false },
    Set { id: "real", called: "ของจริง", on: ["era/moon.png", "era/cd.png", "era/parfait.png", "era/flip.png", "era/rose.png"], card: true },
];
/// Warren's letter on photographs: its name in an account and in the shells, and what it is called. The pictures are era/icon_<name>.jpg here, and whole in each app.
pub(super) const ICONS: [(&str, &str); 10] = [("", "แบบเดิม"), ("leopard", "เสือดาว"), ("satin", "มือถือฝาพับ"), ("pool", "สระน้ำ"), ("chrome", "โครเมียม"), ("tokyo", "ฝนตกในเมือง"), ("fire", "กองไฟ"), ("sea", "ทะเล"), ("stars", "คืนที่เห็นดาว"), ("palm", "ต้นปาล์ม")];
/// What a sign is made of.
pub(super) enum Sign { Line, Emoji(String), Art(&'static str) }

impl App {
    fn set_now(&self) -> &'static Set { SETS.iter().find(|s| s.id == self.house.own.keys.set && (!s.card || self.on_the_card())).unwrap_or(&SETS[0]) }
    pub(super) fn sign_of(&self, n: usize) -> Sign { let own = &self.house.own.keys.own[n]; if !own.is_empty() { return Sign::Emoji(own.clone()); } Self::sign_in(self.set_now(), n) }
    pub(super) fn sign_in(s: &Set, n: usize) -> Sign { match s.on[n] { "" => Sign::Line, p if p.starts_with("era/") => Sign::Art(p), e => Sign::Emoji(e.into()) } }
    /// The sign of one of the five, `size` large, its middle at `c`. `here`: that is where one is.
    pub(super) fn key_sign(&mut self, pen: &mut Pen, n: usize, sign: Sign, here: bool, c: [f32; 2], size: f32, (ink, a): ([f32; 3], f32)) {
        match sign {
            Sign::Line => { let (_, _, full, line) = TABS[n]; pen.icon(c, if here { full } else { line }, size, ink, a); }
            Sign::Emoji(e) => { let z = size * 0.9; let was = pen.op; if !here { pen.op *= 0.72; } pen.text(c[0], c[1] - z * 0.71, &e, None, Look { size: z, side: Side::Centre, ..Look::default() }, ink, 1.0); pen.op = was; }
            // (a photograph of a thing: as high as the others are, or as wide)
            Sign::Art(k) => { let p = self.pic(k); let shape = (pen.ratio)(p); let z = size * 1.16; let (w, h) = if shape > 1.0 { (z, z / shape) } else { (z * shape, z) }; let was = pen.op; if !here { pen.op *= 0.72; } pen.art([c[0] - w / 2.0, c[1] - h / 2.0, w, h], p, None, 0.0, Fix::default(), None, None); pen.op = was; }
        }
    }
    pub(super) fn keys_deed(&mut self, d: Do) {
        match d {
            Do::Of(n) => return self.pick_deed(pick::Do::Open(pick::For::Key(n), pick::Tab::Emoji)), Do::Bare(n) => { self.pick_shut(); self.house.own.keys.own[n].clear(); }
            Do::Set(k) => { let Some(s) = SETS.get(k) else { return }; if s.card && !self.on_the_card() { return self.act(Act::Set(settings::Set::Card)); } self.pick_shut(); let k = &mut self.house.own.keys; let of_card = |id: &str| SETS.iter().any(|s| s.card && s.id == id); let was = (std::mem::replace(&mut k.set, s.id.into()), std::mem::take(&mut k.own)); if !s.card { k.was = None; } else if !of_card(&was.0) { k.was = Some(was); } }
            Do::Icon(k) => { let Some(i) = ICONS.get(k) else { return }; if k > 0 && !self.on_the_card() { return self.act(Act::Set(settings::Set::Card)); } self.house.own.icon = i.0.into(); self.icon_said(); }
            Do::Glass => { if !self.on_the_card() { return self.act(Act::Set(settings::Set::Card)); } self.house.own.keys.glass ^= true; }
        }
        self.web.rev += 1; self.asks.extend([Ask::Tick, Ask::Save]);
    }
    /// The card is given back, and with it what stands on them: what was there before does again.
    pub(super) fn keys_given(&mut self) { let k = &mut self.house.own.keys; if SETS.iter().any(|s| s.card && s.id == k.set) { let (set, own) = k.was.take().unwrap_or_default(); k.set = set; if bare(&k.own) { k.own = own; } } }
    /// An emoji was chosen for one of them. (It stays with that one: somebody who tries another does not find it under the next key.)
    pub(super) fn key_picked(&mut self, n: usize, e: String) { self.house.own.keys.own[n] = e; self.web.rev += 1; self.asks.extend([Ask::Tick, Ask::Save]); self.texts.remove("emoji"); self.pick_typed("emoji"); }
    pub(super) fn keys_name(&self, d: Do) -> String { match d { Do::Of(n) => format!("{} {}", self.tr("เลือกอีโมจิของปุ่ม"), self.tr(TABS[n].1)), Do::Bare(n) => format!("{} {}", self.tr("เอาอีโมจิออกจากปุ่ม"), self.tr(TABS[n].1)), Do::Set(k) => self.tr(SETS[k].called).into(), Do::Glass => self.tr("เมนูกระจกใสของ iPhone").into(), Do::Icon(k) => format!("{} {}", self.tr("ไอคอนแอป"), self.tr(ICONS[k].1)) } }

    /// The icon that is theirs, for the shell: when it was chosen, and whenever somebody comes in or goes. Without the card it is Warren's own.
    pub(super) fn icon_said(&mut self) { if !self.icons_here { return; } let name = if self.on_the_card() { self.house.own.icon.clone() } else { String::new() }; if self.icon_told.as_ref() != Some(&name) { self.icon_told = Some(name.clone()); self.asks.push(Ask::Icon { name }); } }
    /// This machine can show the app under another picture.
    pub fn has_icons(&mut self, on: bool) { self.icons_here = on; }

    // ---- the page for it, in the settings
    pub(super) fn keys_page(&mut self, pen: &mut Pen, [l, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let picked = if let Some(pick::For::Key(n)) = self.pick.of { Some(n) } else { None };
        // the bar as it is now, large enough to press each of them
        let r = [l, y, w, 92.0]; pen.flat(r, c.lift, 16.0, 0, 0.0, None); let cw = (w - 16.0) / 5.0; for n in 0..5 { let k = [l + 8.0 + cw * n as f32, y + 8.0, cw, 76.0]; if picked == Some(n) { pen.flat([k[0] + 2.0, k[1], k[2] - 4.0, k[3]], c.paper, 12.0, 0, 0.0, None); } else { self.glow(pen, [k[0] + 2.0, k[1], k[2] - 4.0, k[3]], 12.0); } let m = [k[0] + cw / 2.0, k[1] + 30.0]; let s = self.sign_of(n); self.key_sign(pen, n, s, true, m, 32.0, (c.ink, 1.0)); let look = Look { size: 12.0, side: Side::Centre, ..Look::default() }; let t = self.fit(pen, self.tr(TABS[n].1), Look { side: Side::Left, ..look }, cw - 6.0); pen.text(m[0], k[1] + 53.0, &t, None, look, c.soft, 1.0); self.hot(pen, k, Act::Keyed(Do::Of(n))); }
        let mut at = y + 104.0; let t = self.tr("แตะปุ่มไหนก็ได้ แล้วเลือกอีโมจิของมัน คำใต้ปุ่มยังอยู่เหมือนเดิม"); at += pen.text(l + 4.0, at, t, None, Look { size: 13.5, lead: 1.42, max: w - 8.0, ..Look::default() }, c.soft, 1.0)[1] + 18.0;
        let own = !bare(&self.house.own.keys.own); let now = self.set_now().id; for card in [false, true] {
            if card { self.over_line(pen, l, &mut at, "มากับบัตร"); } let glass = card && self.glass_here; let some: Vec<usize> = (0..SETS.len()).filter(|k| SETS[*k].card == card).collect();
            at = self.on_a_card(pen, [l, at, w], &mut |a, pen, [l, y, w]| {
                let mut at = y; for (n, k) in some.iter().copied().enumerate() { if n > 0 { a.between(pen, l - 34.0, at, w + 34.0); } let s = &SETS[k]; let on = !own && s.id == now; let r = [l, at, w, 56.0]; a.glow(pen, [l + 2.0, at + 2.0, w - 4.0, 52.0], 12.0); let c = a.tone(); let step = ((w * 0.52) / 5.0).min(38.0); let from = l + w - 40.0 - step * 5.0; a.label(pen, [l + 14.0, at + 18.0, from - l - 20.0], a.tr(s.called), 15.0, on, c.ink); for n in 0..5 { a.key_sign(pen, n, Self::sign_in(s, n), true, [from + step * (n as f32 + 0.5), at + 28.0], 23.0, (c.ink, 1.0)); } if on { pen.icon([l + w - 22.0, at + 28.0], icons::TICK, 18.0, c.ink, 1.0); } else if s.card && !a.on_the_card() { pen.icon([l + w - 22.0, at + 28.0], icons::LOCK, 15.0, c.soft, 1.0); } a.hot(pen, r, Act::Keyed(Do::Set(k))); at += 56.0; }
                if glass { a.between(pen, l - 34.0, at, w + 34.0); let on = a.house.own.keys.glass && a.on_the_card(); at += a.switch(pen, [l, at + 2.0, w], icons::BRUSH, "เมนูกระจกใสของ iPhone", on, Act::Keyed(Do::Glass)) + 4.0; } at
            }); at += 6.0;
        }
        if self.icons_here {
            self.over_line(pen, l, &mut at, "ไอคอนแอป"); let cols = if w > 430.0 { 5 } else { 4 }; let gap = 12.0; let z = ((w - gap * (cols - 1) as f32) / cols as f32).min(84.0).floor(); let step = (w - z) / (cols - 1) as f32; let now = if self.on_the_card() { self.house.own.icon.clone() } else { String::new() };
            for (n, (name, called)) in ICONS.iter().enumerate() {
                let r = [l + step * (n % cols) as f32, at + (z + 34.0) * (n / cols) as f32, z, z]; let round = z * 0.225; let on = *name == now; if on { pen.flat([r[0] - 4.0, r[1] - 4.0, z + 8.0, z + 8.0], bar::solid(c.ink), round + 4.0, 0, 2.0, None); }
                if name.is_empty() { pen.flat(r, bar::solid(BLACK), round, 0, 0.0, None); pen.icon([r[0] + z / 2.0, r[1] + z / 2.0], icons::MARK, z * 0.547, WHITE, 1.0); } else { let p = self.pic(&format!("era/icon_{name}.jpg")); pen.art(r, p, None, round, Fix::default(), None, None); } pen.flat(r, [c.ink[0], c.ink[1], c.ink[2], 0.12], round, 0, 1.0, None); self.glow(pen, r, round);
                // (what comes with the card says so before it is pressed)
                if n > 0 && !self.on_the_card() { let m = [r[0] + z - 13.0, r[1] + z - 13.0]; pen.dot(m, 10.0, [c.paper[0], c.paper[1], c.paper[2]], 1.0); pen.icon(m, icons::LOCK, 11.0, c.ink, 1.0); }
                let look = Look { size: 11.5, side: Side::Centre, bold: on, ..Look::default() }; let t = self.fit(pen, self.tr(called), Look { side: Side::Left, ..look }, step.min(z + 14.0)); pen.text(r[0] + z / 2.0, r[1] + z + 5.0, &t, None, look, if on { c.ink } else { c.soft }, 1.0); self.hot(pen, [r[0] - 4.0, r[1] - 4.0, z + 8.0, z + 30.0], Act::Keyed(Do::Icon(n)));
            } at += (z + 34.0) * ICONS.len().div_ceil(cols) as f32 + 6.0;
        } at
    }
}

// ---- Apple's own glass
/// The five as the system's glass shows them: the shell lays that over the window, for only so it bends what goes on under it (apple/ios/App/Glass.swift).
/// Whatever lies over the bar is painted here, under the glass, so then the shell takes it away and the bar is ours, in the same place and shape.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Bar { pub at: [f32; 4], pub own: [f32; 3], pub dark: bool, pub keys: Vec<Key> }
/// `line`: a sign of ours, as `text::icon` has it; else an emoji, or the name of a picture.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Key { pub line: bool, pub sign: String, pub word: String, pub on: bool, pub down: bool, pub n: u32, pub dot: bool }
impl App {
    /// The bar is one of glass, floating: on a phone whose system has it.
    pub(super) fn glassy(&self) -> bool { self.glass_here && !self.wide() && self.house.own.keys.glass && self.on_the_card() }
    /// Where it floats: as far from the foot as from the sides, as the system's own does.
    pub(super) fn pill(&self) -> [f32; 4] { let e = if self.safe[1] > 0.0 { 21.0 } else { 12.0 }; [e, self.full - e - 60.0, self.w - e * 2.0, 60.0] }
    /// Nothing lies over it.
    fn pill_bare(&self) -> bool { self.over.is_none() && self.menu.is_none() && self.pop.is_none() && self.near.who.is_none() && self.together.ring.is_none() && !self.touch.moves() && !self.picking() && !self.dressing() && self.lift.x < 0.003 && self.keys < 1.0 }
    pub(super) fn pill_drawn(&mut self, pen: &mut Pen, gone: f32) {
        let mut r = self.pill(); r[1] += (self.full - r[1]) * gone; let was = self.hits.len(); let bare = gone < 0.004 && self.pill_bare(); let (c, own) = self.bars_in(); let root = self.root(); let [x, y, w, h] = r; let cw = (w - 8.0) / 5.0; pen.hush(r); self.mark(true, [x + w / 2.0, y + h / 2.0], [w / 2.0, h / 2.0], 0.0, Act::Panel);
        if !bare { self.shade(pen, r, h / 2.0); self.glass(pen, r, &c, 0.72, h / 2.0); } let mut keys = vec![];
        for (k, (p, t, full, line)) in TABS.into_iter().enumerate() {
            let on = p == root; let b = [x + 4.0 + cw * k as f32, y + 4.0, cw, h - 8.0]; let m = b[0] + cw / 2.0; let (n, dot, down) = (self.waiting(p), self.dotted(p), self.pressed() && self.under_mouse(pen, b)); let sign = self.sign_of(k); let t = self.tr(t);
            if bare { let (line, sign) = match sign { Sign::Line => (true, if on { full } else { line }.to_string()), Sign::Emoji(e) => (false, e), Sign::Art(p) => (false, p.into()) }; keys.push(Key { line, sign, word: t.into(), on, down, n, dot: dot && n == 0 }); }
            else { if on { pen.flat(b, [c.ink[0], c.ink[1], c.ink[2], 0.1], b[3] / 2.0, 0, 0.0, None); } let ink = if on { own } else { c.ink }; self.key_sign(pen, k, sign, on, [m, y + 22.0], 24.0, (ink, 1.0)); pen.text(m, y + 36.0, t, None, Look { size: 10.0, bold: true, side: Side::Centre, ..Look::default() }, ink, 1.0); if n > 0 { self.count(pen, [m + 13.0, y + 13.0], n, c.paper); } else if dot { self.dot(pen, [m + 12.0, y + 13.0], c.paper); } }
            self.hot(pen, b, Act::Tab(p));
        }
        if bare { self.pill_now = Some(Bar { at: r, own, dark: self.dark, keys }); } if gone > 0.5 { self.hits.truncate(was); }
    }
    /// Said to the shell whenever it is another than it was.
    pub(super) fn pill_said(&mut self) { let now = self.pill_now.take(); if now != self.pill_told { self.pill_told = now.clone(); self.asks.push(Ask::Bar { bar: now }); } }
    /// The system has such glass.
    pub fn has_glass(&mut self, on: bool) { self.glass_here = on; }
}
