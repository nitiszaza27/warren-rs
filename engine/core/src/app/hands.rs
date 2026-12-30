//! What people write with: the shelf over the place where you write a message (the words you have there, in every way they could be), and
//! how words with marks in them are put on what they stand on. The marks themselves are in words.rs.
use super::{account::About, bar::{on, solid, Slot}, chats::{contrast, hex3}, suit::{Suit, held}, *};
use crate::{words::{self, Air, Flow, COLOURS, LOOKS, MOVES, RAMPS}};
use serde_json::{Value, json}; use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Do { /// the shelf, for what is said there; None: for what is being made
    Open(Option<To>), /// one of the sixteen; none: as everybody writes
    Look(Option<usize>), /// one of those you made; the one you have now is kept, or not any more
    Mine(usize), Keep, More, Face(usize), Colour(usize), Ramp(usize), Move(usize) }
/// Is the shelf open, for what, and the single things under the looks?
#[derive(Default)]
pub(super) struct Shelf { pub open: bool, pub of: Option<To>, pub more: bool, pub bare: HashSet<String> }

const PLATE: [f32; 3] = [124.0, 58.0, 10.0]; const CHIP: f32 = 36.0;
/// So many ways can be kept (shared/markup/style.ts).
const WAYS: usize = 24;
const CALLED: [&str; 7] = ["คลื่น", "เด้ง", "สั่น", "พัง", "ไฟติดๆดับๆ", "กะพริบ", "วิ่ง"];

impl App {
    /// The way one writes belongs to the place it was chosen in and stays there: every conversation, every talk and what one says under a post have
    /// their own, from one thing said to the next; a post and a story have what they were given. Everywhere else one writes as everybody does. None:
    /// what is being made.
    pub(super) fn hand(&self, to: Option<To>) -> &str { if let Some(m) = self.mends.as_ref().filter(|m| Some(m.to) == to) { return &m.hand; } match (to, &self.over) { (Some(to), _) => self.talk_key(to).and_then(|k| self.house.hands.get(&k)).map_or("", String::as_str), (_, Some(over::Over::Make(m))) => &m.hand, _ => "" } }
    fn take_hand(&mut self, new: String) {
        if let Some(m) = self.mends.as_mut().filter(|m| Some(m.to) == self.shelf.of) { m.hand = new; return; }
        match self.shelf.of { Some(to) => if let Some(k) = self.talk_key(to) { if new.is_empty() { self.house.hands.remove(&k); } else { self.house.hands.insert(k, new); } }, None => if let Some(over::Over::Make(m)) = &mut self.over { m.hand = new; } } self.asks.push(Ask::Save);
    }
    /// Before, there was one for all that was said: it stays wherever that was the way you said the last thing. And what was chosen under a post that is not here any more goes.
    pub(super) fn hands_back(&mut self) {
        let old = std::mem::take(&mut self.house.hand); let h = &mut self.house; let last = |t: &[Msg]| !old.is_empty() && t.iter().rev().find(|m| m.me && !m.note && !m.text.is_empty()).is_some_and(|m| m.raw.starts_with(&old));
        let at: Vec<String> = h.rooms.iter().map(|r| (&r.id, &r.talk)).chain(h.groups.iter().map(|g| (&g.id, &g.talk))).filter(|t| last(t.1)).map(|t| format!("talk {}", t.0)).collect(); for k in at { h.hands.entry(k).or_insert_with(|| old.clone()); }
        let posts: HashSet<&str> = h.posts.iter().map(|p| p.id.as_str()).collect(); h.hands.retain(|k, _| k.strip_prefix("note ").is_none_or(|id| posts.contains(id)));
    }
    pub(super) fn hand_deed(&mut self, d: Do) {
        let one = match d {
            Do::Open(to) => { self.shelf.open = !self.shelf.open || self.shelf.of != to; self.shelf.of = to; self.pick_shut(); self.dyeing = false; self.write_quiet(); self.rolls.remove(&Pane::Hands(0)); if self.shelf.open && let Some(n) = LOOKS.iter().position(|l| l.1 == self.hand(to)).map(|n| n + self.house.ways.len()) { self.rolls.insert(Pane::Hands(0), [n as f32 * (PLATE[0] + PLATE[2]), f32::MAX]); } return; }
            Do::Mine(n) => { let new = self.house.ways.get(n).map_or(String::new(), |w| w.1.clone()); let new = if self.hand(self.shelf.of) == new { String::new() } else { new }; return self.take_hand(new); }
            Do::Keep => return self.keep_way(),
            Do::More => { self.shelf.more = !self.shelf.more; return; }
            Do::Look(n) => { let new = n.and_then(|n| LOOKS.get(n)).map_or("", |l| l.1); let new = if self.hand(self.shelf.of) == new { "" } else { new }; return self.take_hand(new.into()); }
            Do::Face(n) => words::faces().nth(n).map(|f| format!("[font={f}]")), Do::Colour(n) => COLOURS.get(n).map(|c| format!("[color={c}]")), Do::Ramp(0) => Some("[rainbow]".into()), Do::Ramp(n) => RAMPS.get(n - 1).map(|c| format!("[grad={c}]")), Do::Move(n) => MOVES.get(n).map(|m| format!("[{m}]")),
        };
        if let Some(one) = one { let new = words::toggled(self.hand(self.shelf.of), &one); self.take_hand(new); }
    }
    /// Is it one somebody made, and kept?
    fn way_kept(&self, way: &str) -> Option<usize> { self.house.ways.iter().position(|w| w.1 == way) }
    fn keep_way(&mut self) {
        let way = self.hand(self.shelf.of).to_string(); if way.is_empty() { return; }
        match self.way_kept(&way) { Some(k) => { self.house.ways.remove(k); } None => { if self.house.ways.len() >= WAYS { return self.tell("เก็บได้ 24 แบบ เอาบางแบบออกก่อน"); } let n = (1..).find(|n| !self.house.ways.iter().any(|w| w.0 == format!("{} {n}", self.tr("แบบที่")))).unwrap_or(1); let name = format!("{} {n}", self.tr("แบบที่")); self.house.ways.insert(0, (name, way)); self.rolls.remove(&Pane::Hands(0)); } }
        self.asks.extend([Ask::Save, Ask::Tick]); self.ways_out();
    }
    /// They are kept with the account, beside what the website keeps there (shared/markup/style.ts).
    fn ways_out(&mut self) { if !self.net.on() { return; } let looks: Vec<Value> = self.house.ways.iter().map(|w| json!({ "name": w.0, "tags": words::tags(&w.1).into_iter().map(|(n, a)| if a.is_empty() { json!({ "effect": n }) } else { json!({ "effect": n, "arg": a }) }).collect::<Vec<_>>() })).collect(); let mut t = self.mine.style.clone(); if !t.is_object() { t = json!({}); } t["looks"] = json!(looks); self.call(net::Want::Desk(super::account::Letter::Settings), "PATCH", "/api/me/settings", Some(json!({ "appTheme": { "textStyle": t } }))); }
    pub(super) fn ways_are(&mut self, theme: &Value) {
        self.mine.style = theme["textStyle"].clone(); let all = theme["textStyle"]["looks"].as_array().cloned().unwrap_or_default();
        self.house.ways = all.iter().filter_map(|l| { let way: String = l["tags"].as_array()?.iter().map(|t| match t["arg"].as_str() { Some(a) => format!("[{}={a}]", t["effect"].as_str().unwrap_or("")), None => format!("[{}]", t["effect"].as_str().unwrap_or("")) }).collect(); words::is_way(&way).then(|| (l["name"].as_str().unwrap_or("").to_string(), way)) }).collect();
    }
    /// What you wrote there, in the hand you have there. Only where something was written: a photo alone wears nothing.
    pub(super) fn in_hand(&self, to: To, text: &str) -> String { let (t, h) = (text.trim(), self.hand(Some(to))); if t.is_empty() || h.is_empty() || !words::is_way(h) { t.into() } else { words::written(h, t) } }

    /// Words with marks, laid out as wide as `look.max`. None: they are plain, or somebody wants them plain. Something short that is written
    /// one way from end to end is said louder.
    pub(super) fn flow(&self, pen: &mut Pen, raw: &str, face: Option<&str>, look: Look, loud: bool) -> Option<(Arc<Flow>, Look)> {
        if raw.is_empty() || self.house.quiet == 2 { return None; } let n = words::plain(raw).chars().filter(|c| !('\u{e31}'..='\u{e4e}').contains(c) || matches!(c, '\u{e32}' | '\u{e33}' | '\u{e40}'..='\u{e46}')).count(); let k = if !loud || !raw.starts_with('[') || !raw.ends_with(']') { 1.0 } else if n <= 9 { 1.7 } else if n <= 20 { 1.32 } else { 1.0 };
        let mut look = Look { size: look.size * k, ..look }; let mut f = pen.kit.ty.flow(raw, face, look); if k > 1.0 && f.hands.len() > 1 { look.size /= k; f = pen.kit.ty.flow(raw, face, look); } Some((f, look))
    }
    /// What somebody said, in the same way; and also when nobody wrote it any way, if there is somebody called in it or an address: those stand out.
    pub(super) fn said_flow(&self, pen: &mut Pen, m: &Msg, calls: &[words::Call], face: Option<&str>, look: Look, loud: bool) -> Option<(Arc<Flow>, Look)> {
        if words::called(&m.text, calls).is_empty() { if !m.raw.is_empty() && self.house.quiet != 2 { return self.flow(pen, &m.raw, face, look, loud); } if !words::leads(&m.text) { return None; } return Some((pen.kit.ty.flow_said(&m.text, false, &[], face, look), look)); }
        let marks = !m.raw.is_empty() && self.house.quiet != 2; Some((pen.kit.ty.flow_said(if marks { &m.raw } else { &m.text }, marks, calls, face, look), look))
    }
    /// Paints them. `on` is what they stand on, and `plate` that whole piece: when they cannot be read there, it gets another ground.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn set_words(&mut self, pen: &mut Pen, (f, look): &(Arc<Flow>, Look), face: Option<&str>, at: [f32; 2], ink: [f32; 3], accent: [f32; 4], plate: Option<impl Into<Plate>>, id: &str) {
        let mut ink = ink; if let Some(p) = plate {
            // (a bubble may be of a colour of its own, as pink as the words: then that is what they have to be read on)
            let p: Plate = p.into(); let paper = paper_of(ink); let lies = pen.lies([p.r[0] + p.r[2] / 2.0, p.r[1] + p.r[3] / 2.0]).filter(|c| contrast(*c, paper) > 1.2).unwrap_or(paper); if let Some(g) = f.ground(lies) { p.lay(pen, solid(g)); ink = on(solid(g)); } }
        // (while they are typed, the field they are typed in lies here)
        let op = 1.0 - self.quill.veil; if op <= 0.0 { return; } let was = pen.op; pen.op *= op;
        let t = if self.house.quiet == 0 && f.moves { self.beat() } else { None }; f.show(pen, at, *look, face, Air { ink, accent: [accent[0], accent[1], accent[2]], t, open: self.shelf.bare.contains(id) }); pen.op = was;
    }
    /// What the words of a field are painted in so that they can be read there: a ground of their own shows under some.
    pub(super) fn typed_ink(&self, pen: &mut Pen, raw: &str, ink: [f32; 3], own: Option<[f32; 3]>) -> [f32; 3] { match pen.kit.ty.flow(raw, None, Look::default()).ground(paper_of(ink)) { Some(g) => own.unwrap_or(on(solid(g))), None => own.unwrap_or(ink) } }
    /// How a field shows words that go out in that way of writing, as far as a field of the system's can: `look` as it is where nobody chose one.
    pub(super) fn typed_as(&self, way: &str, text: &str, look: Look) -> Worn {
        if way.is_empty() || !words::is_way(way) { return Worn { look, face: None, latin: 0.0, ink: None, line: (look.size * look.lead).round(), base: look.size }; }
        // (a place to write in stays about as large as it is; and one line as high, whatever is on it)
        let (t, thai) = (words::typed_in(way, text), words::typed_in(way, "\u{e01}")); let base = look.size * thai.k.clamp(0.87, 1.25) / thai.k; let line = (base * thai.k * thai.lead).round().max((look.size * look.lead).round()); let size = base * t.k;
        Worn { look: Look { size, bold: t.bold, lead: line / size, ..look }, face: t.face, latin: if t.latin == 1.0 { 0.0 } else { t.latin }, ink: t.ink, line, base }
    }
    /// Somewhere to type what goes out in that way of writing: it looks so there too, before anything is in it and while one types.
    pub(super) fn slot_in(&mut self, pen: &mut Pen, s: Slot, way: &str) {
        if way.is_empty() || !words::is_way(way) { return self.slot(pen, s); } let c = self.tone(); let [x, y, w, h] = s.at; let text = self.text(s.id); let look = Look { size: s.size, max: w, ..Look::default() }; let t = self.typed_as(way, &text, look); let none = text.is_empty();
        let raw = words::written(way, if none { s.hint } else { &text }); let mut look = Look { size: t.base, max: if none { f32::INFINITY } else { w }, ..look }; let mut f = pen.kit.ty.flow(&raw, None, look); if none && f.size[0] > w { look.size *= w / f.size[0]; f = pen.kit.ty.flow(&raw, None, look); }
        let paper = paper_of(c.ink); let lies = pen.lies([x + w / 2.0, y + h / 2.0]).filter(|p| contrast(*p, paper) > 1.4).unwrap_or(paper); // (a field of the system's has no line round its letters: without that, too, they have to be read)
        let (night, day) = ([0.045, 0.045, 0.06], [0.98, 0.975, 0.965]); let ground = f.ground(lies).or(t.ink.filter(|i| contrast(*i, lies) < 2.4).map(|i| if contrast(i, night) > contrast(i, day) { night } else { day })); if let Some(g) = ground {
            // (all of the field where there is nothing else on it)
            let (r, round) = if s.hit[0] + s.hit[2] > x + w + 8.0 { (s.hit, 16.0) } else { ([x - 9.0, y - 4.0, w + 4.0, h + 8.0], 13.0) }; pen.flat(r, solid(g), round, 0, 0.0, None); } let ink = ground.map_or([c.ink[0], c.ink[1], c.ink[2]], |g| on(solid(g)));
        if none || !self.typed_here(s.id) { let was = pen.op; if none { pen.op *= 0.6; } /* (on the line it will have while one types) */ let y = match t.face { Some(face) => y + pen.base(if none { s.hint } else { &text }, face, t.look) - f.first(), None => y }; f.show(pen, [x, y.round()], look, None, Air { ink, accent: c.ink, t: None, open: true }); pen.op = was; }
        if self.hints.get(s.id).is_none_or(|h| h.0 != s.hint) { self.hints.insert(s.id, (s.hint.into(), s.secret)); } self.hot(pen, s.hit, Act::Type(s.id));
        let mut f = Field { id: s.id.into(), x, y, w, h, text, size: t.look.size, ink: t.ink.unwrap_or(ink), face: t.face.unwrap_or_default().into(), bold: t.look.bold, lead: t.look.lead, latin: t.latin, lines: s.lines, secret: s.secret, ..Field::default() }; f.cut(pen.clip[1], pen.clip[3]); self.offer(s.id, f);
    }
    /// What is hidden in it opens when it is pressed.
    pub(super) fn veiled(&mut self, pen: &mut Pen, f: &Flow, id: &str, r: [f32; 4], a: About) { if f.hides && !self.shelf.bare.contains(id) { self.hot(pen, r, Act::Bare(a)); } }
    pub(super) fn bare(&mut self, a: About) { let id = match a { About::Said(to, k) => self.house.talk(to).get(k).map(|m| m.id.clone()), About::Note(k, m) => self.house.posts.get(k).and_then(|p| p.notes.get(m)).map(|n| n.id.clone()), About::Post(k) => self.house.posts.get(k).map(|p| p.id.clone()), _ => None }; if let Some(id) = id { self.shelf.bare.insert(id); } }

    /// The door to the shelf, in the place where you write: two letters, in the hand you have.
    pub(super) fn aa(&mut self, pen: &mut Pen, to: Option<To>, c: [f32; 2], paper: [f32; 4]) {
        let k = self.tone(); let hand = self.hand(to).to_string(); let open = self.shelf.open && self.shelf.of == to; let r = [c[0] - 17.0, c[1] - 17.0, 34.0, 34.0]; if open { pen.flat(r, solid(k.ink), 17.0, 0, 0.0, None); }
        // (what it is written in, and its colour: nothing that moves, and only where it can be seen)
        let ink = if open { [k.paper[0], k.paper[1], k.paper[2]] } else { k.soft }; let worn = (!hand.is_empty()).then(|| pen.kit.ty.flow(&words::written(&hand, "Aa"), None, Look { size: 15.0, ..Look::default() })); let on = if open { [k.ink[0], k.ink[1], k.ink[2]] } else { [paper[0], paper[1], paper[2]] };
        match worn { Some(f) => { if let Some(g) = f.ground(on) { pen.flat(r, solid(g), 17.0, 0, 0.0, None); } let z = (26.0 / f.size[0].max(1.0)).min(1.0) * 15.0; let f = pen.kit.ty.flow(&words::written(&hand, "Aa"), None, Look { size: z, ..Look::default() }); f.show(pen, [c[0] - f.size[0] / 2.0, c[1] - f.size[1] / 2.0], Look { size: z, ..Look::default() }, None, Air { ink, accent: k.ink, t: None, open: true }); } None => pen.icon(c, icons::FONT, 21.0, ink, 1.0) }
        self.hot(pen, r, Act::Hand(Do::Open(to)));
    }
    /// The shelf, lying on the composer whose top is `foot`. Gives back its own top. `to`: whom one talks with there, when it is a talk.
    pub(super) fn shelf_of(&mut self, pen: &mut Pen, to: Option<To>, id: &str, s: Option<&Suit>, [x, w]: [f32; 2], foot: f32, roof: f32) -> f32 {
        if !self.shelf.open || self.shelf.of != to { return foot; } let c = self.tone(); let more = self.shelf.more; let [pw, ph, gap] = PLATE; let rows = if more { 3.0 * (CHIP + 10.0) + 4.0 } else { 0.0 }; let h = (44.0 + ph + 14.0 + rows).min(foot - roof - 40.0); let y = foot - h; if h < 90.0 { return foot; }
        pen.flat([x, y, w, h], c.paper, 0.0, 0, 0.0, None); pen.flat([x, y, w, 1.0], c.line, 0.0, 0, 0.0, None); self.hot(pen, [x, y, w, h], Act::Panel); pen.text(x + 18.0, y + 13.0, self.tr("เขียนแบบไหน"), None, Look { size: 13.5, bold: true, ..Look::default() }, c.ink, 1.0);
        let t = self.tr(if more { "แค่สำเร็จรูป" } else { "ผสมเอง" }); let look = Look { size: 13.0, bold: true, ..Look::default() }; let tw = pen.kit.ty.measure(t, None, look).0; let b = [x + w - tw - 40.0, y + 7.0, tw + 26.0, 28.0]; pen.flat(b, if more { solid(c.ink) } else { c.lift }, 14.0, 0, 0.0, None); pen.text(b[0] + 13.0, b[1] + 5.0, t, None, look, if more { [c.paper[0], c.paper[1], c.paper[2]] } else { c.ink }, 1.0); self.hot(pen, b, Act::Hand(Do::More));
        let hand = self.hand(to).to_string(); let kept = self.way_kept(&hand); if !hand.is_empty() && !LOOKS.iter().any(|l| l.1 == hand) { let t = self.tr(if kept.is_some() { "เลิกเก็บ" } else { "เก็บไว้ใช้อีก" }); let tw = pen.kit.ty.measure(t, None, look).0; let r = [b[0] - tw - 34.0, b[1], tw + 26.0, 28.0]; pen.flat(r, c.lift, 14.0, 0, 0.0, None); pen.text(r[0] + 13.0, r[1] + 5.0, t, None, look, c.ink, 1.0); self.hot(pen, r, Act::Hand(Do::Keep)); } let mine = self.text(id).trim().replace('\n', " "); let said: String = if mine.is_empty() { self.tr("คิดถึงว่ะ").into() } else { words::plain(&mine).chars().take(16).collect() }; let accent = s.map_or_else(|| self.accent(to.unwrap_or(To::One(0))), |s| self.cloth(s).accent);
        let clip = held(pen, [x, y, w, h]); let top = y + 42.0; let row = [x, top - 4.0, w, ph + 12.0]; self.hot(pen, row, Act::Pane(Pane::Hands(0))); // (one's own come before those there are for everybody)
        let ways: Vec<(String, Do)> = std::iter::once((String::new(), Do::Look(None))).chain(self.house.ways.iter().enumerate().map(|(n, w)| (w.1.clone(), Do::Mine(n)))).chain(LOOKS.iter().enumerate().map(|(n, l)| (l.1.to_string(), Do::Look(Some(n))))).collect(); let slid = self.roll(Pane::Hands(0), ways.len() as f32 * (pw + gap) - gap + 36.0 - w);
        for (n, (way, act)) in ways.iter().enumerate() {
            let r = [(x + 18.0 + n as f32 * (pw + gap) - slid).round(), top, pw, ph]; if r[0] > x + w || r[0] + pw < x { continue; } let on = hand == *way; let kept = pen.clip;
            self.word(pen, way, &said, r, 12.0, accent, 22.0); pen.clip = kept; if on { pen.flat([r[0] - 3.5, r[1] - 3.5, pw + 7.0, ph + 7.0], solid(c.ink), 15.0, 0, 2.0, None); } self.hot(pen, [r[0] - gap / 2.0, r[1] - 4.0, pw + gap, ph + 8.0], Act::Hand(*act));
        }
        if more {
            // one thing at a time: the letters, the colour, how it moves
            let mut at = top + ph + 14.0; let faces: Vec<&'static str> = words::faces().collect(); let short: String = if mine.is_empty() { format!("Aa {}", char::from_u32(0xe01).unwrap_or_default()) } else { words::plain(&mine).chars().take(5).collect() };
            for k in 1..=3u8 {
                if at + CHIP > foot { break; } let wide = match k { 1 => 74.0, 2 => CHIP + 6.0, _ => 86.0 }; let n = match k { 1 => faces.len(), 2 => COLOURS.len() + RAMPS.len() + 1, _ => MOVES.len() }; self.hot(pen, [x, at - 4.0, w, CHIP + 8.0], Act::Pane(Pane::Hands(k))); let slid = self.roll(Pane::Hands(k), n as f32 * (wide + 8.0) - 8.0 + 36.0 - w);
                for i in 0..n {
                    let r = [(x + 18.0 + i as f32 * (wide + 8.0) - slid).round(), at, wide, CHIP]; if r[0] > x + w || r[0] + wide < x { continue; } let kept = pen.clip;
                    let (one, act) = match k { 1 => (format!("[font={}]", faces[i]), Do::Face(i)), 2 if i <= RAMPS.len() => (if i == 0 { "[rainbow]".into() } else { format!("[grad={}]", RAMPS[i - 1]) }, Do::Ramp(i)), 2 => { let i = i - RAMPS.len() - 1; (format!("[color={}]", COLOURS[i]), Do::Colour(i)) } _ => (format!("[{}]", MOVES[i]), Do::Move(i)) }; let on = words::wears(&hand, &one);
                    if k == 2 { let d = [r[0] + 5.0, at + 2.0, 32.0, 32.0]; let c = |t: &str| words::colour(t).unwrap_or_default(); if let Do::Ramp(i) = act { let v: Vec<[f32; 3]> = if i == 0 { [0xff2e88, 0xffc400, 0x39ff88, 0x5b8cff].map(hex3).to_vec() } else { RAMPS[i - 1].split(',').map(c).collect() }; let four = [v[0], v[(v.len() - 1).min(1)], v[(v.len() - 1).min(2)], v[v.len() - 1]]; pen.ramp(d, four, [0.0, 0.4, 0.7, 1.0], [1.0, 0.0], 16.0, None); } else if let Do::Colour(i) = act { pen.flat(d, solid(c(COLOURS[i])), 16.0, 0, 0.0, None); } pen.flat(d, self.tone().line, 16.0, 0, 1.0, None); if on { pen.flat([d[0] - 3.5, d[1] - 3.5, 39.0, 39.0], solid(self.tone().ink), 19.5, 0, 2.0, None); } }
                    else { let t = if k == 1 { short.clone() } else { self.tr(CALLED[i]).to_string() }; self.word(pen, &one, &t, r, 18.0, accent, 15.0); if on { pen.flat([r[0] - 2.5, r[1] - 2.5, wide + 5.0, CHIP + 5.0], solid(c.ink), 20.0, 0, 2.0, None); } }
                    pen.clip = kept; self.hot(pen, [r[0] - 4.0, at - 4.0, wide + 8.0, CHIP + 8.0], Act::Hand(act));
                }
                at += CHIP + 10.0;
            }
        }
        pen.clip = clip; y
    }
    /// `t` written one way in the middle of a plate, as large as it fits; the plate is of what it can be read on.
    #[allow(clippy::too_many_arguments)]
    fn word(&mut self, pen: &mut Pen, way: &str, t: &str, r: [f32; 4], round: f32, accent: [f32; 4], size: f32) {
        let c = self.tone(); let raw = words::written(way, t); let one = Look { size, ..Look::default() }; let long = pen.kit.ty.flow(&raw, None, one).size[0].max(1.0); let look = Look { size: (size * ((r[2] - 18.0) / long).min(1.0)).max(8.0), ..one }; let f = pen.kit.ty.flow(&raw, None, look);
        let lift = [c.lift[0], c.lift[1], c.lift[2]]; let g = f.ground(lift); pen.flat(r, g.map_or(c.lift, solid), round, 0, 0.0, None); if g.is_some() { pen.flat(r, c.line, round, 0, 1.0, None); } let ink = g.map_or(c.ink, |g| on(solid(g))); let _ = held(pen, [r[0] + 3.0, r[1], r[2] - 6.0, r[3]]);
        let t = if self.house.quiet == 0 { self.beat() } else { None }; f.show(pen, [(r[0] + (r[2] - f.size[0]) / 2.0).max(r[0] + 6.0), r[1] + (r[3] - f.size[1]) / 2.0], look, None, Air { ink, accent: [accent[0], accent[1], accent[2]], t, open: true });
    }
    /// What each is called, for whoever listens.
    pub(super) fn hand_said(&self, d: Do) -> String {
        match d { Do::Mine(n) => self.house.ways.get(n).map_or(String::new(), |w| w.0.clone()), Do::Keep => self.tr(if self.way_kept(self.hand(self.shelf.of)).is_some() { "เลิกเก็บ" } else { "เก็บไว้ใช้อีก" }).into(), Do::Open(_) => self.tr("แบบตัวหนังสือ").into(), Do::Look(None) => self.tr("ธรรมดา").into(), Do::Look(Some(n)) => self.tr(LOOKS[n.min(15)].0).into(), Do::More => self.tr(if self.shelf.more { "แค่สำเร็จรูป" } else { "ผสมเอง" }).into(), Do::Face(n) => format!("{} {}", self.tr("ฟอนต์"), words::faces().nth(n).unwrap_or_default()), Do::Colour(n) => format!("{} {}", self.tr("สี"), COLOURS[n.min(15)]), Do::Ramp(0) => self.tr("สายรุ้ง").into(), Do::Ramp(n) => format!("{} {n}", self.tr("ไล่สี")), Do::Move(n) => self.tr(CALLED[n.min(6)]).into() }
    }
}
/// What a field wears: its letters, their colour, how high a line of them is; `base`: the size the words have there before the way they are written makes them larger or smaller.
pub(super) struct Worn { pub look: Look, pub face: Option<&'static str>, latin: f32, ink: Option<[f32; 3]>, pub line: f32, base: f32 }
/// Another ground under what was written: exactly as large, and with the same corners, as what it lies on.
#[derive(Clone, Copy)]
pub(super) struct Plate { pub r: [f32; 4], pub round: f32, /// corners that are not round at all, as `Pen::flat` counts them
    pub sq: u32, /// a side of it where corners are tighter: its left edge there, above, below
    pub tight: Option<(f32, bool, bool)> }
impl From<([f32; 4], f32)> for Plate { fn from((r, round): ([f32; 4], f32)) -> Plate { Plate { r, round, sq: 0, tight: None } } }
impl Plate { fn lay(self, pen: &mut Pen, c: [f32; 4]) { let [_, y, _, h] = self.r; pen.flat(self.r, c, self.round, self.sq, 0.0, None); if let Some((x, above, below)) = self.tight { if above { pen.flat([x, y, 20.0, 20.0], c, 5.0, 0, 0.0, None); } if below { pen.flat([x, y + h - 20.0, 20.0, 20.0], c, 5.0, 0, 0.0, None); } } } }
/// What words of that colour are written on, near enough.
fn paper_of(ink: [f32; 3]) -> [f32; 3] { if ink[0] * 0.3 + ink[1] * 0.59 + ink[2] * 0.11 > 0.5 { [0.1; 3] } else { [0.95; 3] } }
