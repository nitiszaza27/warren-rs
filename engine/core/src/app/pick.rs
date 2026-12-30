//! What is put into what one says without writing it: every emoji there is, and GIFs. One window for both, lying on the foot of whatever it was opened
//! from: over the place where one writes, for a mark under a message, on a story. Which emoji there are, in which order and what they are found by, in
//! Thai and in English, is in emoji.txt (scripts/gen-emoji.mjs). GIFs come from GIPHY through Warren's server, and are shown from where GIPHY keeps them,
//! with its name beside them: those are its rules.
use super::{bar::Slot, net::Want, suit::held, *};
use crate::data::Gif;
use serde_json::Value;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Tab { #[default] Emoji, Gif, /// what else can be put on a story, and nowhere else (`tale_things`)
    Things }
/// Where it goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum For { /// an emoji among the words that are written there; a GIF is said at once
    Talk(To), /// under this message
    Mark(To, usize), /// on the story that is being made
    Tale, /// one of the five keys (keys.rs)
    Key(usize) }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Do { Open(For, Tab), /// one of all there are, one of those used lately; to where a kind of them begins (0: those used lately)
    Put(usize), Late(usize), Kind(usize), /// the colours a hand can have, and choosing one
    Hands, Tone(u8), /// one of the GIFs that are shown; keeps it, or no more; those that are kept, or those that were found
    Gif(usize), Keep(usize), Kept(bool), Again }
/// What was chosen, for whoever puts it somewhere else than into a conversation.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Picked { Emoji(String), Gif(Gif) }

/// One emoji: whether a hand in it can have a colour, and the words it is found by.
pub(super) struct One { pub e: &'static str, tones: bool, th: &'static str, en: &'static str }
struct Kind { called: &'static str, sign: &'static str, from: usize, to: usize }
static ALL: LazyLock<(Vec<One>, Vec<Kind>)> = LazyLock::new(|| {
    let (mut all, mut kinds) = (Vec::with_capacity(1900), Vec::<Kind>::new());
    for l in include_str!("../emoji.txt").lines() {
        if let Some(k) = l.strip_prefix('#').filter(|k| k.chars().all(|c| c.is_ascii_lowercase())) { if let Some(o) = kinds.last_mut() { o.to = all.len(); } let (called, sign) = match k { "faces" => ("หน้ากับหัวใจ", "😀"), "people" => ("คนกับมือ", "👋"), "nature" => ("สัตว์กับธรรมชาติ", "🐶"), "food" => ("ของกิน", "🍓"), "play" => ("เล่นกับฉลอง", "🎈"), "places" => ("ที่เที่ยวกับรถ", "🚗"), "things" => ("สิ่งของ", "💡"), "signs" => ("สัญลักษณ์", "✅"), _ => ("ธง", "🏳️‍🌈") }; kinds.push(Kind { called, sign, from: all.len(), to: 0 }); continue; }
        let Some((e, w)) = l.split_once(' ') else { continue }; let (th, en) = w.split_once('|').unwrap_or((w, "")); let bare = e.strip_suffix('+'); all.push(One { e: bare.unwrap_or(e), tones: bare.is_some(), th, en });
    }
    if let Some(o) = kinds.last_mut() { o.to = all.len(); } (all, kinds)
});
/// With its hand in one of the five colours (0: yellow, as it is).
fn toned(o: &One, tone: u8) -> String { let Some(t) = (o.tones && tone > 0).then(|| char::from_u32(0x1f3fa + u32::from(tone.min(5)))).flatten() else { return o.e.into() }; let mut c = o.e.chars(); let mut s: String = c.next().into_iter().collect(); s.push(t); s.extend(c.filter(|c| *c != '\u{fe0f}')); s }
/// Those it finds, the nearest first: a word that is the same, one that begins so, one that has it in it. Several words are all meant; and Thai has no
/// spaces between its words, so two it knows, one after the other, are two.
fn seek(q: &str) -> Vec<usize> {
    let q = q.trim().trim_matches(':').to_lowercase().replace('_', " "); if q.is_empty() { return vec![]; }
    let near = |o: &One, q: &str| -> u32 { o.th.split(' ').chain(o.en.split(' ')).map(|w| if w == q { 3 } else if w.starts_with(q) { 2 } else if !q.is_ascii() && w.contains(q) { 1 } else { 0 }).max().unwrap_or(0) };
    let find = |q: &str| -> Vec<(u32, usize)> { ALL.0.iter().enumerate().filter_map(|(k, o)| { if o.e == q { return Some((9, k)); } let v: Vec<u32> = q.split_whitespace().map(|q| near(o, q)).collect(); (!v.is_empty() && !v.contains(&0)).then(|| (v.iter().sum(), k)) }).collect() };
    let mut v = find(&q); if v.is_empty() && !q.is_ascii() && !q.contains(' ') { let ends: Vec<usize> = q.char_indices().map(|c| c.0).skip(1).collect(); v = ends.into_iter().rev().map(|i| find(&format!("{} {}", &q[..i], &q[i..]))).find(|v| !v.is_empty()).unwrap_or_default(); }
    // ("crying" is found by "cry")
    if v.is_empty() && let Some(short) = ["ing", "ed", "es", "s"].iter().find_map(|e| q.strip_suffix(e)).filter(|s| s.len() > 2) { v = find(short); }
    // (of two that fit as well, the plain one: a fire, and then a heart on fire)
    v.sort_by_key(|(n, k)| (std::cmp::Reverse(*n), ALL.0[*k].e.contains('\u{200d}'), *k)); v.into_iter().map(|v| v.1).collect()
}

/// So many of those used lately are kept and shown.
const LATELY: usize = 32;
/// And so many GIFs, as on the website.
const KEEPS: usize = 120;
/// How many come at once, and how long nobody has typed before they are asked for.
const PAGE: usize = 24;
const PAUSE: f32 = 0.35;
#[derive(Default)]
pub(super) struct Picker { pub of: Option<For>, tab: Tab, /// the message a mark is for, by its name; those used lately, as they were when it was opened: nothing moves under a finger
    said: String, late: Vec<String>, hands: bool, /// what is looked for, and what was found
    q: String, hits: Vec<usize>, /// the GIFs: what they were found for, whether there are more, and why there are none
    found: Vec<Gif>, sought: Option<String>, end: bool, going: Option<u32>, wrong: Option<&'static str>, kept: bool, typed: Option<f32>, turn: u32, /// how wide it was when it was last drawn
    pub wide: f32 }

impl App {
    /// GIFs are asked for by somebody who has an account, where the server can look for them.
    fn gifs_here(&self, at: For) -> bool { self.net.on() && self.net.gifs && !matches!(at, For::Mark(..) | For::Key(_)) }
    pub(super) fn picking(&self) -> bool { self.pick.of.is_some() }
    pub(super) fn pick_shut(&mut self) { if self.pick.of.take().is_none() { return; } self.pick.hands = false; for k in ["emoji", "gif"] { self.texts.remove(k); } self.pick.q.clear(); self.pick.hits.clear(); if matches!(self.live, "emoji" | "gif") { self.live = self.field_now(); self.asks.push(if self.wide() { Ask::Focus } else { Ask::Blur }); } }
    pub(super) fn pick_deed(&mut self, d: Do) {
        match d {
            Do::Open(at, tab) => {
                let tab = match tab { Tab::Gif if !self.gifs_here(at) => Tab::Emoji, Tab::Things if at != For::Tale => Tab::Emoji, t => t }; if self.pick.of == Some(at) { if self.pick.tab == tab { return self.pick_shut(); } } else { self.pick_shut(); }
                (self.shelf.open, self.dyeing, self.pick.hands, self.pick.kept) = (false, false, false, false); self.pick.late = self.house.lately.clone(); self.pick.said = if let For::Mark(to, k) = at { self.house.talk(to).get(k).map(|m| m.id.clone()).unwrap_or_default() } else { String::new() }; (self.pick.of, self.pick.tab) = (Some(at), tab); self.rolls.remove(&Pane::Picks(tab));
                // (with keys, one looks for it at once; on a phone they come up when the place for it is pressed)
                self.live = if tab == Tab::Gif { "gif" } else { "emoji" }; self.asks.push(if self.wide() && tab != Tab::Things { Ask::Focus } else { Ask::Blur }); if tab == Tab::Gif && self.pick.sought.is_none() { self.gifs(false); }
            }
            Do::Put(k) => if let Some(o) = ALL.0.get(k) { let e = toned(o, self.house.tone); self.put_emoji(e); },
            Do::Late(k) => if let Some(e) = self.pick.late.get(k).cloned() { self.put_emoji(e); },
            Do::Kind(k) => { let to = self.pick.starts(self.pick_cols(self.pick.width())).get(k).copied().unwrap_or(0.0); self.rolls.entry(Pane::Picks(Tab::Emoji)).or_insert([0.0, f32::MAX])[0] = to; self.fling = None; }
            Do::Hands => self.pick.hands ^= true, Do::Tone(t) => { self.house.tone = t.min(5); self.pick.hands = false; self.asks.push(Ask::Save); }
            Do::Gif(k) => if let Some(g) = self.gifs_shown().get(k).cloned() { self.put_gif(g); },
            Do::Keep(k) => if let Some(g) = self.gifs_shown().get(k).cloned() { let v = &mut self.house.gifs; match v.iter().position(|o| o.id == g.id) { Some(n) => { v.remove(n); } None => { v.insert(0, g); v.truncate(KEEPS); } } self.asks.extend([Ask::Save, Ask::Tick]); },
            Do::Kept(on) => { self.pick.kept = on; self.rolls.remove(&Pane::Picks(Tab::Gif)); } Do::Again => { self.pick.wrong = None; self.gifs(false); }
        }
    }
    fn gifs_shown(&self) -> &[Gif] { if self.pick.kept { &self.house.gifs } else { &self.pick.found } }
    fn put_emoji(&mut self, e: String) {
        let v = &mut self.house.lately; v.retain(|o| *o != e); v.insert(0, e.clone()); v.truncate(LATELY); self.asks.push(Ask::Save);
        match self.pick.of {
            Some(For::Talk(to)) => { self.drafts.entry(to).or_default().push_str(&e); self.scribbled = Some(self.time); self.web.rev += 1; self.net_writing(to);
                // (one goes on writing: what is typed now is said, and Return sends it. The window stays, somebody may want three of them)
                if self.live == "emoji" { self.texts.remove("emoji"); self.pick.q.clear(); self.live = self.field_of(to); self.asks.push(if self.wide() { Ask::Focus } else { Ask::Blur }); } }
            Some(For::Mark(to, _)) => { let k = self.house.talk(to).iter().position(|m| m.id == self.pick.said); self.pick_shut(); if let Some(k) = k { self.mark_with(to, k, Some(e)); } }
            Some(For::Tale) => { self.pick_shut(); self.picked_for_tale(Picked::Emoji(e)); } Some(For::Key(n)) => self.key_picked(n, e), None => {}
        }
    }
    fn put_gif(&mut self, g: Gif) {
        match self.pick.of { Some(For::Talk(to)) => { if self.slowed(to) > 0 { return; } if let To::Under(_) = to && !self.may_say_under(to, &g.url) { return; } self.pick_shut(); self.said_slow(to); self.utter(to, String::new(), Some(clip::of_gif(&g)), None); } Some(For::Tale) => { self.pick_shut(); self.picked_for_tale(Picked::Gif(g)); } _ => {} }
    }

    // ---- looking for them
    /// Something was typed in one of its two fields.
    pub(super) fn pick_typed(&mut self, id: &str) { if id == "gif" { self.pick.typed = Some(self.time); self.pick.kept = false; } else { self.pick.q = self.text("emoji"); self.pick.hits = seek(&self.pick.q); } self.rolls.remove(&Pane::Picks(if id == "gif" { Tab::Gif } else { Tab::Emoji })); }
    /// Return: the first that was found.
    pub(super) fn pick_enter(&mut self, id: &str) { if id == "emoji" && let Some(k) = self.pick.hits.first().copied() { self.pick_deed(Do::Put(k)); } else { self.asks.push(Ask::Blur); } }
    pub(super) fn pick_tick(&mut self) { if self.pick.typed.is_some_and(|t| self.time - t >= PAUSE) { self.pick.typed = None; if self.pick.sought.as_deref() != Some(self.text("gif").trim()) { self.gifs(false); } } }
    /// Asks for GIFs: what is typed, or what everybody sends now. `more`: those after the ones that are here.
    fn gifs(&mut self, more: bool) {
        if !self.net.on() || more && (self.pick.end || self.pick.going.is_some() || self.pick.wrong.is_some()) { return; } let q: String = self.text("gif").split_whitespace().collect::<Vec<_>>().join(" ").chars().take(50).collect();
        if !more { self.pick.found.clear(); (self.pick.end, self.pick.wrong) = (false, None); self.pick.sought = Some(q.clone()); } self.pick.turn += 1; let (turn, from) = (self.pick.turn, self.pick.found.len()); self.pick.going = Some(turn);
        self.call(Want::Gifs(turn), "GET", &if q.is_empty() { format!("/api/gifs/trending?limit={PAGE}&offset={from}") } else { format!("/api/gifs/search?q={}&limit={PAGE}&offset={from}", net::encode(&q)) }, None);
    }
    pub(super) fn gifs_came(&mut self, turn: u32, status: u32, v: &Value) {
        // (an answer to what nobody looks for any more)
        if self.pick.going != Some(turn) { return; } self.pick.going = None;
        if !(200..300).contains(&status) { self.pick.wrong = Some(if status == 0 { "ต่อเน็ตไม่ได้ กดเพื่อลองใหม่" } else { "ตอนนี้หา GIF ไม่ได้ กดเพื่อลองใหม่" }); return; } if v["configured"] == false { self.pick.wrong = Some("ตอนนี้ยังหา GIF ไม่ได้"); self.pick.end = true; return; }
        let new: Vec<Gif> = v["results"].as_array().into_iter().flatten().filter_map(|g| serde_json::from_value(g.clone()).ok()).filter(|g: &Gif| clip::giphy(&g.url) && g.w > 0 && g.h > 0).collect(); self.pick.end = new.is_empty(); for g in new { if !self.pick.found.iter().any(|o| o.id == g.id) { self.pick.found.push(g); } }
    }

    // ---- the window
    pub(super) fn picks_apart(w: f32) -> bool { w >= 600.0 }
    fn pick_cols(&self, w: f32) -> usize { ((w - 16.0) / 43.0).floor().clamp(6.0, 9.0) as usize }
    /// The window over the foot of whatever it was opened from, whose top is `foot`; it stays below `roof`. Gives back its own top, and `foot` when it is shut,
    /// open for something else, or stands by itself: where there is room for that (`picks_apart`) it lies over everything, and is drawn after it.
    pub(super) fn pick_over(&mut self, pen: &mut Pen, at: For, [x, w]: [f32; 2], foot: f32, roof: f32) -> f32 {
        if self.pick.of != Some(at) { return foot; } let c = self.tone(); let apart = Self::picks_apart(w); let h = if apart { (foot - roof - 16.0).min(420.0) } else { (foot - roof - 48.0).min(352.0) }; if h < 140.0 { return foot; }
        let r = if apart { [x + w - 380.0, foot - h - 8.0, 368.0, h] } else { [x, foot - h, w, h] }; let clip = if apart { std::mem::replace(&mut pen.clip, [0.0, self.top, self.w, self.full]) } else { held(pen, r) }; let [x, y, w, h] = r;
        if apart { self.shade(pen, r, 16.0); pen.flat(r, c.paper, 16.0, 0, 0.0, None); pen.flat(r, c.line, 16.0, 0, 1.0, None); } else { pen.flat(r, c.paper, 0.0, 0, 0.0, None); pen.flat([x, y, w, 1.0], c.line, 0.0, 0, 0.0, None); } self.hot(pen, r, Act::Panel);
        // the two of them, what one looks for, and the way out
        let mut lx = x + 12.0; let tab = self.pick.tab; let tabs: Vec<(&'static str, Tab)> = [("อีโมจิ", Tab::Emoji), ("GIF", Tab::Gif), ("สติกเกอร์", Tab::Things)].into_iter().filter(|t| match t.1 { Tab::Emoji => true, Tab::Gif => self.gifs_here(at), Tab::Things => at == For::Tale }).collect(); if tabs.len() > 1 { for (t, k) in tabs { let t = self.tr(t); let tw = self.long(pen, t, 13.5, true) + 24.0; let b = [lx, y + 9.0, tw, 32.0]; if tab == k { pen.flat(b, bar::solid(c.ink), 16.0, 0, 0.0, None); } else { self.glow(pen, b, 16.0); } pen.text(lx + tw / 2.0, y + 15.2, t, None, Look { size: 13.5, bold: true, side: Side::Centre, ..Look::default() }, if tab == k { [c.paper[0], c.paper[1], c.paper[2]] } else { c.soft }, 1.0); if tab != k { self.hot(pen, [b[0], y + 4.0, tw, 42.0], Act::Pick(Do::Open(at, k))); } lx += tw + 4.0; } lx += 4.0; }
        if tab != Tab::Things { let id = if tab == Tab::Gif { "gif" } else { "emoji" }; let end = x + w - 46.0; let some = !self.text(id).is_empty(); pen.flat([lx, y + 9.0, end - lx, 32.0], c.lift, 16.0, 0, 0.0, None); pen.icon([lx + 17.0, y + 25.0], icons::SEARCH, 15.0, c.soft, 1.0); let hint = self.tr(if tab == Tab::Gif { "หาใน GIPHY" } else { "หาอีโมจิ" }); self.slot(pen, Slot { id, at: [lx + 32.0, y + 13.0, end - lx - if some { 64.0 } else { 40.0 }, 24.0], hit: [lx, y + 5.0, end - lx, 40.0], hint, size: 14.5, lines: false, secret: false }); }
        self.knob(pen, [x + w - 25.0, y + 25.0], icons::CLOSE, 18.0, c.soft, Act::Pick(Do::Open(at, tab)));
        let body = [x, y + 48.0, w, h - 48.0 - 40.0]; match tab { Tab::Gif => self.gif_wall(pen, body), Tab::Emoji => self.emoji_wall(pen, body), Tab::Things => self.tale_things(pen, [x, y + 48.0, w, h - 48.0]) }
        pen.clip = clip; if apart { foot } else { y }
    }
    fn emoji_wall(&mut self, pen: &mut Pen, [x, y, w, h]: [f32; 4]) {
        let c = self.tone(); self.pick.wide = w; let cols = self.pick_cols(w); let s = (w - 16.0) / cols as f32; let clip = held(pen, [x, y, w, h]); let pane = Pane::Picks(Tab::Emoji); self.hot(pen, [x, y, w, h], Act::Pane(pane)); let tone = self.house.tone; let seeks = !self.pick.q.trim().is_empty();
        let put = |a: &mut App, pen: &mut Pen, e: &str, n: usize, top: f32, d: Do| { let r = [x + 8.0 + (n % cols) as f32 * s, top + (n / cols) as f32 * s, s, s]; if r[1] > y + h || r[1] + s < y { return; } a.glow(pen, r, 10.0); let up = if a.under_mouse(pen, r) { 1.5 } else { 0.0 }; let z = (s * 0.7).min(31.0) + up * 2.0; pen.face(e, [r[0] + (s - z) / 2.0, r[1] + (s - z) / 2.0], z); a.hot(pen, r, Act::Pick(d)); };
        if seeks {
            let hits = std::mem::take(&mut self.pick.hits); let slid = self.roll(pane, hits.len().div_ceil(cols) as f32 * s + 12.0 - h); if hits.is_empty() { pen.text(x + w / 2.0, y + h * 0.4, self.tr("ไม่เจออีโมจิแบบนั้น"), None, Look { size: 14.0, side: Side::Centre, max: w - 40.0, ..Look::default() }, c.soft, 1.0); }
            for (n, k) in hits.iter().enumerate() { put(self, pen, &toned(&ALL.0[*k], tone), n, y + 2.0 - slid, Do::Put(*k)); } self.pick.hits = hits;
        } else {
            let starts = self.pick.starts(cols); let all = self.pick.tall(cols); let slid = self.roll(pane, all + 8.0 - h); let late = std::mem::take(&mut self.pick.late);
            for (n, from) in starts.iter().enumerate() {
                let many = if n == 0 { late.len() } else { let k = &ALL.1[n - 1]; k.to - k.from }; if many == 0 { continue; } let top = (y + from - slid).round(); if top > y + h || top + HEAD + many.div_ceil(cols) as f32 * s < y { continue; }
                pen.text(x + 16.0, top + 7.0, self.tr(if n == 0 { "ใช้ล่าสุด" } else { ALL.1[n - 1].called }), None, Look { size: 12.5, bold: true, ..Look::default() }, c.soft, 1.0);
                // (only the lines that can be seen: there are two hundred of them)
                let a = (((y - top - HEAD) / s).floor().max(0.0) as usize * cols).min(many); let b = ((((y + h - top - HEAD) / s).ceil().max(0.0) as usize + 1) * cols).min(many); for k in a..b { if n == 0 { put(self, pen, &late[k], k, top + HEAD, Do::Late(k)); } else { let i = ALL.1[n - 1].from + k; put(self, pen, &toned(&ALL.0[i], tone), k, top + HEAD, Do::Put(i)); } }
            }
            self.pick.late = late; pen.clip = clip;
            // the kinds, along the foot; or the colours of a hand
            let foot = y + h; pen.flat([x, foot, w, 1.0], c.line, 0.0, 0, 0.0, None); let now = starts.iter().rposition(|s| *s <= slid + 20.0).unwrap_or(0).max(usize::from(self.pick.late.is_empty())); let six = self.pick.hands; let n = if six { 6 } else { starts.len() + 1 }; /* (with nothing used yet the first of them has no place either) */ let from = usize::from(!six && self.pick.late.is_empty()); let step = (w - 16.0) / (n - from) as f32;
            for k in from..n {
                let m = [x + 8.0 + ((k - from) as f32 + 0.5) * step, foot + 20.5]; let r = [m[0] - 16.0, m[1] - 16.0, 32.0, 32.0]; let hit = [m[0] - step / 2.0, foot + 1.0, step, 39.0]; let hand = One { e: "✋", tones: true, th: "", en: "" };
                if six { if tone as usize == k { pen.flat(r, c.lift, 16.0, 0, 0.0, None); } pen.face(&toned(&hand, k as u8), [m[0] - 11.5, m[1] - 11.5], 23.0); self.hot(pen, hit, Act::Pick(Do::Tone(k as u8))); continue; }
                if k == n - 1 { self.glow(pen, r, 16.0); pen.face(&toned(&hand, tone), [m[0] - 9.5, m[1] - 9.5], 19.0); self.hot(pen, hit, Act::Pick(Do::Hands)); continue; }
                if k == now { pen.flat(r, c.lift, 16.0, 0, 0.0, None); } if k == 0 { pen.icon(m, icons::WAIT, 18.0, if k == now { c.ink } else { c.soft }, 1.0); } else { let was = pen.op; if k != now { pen.op *= 0.55; } pen.face(ALL.1[k - 1].sign, [m[0] - 9.5, m[1] - 9.5], 19.0); pen.op = was; } self.hot(pen, hit, Act::Pick(Do::Kind(k)));
            }
        }
        pen.clip = clip;
    }
    fn gif_wall(&mut self, pen: &mut Pen, [x, y, w, h]: [f32; 4]) {
        let c = self.tone(); let clip = held(pen, [x, y, w, h]); let pane = Pane::Picks(Tab::Gif); self.hot(pen, [x, y, w, h], Act::Pane(pane)); let kept = self.pick.kept; let all: Vec<Gif> = self.gifs_shown().to_vec(); let gap = 6.0; let cw = ((w - 24.0 - gap) / 2.0).floor();
        // two columns, each next one where there is more room
        let mut at = [0f32; 2]; let lies: Vec<[f32; 4]> = all.iter().map(|g| { let k = usize::from(at[1] < at[0]); let gh = (cw * (g.h as f32 / g.w as f32).clamp(0.45, 1.8)).round(); let r = [x + 12.0 + k as f32 * (cw + gap), at[k], cw, gh]; at[k] += gh + gap; r }).collect(); let tall = at[0].max(at[1]); let slid = self.roll(pane, tall + 4.0 - h);
        for (k, (g, r)) in all.iter().zip(lies).enumerate() {
            let r = [r[0], (y + 2.0 + r[1] - slid).round(), r[2], r[3]]; if r[1] > y + h || r[1] + r[3] < y { continue; } let p = self.pic(&clip::of_gif(g)); pen.flat(r, c.lift, 10.0, 0, 0.0, None); pen.art(r, p, None, 10.0, Fix::default(), None, None); self.flick(pen, p, &g.url, r); self.hot(pen, r, Act::Pick(Do::Gif(k)));
            let mine = self.house.gifs.iter().any(|o| o.id == g.id); if mine || !self.wide() || self.under_mouse(pen, r) { let m = [r[0] + r[2] - 18.0, r[1] + 18.0]; pen.flat([m[0] - 13.0, m[1] - 13.0, 26.0, 26.0], [0.0, 0.0, 0.0, 0.45], 13.0, 0, 0.0, None); pen.icon(m, if mine { icons::HEART } else { icons::HEART_LINE }, 15.0, WHITE, 1.0); self.hot(pen, [m[0] - 18.0, m[1] - 18.0, 36.0, 36.0], Act::Pick(Do::Keep(k))); }
        }
        if all.is_empty() {
            let look = Look { size: 14.0, side: Side::Centre, max: w - 48.0, ..Look::default() }; let mid = y + h * 0.4; let wrong = self.pick.wrong.filter(|_| !kept);
            let t = if let Some(t) = wrong { t } else if kept { "กดหัวใจบน GIF ที่ชอบ แล้วจะมาอยู่ตรงนี้" } else if self.pick.going.is_some() || self.pick.typed.is_some() { "กำลังหา" } else { "ไม่เจอ GIF แบบนั้น" };
            let th = pen.text(x + w / 2.0, mid, self.tr(t), None, look, c.soft, 1.0)[1]; if wrong.is_some() && !self.pick.end { self.hot(pen, [x + 24.0, mid - 16.0, w - 48.0, th + 32.0], Act::Pick(Do::Again)); }
        } else if !kept && tall - slid < h * 2.0 { self.gifs(true); }
        pen.clip = clip; let foot = y + h; pen.flat([x, foot, w, 1.0], c.line, 0.0, 0, 0.0, None); let mut lx = x + 12.0;
        for (t, on) in [(self.tr("กำลังฮิต"), false), (self.tr("ที่ชอบ"), true)] { let t = if !on && !self.text("gif").trim().is_empty() { self.tr("ที่เจอ") } else { t }; let tw = self.long(pen, t, 13.0, kept == on) + 20.0; let b = [lx, foot + 6.0, tw, 28.0]; if kept == on { pen.flat(b, c.lift, 14.0, 0, 0.0, None); } pen.text(lx + 10.0, foot + 11.0, t, None, Look { size: 13.0, bold: kept == on, ..Look::default() }, if kept == on { c.ink } else { c.soft }, 1.0); if kept != on { self.hot(pen, [b[0], foot + 1.0, tw, 39.0], Act::Pick(Do::Kept(on))); } lx += tw + 2.0; }
        pen.text(x + w - 16.0, foot + 12.5, "Powered by GIPHY", None, Look { size: 11.5, bold: true, side: Side::Right, ..Look::default() }, c.soft, 1.0);
    }
    /// What each is called, for whoever listens.
    pub(super) fn pick_said(&self, d: Do) -> String {
        let word = |o: &One| { let th = self.lang == crate::say::Lang::Thai; o.th.split(' ').next().filter(|w| th && !w.is_empty()).or(o.en.split(' ').next()).unwrap_or("").to_string() };
        match d {
            Do::Open(at, t) if self.pick.of == Some(at) && self.pick.tab == t => self.tr("ปิดอันนี้").into(), Do::Open(For::Mark(..), _) => self.tr("อีโมจิอื่น").into(), Do::Open(_, Tab::Emoji) => self.tr("อีโมจิ").into(), Do::Open(_, Tab::Gif) => "GIF".into(), Do::Open(_, Tab::Things) => self.tr("สติกเกอร์").into(),
            Do::Put(k) => ALL.0.get(k).map_or(String::new(), |o| format!("{} {}", o.e, word(o))), Do::Late(k) => self.pick.late.get(k).cloned().unwrap_or_default(), Do::Kind(0) => self.tr("ใช้ล่าสุด").into(), Do::Kind(k) => ALL.1.get(k - 1).map_or(String::new(), |k| self.tr(k.called).into()),
            Do::Hands => self.tr("สีมือ").into(), Do::Tone(t) => format!("{} {}", self.tr("สีมือ"), t + 1), Do::Gif(k) => self.gifs_shown().get(k).map_or(String::new(), |g| if g.title.is_empty() { "GIF".into() } else { g.title.clone() }), Do::Keep(k) => self.tr(if self.gifs_shown().get(k).is_some_and(|g| self.house.gifs.iter().any(|o| o.id == g.id)) { "เลิกเก็บ GIF นี้" } else { "เก็บ GIF นี้ไว้" }).into(), Do::Kept(true) => self.tr("ที่ชอบ").into(), Do::Kept(false) => self.tr("กำลังฮิต").into(), Do::Again => self.tr("ลองใหม่").into(),
        }
    }
}
/// How high the name of a kind stands over it.
const HEAD: f32 = 28.0;
impl Picker {
    fn width(&self) -> f32 { self.wide }
    fn high(&self, cols: usize, n: usize) -> f32 { if n == 0 { 0.0 } else { HEAD + n.div_ceil(cols) as f32 * (self.wide - 16.0) / cols as f32 } }
    /// How far down each kind begins: those used lately, then the nine.
    fn starts(&self, cols: usize) -> Vec<f32> { let mut at = 0.0; std::iter::once(self.late.len()).chain(ALL.1.iter().map(|k| k.to - k.from)).map(|n| { let y = at; at += self.high(cols, n); y }).collect() }
    fn tall(&self, cols: usize) -> f32 { std::iter::once(self.late.len()).chain(ALL.1.iter().map(|k| k.to - k.from)).map(|n| self.high(cols, n)).sum() }
}
#[cfg(test)] pub(super) fn found(q: &str) -> Vec<&'static str> { seek(q).into_iter().map(|k| ALL.0[k].e).collect() }
#[cfg(test)] pub(super) fn place(e: &str) -> usize { ALL.0.iter().position(|o| o.e == e).unwrap_or_else(|| panic!("no {e}")) }
#[cfg(test)] pub(super) fn all() -> &'static [One] { &ALL.0 }
