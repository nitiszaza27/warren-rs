//! Words that are written some way: `[font=gothic][color=#c8001e]hi[/color][/font]`, `**loud**`, `||what happens||`. The marks are the
//! website's, letter for letter (shared/markup/index.ts reads them; `tests/fixtures/markup.json` is what it makes of a few hundred), so what
//! is written here looks the same there. Read once, laid out once for a width (`Type::flow`), and painted every frame: some of it moves.
use crate::{pen::{Paint, Pen}, text::{Look, Side, Type}};
use std::sync::Arc;

type Rgb = [f32; 3];
/// How a stretch of words is written.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hand {
    /// a typeface of ours, how much larger or smaller it is set to look as large as the others
    pub face: Option<&'static str>, k: f32, big: f32, pub bold: bool, pub lean: bool, under: bool, strike: bool, pub colour: Option<Rgb>, soft: bool, pub ramp: Vec<Rgb>, rainbow: bool, /// Some(None): in the colour of whoever says it
    pub glow: Option<Option<Rgb>>, pub edge: Option<Rgb>, pub moves: Move, hide: bool, /// 1 among words, 2 lines of it
    code: u8, quote: bool, link: bool, /// somebody is called with it: 1 somebody, 2 whoever reads it
    call: u8,
}
impl Hand {
    /// The typeface it is in where words are in `own`; the heavy one of it when it has one.
    fn family<'a>(&self, own: Option<&'a str>) -> Option<&'a str> { if self.code > 0 { return Some("cousine-700"); } if self.face.is_some() || !(self.bold || self.call > 0) { return self.face.or(own); } own.map(|o| match o { "arimo-400" => "arimo-700", "tinos-400" => "tinos-700", "comic-400" => "comic-700", "dejavu-400" => "dejavu-700", "dejacond-400" => "dejacond-700", "inter-300" | "inter-400" => "inter-700", "sarabun" => "sarabun-700", o => o }) }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Move { #[default] Still, Wave, Bounce, Shake, Glitch, Flicker, Blink, Scroll }
impl Move { /// each letter goes its own way
    fn each(self) -> bool { matches!(self, Move::Wave | Move::Bounce) } }

#[derive(Clone, Debug, PartialEq)]
enum Leaf { Words(String, Hand), /// inside what is hidden?
    Line(bool), /// the small star before (true) or after what sparkles
    Glint(bool, Hand) }

// ---- reading it

const LEVELS: u8 = 8; const TAGS: u8 = 8; const DEEP: u8 = 10;
const NAMES: [&str; 17] = ["color", "rainbow", "blink", "glitch", "wave", "shake", "sparkle", "marquee", "glow", "grad", "spoiler", "small", "font", "big", "outline", "bounce", "flicker"];
const FREE: &str = "\\*_~`|[]:>#-";
/// The website's typefaces for messages, ours for each, and how large ours is set.
const FACES: [(&str, &str, f32); 16] = [("gothic", "unifraktur", 1.14), ("creepy", "creepster", 1.14), ("drip", "nosifer", 0.76), ("script", "pacifico", 0.98), ("love", "greatvibes", 1.34), ("marker", "marker", 1.0), ("bubble", "fredoka", 1.06), ("chunky", "bungee", 0.94), ("y2k", "orbitron", 0.95), ("neon", "monoton", 1.04), ("glitchy", "glitch", 1.0), ("pixel", "press", 0.72), ("typewriter", "elite", 1.02), ("serif", "playfair", 1.06), ("comic", "comic-700", 1.0), ("impact", "anton", 1.12)];
/// What the website calls letters of ours.
pub fn face_name(face: &str) -> Option<&'static str> { FACES.iter().find(|f| f.1 == face).map(|f| f.0) }
/// Names a stretch may have, in the order they are offered.
pub fn faces() -> impl Iterator<Item = &'static str> { FACES.iter().map(|f| f.0) }

/// The marks are gone and nothing else: for a list, a notification, somebody who listens. What is hidden stays hidden.
pub fn plain(t: &str) -> String {
    if !marked(t) { return t.replace("\r\n", "\n").replace('\r', "\n").trim().to_string(); } let mut all = vec![]; Read::new(t).all(&mut all); let mut o = String::new(); let mut quote = 0u8;
    for l in &all { match l {
        Leaf::Line(hidden) => { if !hidden { o.push('\n'); quote = 0; } } Leaf::Glint(..) => {}
        Leaf::Words(t, h) => { let block = if h.quote { 1 } else if h.code == 2 { 2 } else { 0 }; if block != quote && !o.is_empty() && !o.ends_with('\n') { o.push('\n'); } quote = block; if h.hide { if !o.ends_with("▒▒▒▒") { o.push_str("▒▒▒▒"); } } else { o.push_str(t); } }
    } }
    o.trim().to_string()
}
/// Is there anything in it that may be a mark? (Most of what people say has none, and is never looked at twice.)
pub fn marked(t: &str) -> bool { t.contains(['[', '*', '_', '~', '`', '\\']) || t.contains("||") || t.starts_with("> ") || t.contains("\n> ") || t.contains(':') && t.matches(':').count() > 1 }
/// What is kept beside the plain words: the same with its marks, or nothing when it has none that show.
pub fn kept(t: &str) -> String { if !marked(t) { return String::new(); } let mut all = vec![]; Read::new(t).all(&mut all); if all.iter().any(|l| match l { Leaf::Words(_, h) => *h != Hand { k: 1.0, big: 1.0, link: h.link, ..Hand::default() }, Leaf::Glint(..) => true, Leaf::Line(_) => false }) { return t.to_string(); }
    // (what only keeps a sign from being read as a mark has to be there for whoever reads it next)
    let p = plain(t); if plain(&p) != p { t.trim().to_string() } else { String::new() }
}

/// Somebody who is called in what was said: how that stands there (in small letters, without the @), what is shown for it, and whether it is
/// whoever reads this.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Call { pub word: String, pub shown: String, pub you: bool }
/// Where in `t` one of them is called: from its @ to its end, and which. The longest that fits; not inside an address or a longer word.
pub fn called(t: &str, calls: &[Call]) -> Vec<(std::ops::Range<usize>, usize)> {
    let mut v: Vec<(std::ops::Range<usize>, usize)> = vec![]; if calls.is_empty() { return v; }
    for (at, _) in t.match_indices('@') {
        if t[..at].chars().next_back().is_some_and(|c| is_letter(c) || "_@.".contains(c)) { continue; } let rest = &t[at + 1..];
        let fits = |c: &Call| { let mut r = rest.char_indices(); for w in c.word.chars() { if !r.next().is_some_and(|x| x.1.to_lowercase().eq(std::iter::once(w))) { return None; } } let to = r.next().map_or(rest.len(), |x| x.0); let plain = c.word.chars().next_back().is_some_and(|c| c.is_ascii_alphanumeric() || c == '_'); let next = rest[to..].chars().next(); (!c.word.is_empty() && !(plain && next.is_some_and(|n| n.is_ascii_alphanumeric() || n == '_'))).then_some(to) };
        if let Some((n, to)) = calls.iter().enumerate().filter_map(|(n, c)| fits(c).map(|to| (n, to))).max_by_key(|x| x.1) { v.push((at..at + 1 + to, n)); }
    } v
}
/// Is there an address in it? (Then it is laid out with that standing out, also where nobody wrote any mark.)
pub fn leads(t: &str) -> bool { t.contains("http://") || t.contains("https://") }

struct Read { c: Vec<char>, tags: u8 }
impl Read {
    fn new(t: &str) -> Read { Read { c: t.replace("\r\n", "\n").replace('\r', "\n").chars().take(10_000).collect(), tags: 0 } }
    /// Only what is an address, and where a line ends: for words that are as they stand.
    fn bare(self, out: &mut Vec<Leaf>) {
        let h = Hand { k: 1.0, big: 1.0, ..Hand::default() }; let n = self.c.len(); let mut i = 0;
        while i < n { match self.c[i] { '\n' => { out.push(Leaf::Line(false)); i += 1; } 'h' | 'H' if let Some(e) = self.url(i, 0, n) => { say(out, self.c[i..e].iter().collect(), &Hand { link: true, ..h.clone() }); i = e; } c => { say(out, c.into(), &h); i += 1; } } }
    }
    fn all(mut self, out: &mut Vec<Leaf>) {
        let hand = Hand { k: 1.0, big: 1.0, ..Hand::default() }; let (mut from, mut i) = (0, 0); let n = self.c.len();
        while i < n {
            let Some(j) = self.find(i, "```") else { break };
            let Some((end, text)) = self.fence(j) else { i = j + 3; continue };
            let to = if j > from && self.c[j - 1] == '\n' { j - 1 } else { j }; self.blocks(from, to, &hand, out); fresh(out);
            for (k, l) in text.split('\n').enumerate() { if k > 0 { out.push(Leaf::Line(false)); } out.push(Leaf::Words(l.into(), Hand { code: 2, ..hand.clone() })); }
            i = if self.c.get(end) == Some(&'\n') { end + 1 } else { end }; from = i; if i < n { out.push(Leaf::Line(false)); }
        }
        self.blocks(from, n, &hand, out);
    }
    fn find(&self, from: usize, what: &str) -> Option<usize> { let w: Vec<char> = what.chars().collect(); (from..(self.c.len() + 1).saturating_sub(w.len())).find(|i| self.c[*i..].starts_with(&w)) }
    fn fence(&self, j: usize) -> Option<(usize, String)> {
        let k = self.find(j + 3, "```")?; let body: String = self.c[j + 3..k].iter().collect(); let mut b = body.as_str(); let mut lang = false;
        if let Some((l, rest)) = b.split_once('\n') && (1..=20).contains(&l.len()) && l.chars().all(|c| c.is_ascii_alphanumeric() || "_+#.-".contains(c)) { (b, lang) = (rest, true); } else if let Some(r) = b.strip_prefix('\n') { b = r; }
        let b = b.strip_suffix('\n').unwrap_or(b); if b.trim().is_empty() && !lang { return None; } Some((k + 3, b.to_string()))
    }
    fn blocks(&mut self, from: usize, to: usize, hand: &Hand, out: &mut Vec<Leaf>) {
        if from >= to { return; } let all: String = self.c[from..to].iter().collect(); let quoted = |l: &str| l == ">" || l.starts_with("> "); let lines: Vec<&str> = all.split('\n').collect(); let mut at = 0;
        while at < lines.len() {
            let q = quoted(lines[at]); let end = (at..lines.len()).find(|k| quoted(lines[*k]) != q).unwrap_or(lines.len());
            let text = lines[at..end].iter().map(|l| if q { l.get(2..).unwrap_or("") } else { l }).collect::<Vec<_>>().join("\n"); if at > 0 { fresh(out); }
            let c: Vec<char> = text.chars().collect(); let mut r = Read { c, tags: self.tags }; let n = r.c.len(); r.inline(0, n, &Hand { quote: q, ..hand.clone() }, 0, u8::from(q), out); self.tags = r.tags; at = end;
        }
    }
    /// How often the letter at `i` stands there in a row.
    fn run(&self, i: usize, end: usize) -> usize { self.c[i..end].iter().take_while(|c| **c == self.c[i]).count() }
    fn space(&self, i: usize, from: usize, end: usize) -> bool { i < from || i >= end || self.c[i].is_whitespace() || self.c[i] == '\u{feff}' }
    fn letter(&self, i: usize, from: usize, end: usize) -> bool { i >= from && i < end && is_letter(self.c[i]) }
    fn code(&self, i: usize, end: usize) -> Option<(usize, String)> {
        let n = self.run(i, end); if n > 2 { return None; } let mut k = i + n;
        while k < end { let j = (k..end).find(|j| self.c[*j] == '`')?; let r = self.run(j, end); if r == n { let t: String = self.c[i + n..j].iter().collect(); let t = if n == 2 && t.chars().count() > 2 && t.starts_with(' ') && t.ends_with(' ') { t[1..t.len() - 1].to_string() } else { t }; return (!t.is_empty()).then_some((j + n, t)); } k = j + r; } None
    }
    fn url(&self, i: usize, from: usize, end: usize) -> Option<usize> {
        if i > from && (self.letter(i - 1, from, end) || self.c[i - 1] == '/') { return None; } let head: String = self.c[i..end.min(i + 8)].iter().collect::<String>().to_ascii_lowercase(); let n = if head.starts_with("https://") { 8 } else if head.starts_with("http://") { 7 } else { return None };
        let mut to = i + n + self.c[i + n..end.min(i + 2048)].iter().take_while(|c| !c.is_whitespace() && !"<>\"'`[]{}".contains(**c)).count(); if to == i + n { return None; }
        while to > i { let l = self.c[to - 1]; let of = |k: char| self.c[i..to].iter().filter(|c| **c == k).count(); if ".,!?:;'\"*_~|".contains(l) || l == ')' && of('(') < of(')') { to -= 1; } else { break; } }
        let host: String = self.c[(i + n).min(to)..to].iter().take_while(|c| !matches!(c, '/' | '?' | '#')).collect(); (to - i > 8 && !host.trim_start_matches(':').is_empty()).then_some(to)
    }
    /// What is read as one thing whatever stands in it: where it ends.
    fn atom(&self, k: usize, from: usize, end: usize) -> Option<usize> {
        match self.c[k] { '\\' if k + 1 < end && FREE.contains(self.c[k + 1]) => Some(k + 2), '`' => Some(self.code(k, end).map_or_else(|| k + self.run(k, end), |m| m.0)), 'h' | 'H' => self.url(k, from, end), _ => None }
    }
    fn close(&self, start: usize, from: usize, end: usize, d: char, two: bool) -> Option<(usize, usize)> {
        let mut k = start; while k < end {
            if let Some(n) = self.atom(k, from, end) { k = n; continue; } if self.c[k] != d { k += 1; continue; } let r = self.run(k, end);
            if !self.space(k.wrapping_sub(1), from, end) { if two && r >= 2 { return Some((k + r - 2, k + r)); } if !two && r != 2 { let e = k + r; if d != '_' || !self.letter(e, from, end) { return Some((e - 1, e)); } } } k += r;
        } None
    }
    /// A tag at `k`: does it close, its name, what it says after the "=", and where it ends.
    fn tag(&self, k: usize, end: usize) -> Option<(bool, String, Option<String>, usize)> {
        let mut i = k + 1; let shut = i < end && self.c[i] == '/'; if shut { i += 1; } let a = i; while i < end && i - a < 10 && self.c[i].is_ascii_alphabetic() { i += 1; } if i == a { return None; } let name: String = self.c[a..i].iter().collect::<String>().to_ascii_lowercase();
        let mut arg = None; if i < end && self.c[i] == '=' { let b = i + 1; let mut j = b; while j < end && j - b < 96 && !matches!(self.c[j], ']' | '\n') { j += 1; } if j == b { return None; } arg = Some(self.c[b..j].iter().collect()); i = j; }
        (i < end && self.c[i] == ']').then_some((shut, name, arg, i + 1))
    }
    fn shut(&self, start: usize, from: usize, end: usize, name: &str) -> Option<(usize, usize)> {
        let (mut deep, mut k) = (1, start); while k < end { if let Some(n) = self.atom(k, from, end) { k = n; continue; } if self.c[k] == '[' && let Some((s, n, _, e)) = self.tag(k, end) && n == name { if s { deep -= 1; if deep == 0 { return Some((k, e)); } } else { deep += 1; } k = e; continue; } k += 1; } None
    }
    fn inline(&mut self, from: usize, end: usize, hand: &Hand, tags: u8, depth: u8, out: &mut Vec<Leaf>) {
        let mut buf = String::new(); let mut i = from; let mut failed: Vec<(char, bool, usize)> = vec![];
        macro_rules! flush { () => { if !buf.is_empty() { say(out, std::mem::take(&mut buf), hand); } } }
        while i < end {
            let c = self.c[i]; let nests = depth < DEEP; let may = nests && self.tags < TAGS && tags < LEVELS;
            match c {
                '\\' if i + 1 < end && FREE.contains(self.c[i + 1]) => { buf.push(self.c[i + 1]); i += 2; continue; }
                '\n' => { flush!(); out.push(Leaf::Line(hand.hide)); i += 1; continue; }
                '`' => { if let Some((e, t)) = self.code(i, end) { flush!(); say(out, t, &Hand { code: 1, ..hand.clone() }); i = e; } else { let r = self.run(i, end); buf.extend(&self.c[i..i + r]); i += r; } continue; }
                '[' => if let Some((shut, name, arg, e)) = self.tag(i, end) {
                    if !shut && NAMES.contains(&name.as_str()) && may && let Some(h) = dressed(hand, &name, arg.as_deref()) && let Some((a, b)) = self.shut(e, from, end, &name) {
                        flush!(); self.tags += 1; if name == "spoiler" { say(out, String::new(), &h); } let star = name == "sparkle"; if star { out.push(Leaf::Glint(true, h.clone())); } self.inline(e, a, &h, tags + 1, depth + 1, out); if star { out.push(Leaf::Glint(false, h)); } i = b; continue;
                    }
                    buf.extend(&self.c[i..e]); i = e; continue;
                },
                '|' if i + 1 < end && self.c[i + 1] == '|' => {
                    if may && !self.space(i + 2, from, end) && self.c[i + 2] != '|' && let Some(k) = (i + 3..end.saturating_sub(1)).find(|k| self.c[*k] == '|' && self.c[*k + 1] == '|') { flush!(); self.tags += 1; let h = Hand { hide: true, ..hand.clone() }; say(out, String::new(), &h); self.inline(i + 2, k, &h, tags + 1, depth + 1, out); i = k + 2; continue; }
                    buf.push_str("||"); i += 2; continue;
                }
                '*' | '_' | '~' => {
                    let r = self.run(i, end); let mut done = false;
                    if nests { for (two, open) in [(true, i), (false, i + r - 1)] {
                        if two && r < 2 || !two && (c == '~' || r == 2) { continue; } let s = open + if two { 2 } else { 1 };
                        if self.space(s, from, end) || !two && c == '_' && open > from && self.letter(open - 1, from, end) || failed.iter().any(|f| f.0 == c && f.1 == two && s >= f.2) { continue; }
                        let Some((a, b)) = self.close(s, from, end, c, two) else { failed.push((c, two, s)); continue }; if a <= s { continue; }
                        buf.extend(&self.c[i..open]); flush!(); let mut h = hand.clone(); match (c, two) { ('*', true) => h.bold = true, ('_', true) => h.under = true, ('~', _) => h.strike = true, _ => h.lean = true } self.inline(s, a, &h, tags, depth + 1, out); i = b; done = true; break;
                    } }
                    if !done { buf.extend(&self.c[i..i + r]); i += r; } continue;
                }
                'h' | 'H' => if let Some(e) = self.url(i, from, end) { flush!(); say(out, self.c[i..e].iter().collect(), &Hand { link: true, ..hand.clone() }); i = e; continue; },
                ':' => { let e = i + 1 + self.c[i + 1..end.min(i + 34)].iter().take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '+' | '-')).count(); if e > i + 1 && e - i - 1 <= 32 && e < end && self.c[e] == ':' && let Some(m) = emoji(&self.c[i + 1..e].iter().collect::<String>()) { buf.push_str(m); i = e + 1; continue; } }
                _ => {}
            }
            buf.push(c); i += 1;
        }
        flush!();
    }
}
fn is_letter(c: char) -> bool { c.is_alphanumeric() && !(('\u{e31}'..='\u{e3a}').contains(&c) || ('\u{e47}'..='\u{e4e}').contains(&c)) }
/// A line of its own begins here.
fn fresh(out: &mut Vec<Leaf>) { if !matches!(out.last(), None | Some(Leaf::Line(_))) { out.push(Leaf::Line(false)); } }
fn say(out: &mut Vec<Leaf>, t: String, h: &Hand) { if let Some(Leaf::Words(l, was)) = out.last_mut() && was == h { l.push_str(&t); } else { out.push(Leaf::Words(t, h.clone())); } }
/// The hand it is written in inside a tag; None when what the tag says makes no sense.
fn dressed(h: &Hand, name: &str, arg: Option<&str>) -> Option<Hand> {
    let mut h = h.clone();
    match (name, arg) {
        ("font", Some(a)) => { let a = a.trim(); let low = a.to_ascii_lowercase(); match FACES.iter().find(|f| f.0 == low) { Some(f) => { (h.face, h.k, h.bold) = (Some(f.1), f.2, false); } None if a.starts_with("g:") || a.starts_with("u:") => if let Some(f) = family(&a[2..]) { (h.face, h.k, h.bold) = (Some(f), 1.0, false); }, None => return None } }
        ("color", Some(a)) => { h.colour = Some(colour(a)?); h.ramp.clear(); h.rainbow = false; h.soft = false; }
        ("glow", a) => { let g = match a { Some(a) => Some(colour(a)?), None => None }; h.glow = Some(g); if let Some(g) = g { h.colour = Some(g.map(|v| 1.0 - (1.0 - v) * 0.28)); } }
        ("outline", a) => h.edge = Some(match a { Some(a) => colour(a)?, None => [1.0; 3] }),
        ("grad", Some(a)) => { let all: Vec<Rgb> = commas(a).iter().map(|c| colour(c)).collect::<Option<_>>()?; if !(2..=3).contains(&all.len()) { return None; } h.ramp = all; h.rainbow = false; h.glow = None; }
        ("rainbow", None) => { h.rainbow = true; h.ramp.clear(); h.glow = None; }
        ("big", None) => { h.big *= 1.55; if h.face.is_none() { h.bold = true; } } ("small", None) => { h.big *= 0.75; h.soft = true; }
        ("spoiler", None) => h.hide = true, ("sparkle", None) => if h.glow.is_none() && h.ramp.is_empty() && !h.rainbow { h.glow = Some(None); },
        ("wave", None) => h.moves = Move::Wave, ("bounce", None) => h.moves = Move::Bounce, ("shake", None) => h.moves = Move::Shake, ("glitch", None) => h.moves = Move::Glitch, ("flicker", None) => h.moves = Move::Flicker, ("blink", None) => h.moves = Move::Blink, ("marquee", None) => h.moves = Move::Scroll,
        _ => return None,
    }
    Some(h)
}
/// Any family of Google's can be asked for on the website; here those that came with the app.
fn family(n: &str) -> Option<&'static str> { Some(match n { "Pirata One" => "pirata", "Anton" => "anton", "Monoton" => "monoton", "Silkscreen" => "silkscreen", "Kanit" => "kanit", "Charm" => "charm", "Chonburi" => "chonburi", "Itim" => "itim", "Mali" => "mali", "Sniglet" => "sniglet", "Michroma" => "michroma", "Hachi Maru Pop" => "hachi", "Yusei Magic" => "yusei", "Bodoni Moda" => "bodoni", "Great Vibes" => "greatvibes", "Permanent Marker" => "marker", "Creepster" => "creepster", "Nosifer" => "nosifer", "Pacifico" => "pacifico", "Bungee" => "bungee", "Orbitron" => "orbitron", "Fredoka" => "fredoka", "Rubik Glitch" => "glitch", "Press Start 2P" => "press", "Special Elite" => "elite", "Playfair Display" => "playfair", _ => return None }) }
fn commas(t: &str) -> Vec<String> { let mut o = vec![String::new()]; let mut deep = 0i32; for c in t.chars() { match c { '(' => deep += 1, ')' => deep = (deep - 1).max(0), _ => {} } if c == ',' && deep == 0 { o.push(String::new()); } else if let Some(l) = o.last_mut() { l.push(c); } } o }
/// #rgb, #rrggbb (with or without how much of it) or rgb(…).
pub fn colour(t: &str) -> Option<Rgb> {
    let t = t.trim(); if t.len() > 40 { return None; }
    if let Some(h) = t.strip_prefix('#') { if !h.chars().all(|c| c.is_ascii_hexdigit()) { return None; } let v = |a: &str| u8::from_str_radix(a, 16).ok().map(|v| f32::from(v) / 255.0); return match h.len() { 3 | 4 => { let d = |i: usize| v(&h[i..=i].repeat(2)); Some([d(0)?, d(1)?, d(2)?]) } 6 | 8 => Some([v(&h[..2])?, v(&h[2..4])?, v(&h[4..6])?]), _ => None }; }
    let low = t.to_ascii_lowercase(); let inner = low.strip_prefix("rgba(").or_else(|| low.strip_prefix("rgb("))?.strip_suffix(')')?; let all: Vec<&str> = inner.split([',', '/', ' ']).filter(|p| !p.is_empty()).collect(); if !(3..=4).contains(&all.len()) { return None; }
    let one = |p: &str| if let Some(p) = p.strip_suffix('%') { p.parse::<f32>().ok().filter(|v| (0.0..=100.0).contains(v)).map(|v| v / 100.0) } else { p.parse::<f32>().ok().filter(|v| (0.0..=255.0).contains(v)).map(|v| v / 255.0) }; Some([one(all[0])?, one(all[1])?, one(all[2])?])
}
include!("emoji_names.rs");
fn emoji(n: &str) -> Option<&'static str> { EMOJI_NAMES.iter().find(|e| e.0 == n).map(|e| e.1) }

// ---- setting it

/// A stretch on one line, in one hand. `letters` only where each of them moves by itself: what, and how far from the start.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece { pub t: String, pub hand: usize, x: f32, base: f32, w: f32, z: f32, n: usize, letters: Vec<(String, f32, f32)>, star: Option<bool>, /// its line runs by, and stands still in between
    runs: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Flow { pub all: Vec<Piece>, pub hands: Vec<Hand>, pub size: [f32; 2], pub moves: bool, pub hides: bool, plain: String, /// where each of its lines begins in `all`, and how long it is
    rows: Vec<(usize, f32)> }

fn thai(c: char) -> bool { matches!(c as u32, 0xe00..=0xe7f) }
fn wide(c: char) -> bool { matches!(c as u32, 0x2e80..=0x9fff | 0xac00..=0xd7af | 0xf900..=0xfaff | 0xff00..=0xffef) }
/// (Thai and what is not Thai hold together when there is no space between them, as they do in words without marks: ไป5วัน, มานะ5555)
fn breaks(a: char, b: char, word: bool) -> bool { if b.is_whitespace() { return false; } if a.is_whitespace() { return true; } if ")]}!?,.:;\u{e46}\u{e2f}…”\"'%".contains(b) || "([{“".contains(a) { return false; } wide(a) || wide(b) || a == '-' || word && thai(a) && thai(b) }

/// Words in their hands, laid out as wide as `look.max`; `look.size` is how large words without any mark are.
pub fn lay(ty: &mut Type, raw: &str, face: Option<&str>, look: Look) -> Flow { let mut leaves = vec![]; Read::new(raw).all(&mut leaves); set(ty, leaves, plain(raw), face, look) }
/// What was said, with whom it calls standing out (and by the name they have now). `marks`: is it written some way, or are those just signs?
fn lay_said(ty: &mut Type, t: &str, marks: bool, calls: &[Call], face: Option<&str>, look: Look) -> Flow {
    let mut leaves = vec![]; if marks { Read::new(t).all(&mut leaves); } else { Read::new(t).bare(&mut leaves); }
    let leaves = leaves.into_iter().flat_map(|l| match l {
        Leaf::Words(t, h) if h.code == 0 && !h.link => { let at = called(&t, calls); if at.is_empty() { return vec![Leaf::Words(t, h)]; } let mut v = vec![]; let mut from = 0;
            for (r, n) in at { if r.start > from { v.push(Leaf::Words(t[from..r.start].into(), h.clone())); } v.push(Leaf::Words(format!("@{}", calls[n].shown), Hand { call: 1 + u8::from(calls[n].you), ..h.clone() })); from = r.end; } if from < t.len() { v.push(Leaf::Words(t[from..].into(), h)); } v }
        l => vec![l] }).collect();
    let said = if marks { plain(t) } else { t.trim().to_string() }; set(ty, leaves, said, face, look)
}
fn set(ty: &mut Type, mut leaves: Vec<Leaf>, said: String, face: Option<&str>, look: Look) -> Flow {
    while matches!(leaves.last(), Some(Leaf::Line(_))) { leaves.pop(); }
    let mut f = Flow { plain: said, ..Flow::default() }; let max = look.max; let (mut row, mut x, mut top): (Vec<Piece>, f32, f32) = (vec![], 0.0, 0.0); let mut tail = 0.0; let mut count = 0; let mut blank = look.size;
    fn end(f: &mut Flow, row: &mut Vec<Piece>, x: &mut f32, top: &mut f32, tail: f32, blank: f32) {
        let lead = |p: &Piece, h: &[Hand]| if h[p.hand].big > 1.2 { 1.24 } else { 1.42 }; let (mut up, mut down) = (0f32, 0f32); if row.is_empty() { (up, down) = (blank * 1.06, blank * 0.36); }
        for p in row.iter() { let l = lead(p, &f.hands); up = up.max(p.z * (l / 2.0 + 0.35)); down = down.max(p.z * (l / 2.0 - 0.35)); }
        let base = (*top + up).round(); let long = *x - tail; f.rows.push((f.all.len(), long)); let scrolls = row.iter().any(|p| f.hands[p.hand].moves == Move::Scroll) && long > 0.0; for mut p in row.drain(..) { p.base = base; p.runs = scrolls; f.all.push(p); }
        f.size[0] = f.size[0].max(long); *top = base + down.round(); f.size[1] = *top; *x = 0.0;
    }
    for l in leaves { match l {
        Leaf::Line(_) => { end(&mut f, &mut row, &mut x, &mut top, tail, blank); tail = 0.0; }
        Leaf::Glint(first, h) => { let z = look.size * h.big; let id = hand(&mut f, h); if first && x > 0.0 && x + z > max { end(&mut f, &mut row, &mut x, &mut top, tail, blank); } row.push(Piece { t: String::new(), hand: id, x, base: 0.0, w: z * 0.62, z, n: count, letters: vec![], star: Some(first), runs: false }); x += z * 0.62; tail = 0.0; }
        Leaf::Words(t, h) => {
            let z0 = look.size * h.big; blank = z0; let quote = h.quote; let each = h.moves.each(); let whole = h.call > 0; let code = h.code; let family = h.family(face); let (bold, lean, k) = (h.bold || h.call > 0, h.lean, if code > 0 { 0.88 } else { h.k }); let id = hand(&mut f, h);
            // a face without Thai in it borrows another's, and that one is as large as it is
            for (t, k) in parts(&t, k) {
                let z = z0 * k; let s = ty.stops(t, family, Look { size: z, bold, lean, max: f32::INFINITY, ..look }, 4.0); let all = &s.all; let mut from = 0;
                while from < all.len() {
                    // as far as it goes without a place to break
                    let ch = |k: usize, last: bool| { let s = &t[all[k].from..all[k].to]; if last { s.chars().next_back() } else { s.chars().next() }.unwrap_or(' ') };
                    let to = (from + 1..all.len()).find(|k| !whole && breaks(ch(k - 1, true), ch(*k, false), all[*k].word)).unwrap_or(all.len()); let long: f32 = all[from..to].iter().map(|s| s.w).sum(); let gap: f32 = all[from..to].iter().rev().take_while(|s| t[s.from..s.to].trim().is_empty()).map(|s| s.w).sum(); let start = if quote { 12.0 } else if code == 2 { 8.0 } else { 0.0 }; if row.is_empty() { x = x.max(start); }
                    let mut to = to; let mut gap = gap; let mut long = long; if x + long - gap > max + 0.5 { if x > start { end(&mut f, &mut row, &mut x, &mut top, tail, blank); x = start; } if x + long - gap > max + 0.5 { let mut w = 0.0; let mut k = from; while k < to && (k == from || x + w + all[k].w <= max) { w += all[k].w; k += 1; } (to, long, gap) = (k, w, 0.0); } }
                    let said = &t[all[from].from..all[to - 1].to]; let first = x; let new = !matches!(row.last(), Some(p) if p.hand == id && p.star.is_none() && p.z == z);
                    if new { row.push(Piece { t: String::new(), hand: id, x, base: 0.0, w: 0.0, z, n: count, letters: vec![], star: None, runs: false }); }
                    if let Some(p) = row.last_mut() { p.t.push_str(said); p.w += long; if each { let mut lx = first; for s in &all[from..to] { p.letters.push((t[s.from..s.to].into(), lx - p.x, s.w)); lx += s.w; } } }
                    x += long; tail = gap; count += to - from; from = to;
                }
            }
        }
    } }
    if !row.is_empty() { end(&mut f, &mut row, &mut x, &mut top, tail, blank); }
    if look.side == Side::Centre { let w = f.size[0]; for n in 0..f.rows.len() { let to = f.rows.get(n + 1).map_or(f.all.len(), |r| r.0); let (from, long) = f.rows[n]; for p in &mut f.all[from..to] { p.x += (w - long) / 2.0; } } }
    f.moves = f.hands.iter().any(|h| h.moves != Move::Still || h.rainbow) || f.all.iter().any(|p| p.star.is_some()); f.hides = f.hands.iter().any(|h| h.hide); f
}
fn hand(f: &mut Flow, h: Hand) -> usize { f.hands.iter().position(|o| *o == h).unwrap_or_else(|| { f.hands.push(h); f.hands.len() - 1 }) }
/// The words, taken apart where Thai begins and ends when the face is set another size than itself.
fn parts(t: &str, k: f32) -> Vec<(&str, f32)> {
    if (k - 1.0).abs() < 0.01 || !t.chars().any(thai) { return vec![(t, k)]; } let mut o: Vec<(&str, f32)> = vec![]; let mut from = 0; let mut was = None;
    for (i, c) in t.char_indices() { if c.is_whitespace() { continue; } let th = thai(c); if was.is_some_and(|w| w != th) { o.push((&t[from..i], if was == Some(true) { 1.0 } else { k })); from = i; } was = Some(th); }
    o.push((&t[from..], if was == Some(true) { 1.0 } else { k })); o
}

// ---- painting it

const STAR: &str = "f M12 1C12.9 8.6 15.4 11.1 23 12 15.4 12.9 12.9 15.4 12 23 11.1 15.4 8.6 12.9 1 12 8.6 11.1 11.1 8.6 12 1Z";
/// What it stands on and with: the colour words have there, the one of whoever says it, seconds for what moves (None: nothing does), and whether
/// what is hidden has been opened.
#[derive(Clone, Copy)]
pub struct Air { pub ink: Rgb, pub accent: Rgb, pub t: Option<f32>, pub open: bool }

/// Whatever moves begins from where it stands, and after so many seconds, and as many again, it is there once more: that is when it may come to rest.
pub const ROUND: f32 = 10.0;
/// How far words that run by are from their place, as a part of their width: they stand there to be read, go out on the left, and come in again on the right.
fn along(t: f32) -> f32 { const STAND: f32 = 3.0; let half = (ROUND - STAND) / 2.0; let u = t.rem_euclid(ROUND) - STAND; if u <= 0.0 { 0.0 } else if u < half { -u / half } else { 2.0 - u / half } }
fn mix(a: Rgb, b: Rgb, k: f32) -> Rgb { [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * k) }
fn light(c: Rgb) -> f32 { let v = c.map(|v| if v <= 0.04 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }); 0.2126 * v[0] + 0.7152 * v[1] + 0.0722 * v[2] }
fn apart(a: Rgb, b: Rgb) -> f32 { let (a, b) = (light(a), light(b)); (a.max(b) + 0.05) / (a.min(b) + 0.05) }
impl Flow {
    /// Where its first line stands, from the top of it.
    pub fn first(&self) -> f32 { self.all.first().map_or(0.0, |p| p.base) }
    /// The colours its words are in, those that stand for themselves.
    fn colours(&self) -> Vec<Rgb> { self.all.iter().filter(|p| p.star.is_none() && !p.t.trim().is_empty()).flat_map(|p| { let h = &self.hands[p.hand]; if h.code > 0 || h.call > 1 { vec![] } else if !h.ramp.is_empty() { h.ramp.clone() } else if h.rainbow { vec![[1.0, 0.75, 0.3], [0.3, 0.9, 0.6]] } else { h.colour.into_iter().collect() } }).collect() }
    /// The ground it needs when it cannot be read on `paper`: near black under what is light, near white under what is dark. Colours that were
    /// chosen stay as they are.
    pub fn ground(&self, paper: Rgb) -> Option<Rgb> {
        let edges: Vec<Rgb> = self.hands.iter().filter_map(|h| h.edge).collect(); let all = self.colours(); let glows = self.hands.iter().any(|h| matches!(h.glow, Some(Some(_)))); if all.is_empty() { return None; }
        let worst = |p: Rgb| { let w = all.iter().map(|c| apart(*c, p)).fold(f32::INFINITY, f32::min); edges.iter().map(|e| apart(*e, p)).fold(w, f32::max) }; let need = if glows { 7.0 } else { 3.4 }; if worst(paper) >= need { return None; }
        let (night, day) = ([0.045, 0.045, 0.06], [0.98, 0.975, 0.965]); Some(if worst(night) >= worst(day) || glows { night } else { day })
    }
    pub fn show(&self, pen: &mut Pen, [x, y]: [f32; 2], look: Look, face: Option<&str>, air: Air) {
        let clip = pen.clip; pen.hear([x, y, self.size[0], self.size[1]], &self.plain); let t = air.t.unwrap_or(0.0); let live = air.t.is_some();
        for p in &self.all {
            let h = &self.hands[p.hand]; let (z, base) = (p.z, y + p.base); let mut px = x + p.x; pen.clip = clip; let op = pen.op;
            if let Some(first) = p.star { let turn = if live { ((t * 0.71 + if first { 0.0 } else { 0.5 }).fract() * std::f32::consts::PI).sin() } else { 0.8 }; pen.icon([px + p.w / 2.0, base - z * if first { 0.62 } else { 0.12 }], STAR, (z * (0.34 + 0.4 * turn)).max(3.0), mix(air.accent, [1.0; 3], 0.45), 0.3 + 0.7 * turn); continue; }
            if p.runs && live { let far = along(t) * self.size[0]; if far != 0.0 { pen.clip = [clip[0].max(x), clip[1], clip[2].min(x + self.size[0]), clip[3]]; px += far; } }
            let bar = |pen: &mut Pen, at: f32, thick: f32, c: Rgb, a: f32| pen.flat([px, base + z * at, p.w, (z * thick).max(1.0)], [c[0], c[1], c[2], a], 0.0, 0, 0.0, None);
            if h.quote { pen.flat([x, base - z, 3.0, z * 1.42], [air.ink[0], air.ink[1], air.ink[2], 0.35], 1.5, 0, 0.0, None); }
            if h.hide { let r = [px - 2.0, base - z * 1.0, p.w + 4.0, z * 1.34]; if !air.open { pen.flat(r, [air.ink[0], air.ink[1], air.ink[2], 0.86], 4.0, 0, 0.0, None); continue; } pen.flat(r, [air.ink[0], air.ink[1], air.ink[2], 0.12], 4.0, 0, 0.0, None); }
            if h.code > 0 { let r = if h.code == 2 { [x, base - z * 1.18, self.size[0], z * 1.62] } else { [px - 3.0, base - z * 1.02, p.w + 6.0, z * 1.4] }; pen.flat(r, [air.ink[0], air.ink[1], air.ink[2], 0.1], if h.code == 2 { 0.0 } else { 4.0 }, 0, 0.0, None); }
            // whoever is called stands on a plate: a thin one of the ink, or all of the colour things are pressed in when it is you
            let you = (h.call > 1).then(|| { let paper = if light(air.ink) > 0.3 { [0.1; 3] } else { [0.95; 3] }; if apart(air.accent, paper) < 1.8 { air.ink } else { air.accent } });
            if h.call > 0 { pen.flat([px - 2.5, base - z * 1.02, p.w + 5.0, z * 1.36], you.map_or([air.ink[0], air.ink[1], air.ink[2], 0.14], |g| [g[0], g[1], g[2], 1.0]), z * 0.32, 0, 0.0, None); }
            let family = h.family(face); let l = Look { size: z, bold: h.bold || h.call > 0, lean: h.lean, max: f32::INFINITY, side: Side::Left, ..look }; let flat = you.map_or(h.colour.unwrap_or(air.ink), |g| if light(g) > 0.3 { [0.05; 3] } else { [1.0; 3] }); let a = if h.soft && h.colour.is_none() { 0.72 } else { 1.0 };
            pen.op = op * match h.moves { Move::Blink if live => 0.6 + 0.4 * (t * std::f32::consts::TAU / 1.2).cos(), Move::Flicker if live => { let k = (t / 3.2).fract(); if (0.06..0.075).contains(&k) || (0.62..0.645).contains(&k) { 0.3 } else if (0.09..0.105).contains(&k) { 0.55 } else { 1.0 } } _ => 1.0 };
            let hue = |at: f32| at / 130.0 - if live { t / 3.0 } else { 0.0 };
            // one thing written: whole words, or one letter of them
            let write = |pen: &mut Pen, said: &str, at: f32, w: f32, by: [f32; 2], turn: f32| {
                let spin = (turn != 0.0).then_some([at + w / 2.0, base - z * 0.35, turn]);
                if let Some(g) = h.glow { let g = g.unwrap_or(air.accent); for (s, a) in [(0.42, 0.85), (0.13, 0.9)] { pen.ink([at, base], said, family, Look { soft: z * s, fat: z * 0.035, ..l }, Paint::Flat([g[0], g[1], g[2], a]), by, spin); } }
                if let Some(e) = h.edge { pen.ink([at, base], said, family, Look { fat: (z * 0.085).max(1.0), ..l }, Paint::Flat([e[0], e[1], e[2], 1.0]), by, spin); }
                let one = p.w.max(1.0); let along = |k: f32| { let k = k.clamp(0.0, 1.0) * (h.ramp.len() - 1) as f32; let i = (k as usize).min(h.ramp.len() - 2); mix(h.ramp[i], h.ramp[i + 1], k - i as f32) };
                let paint = if you.is_some() { Paint::Flat([flat[0], flat[1], flat[2], 1.0]) } else if h.rainbow { Paint::Hue { from: hue(at - x + w / 2.0), step: 1.0 / 130.0, a } } else if !h.ramp.is_empty() { let (u, v) = ((at - px) / one, (at - px + w) / one); Paint::Ramp([along(u), along((u + v) / 2.0), along(v)], a) } else { Paint::Flat([flat[0], flat[1], flat[2], a]) };
                if h.moves == Move::Glitch { let k = (t * 7.0) as usize; let (d, e) = if live { ([[-2.0, 0.0], [2.0, -1.0], [-1.0, 1.0], [1.0, 0.0]][k % 4], [[2.0, 0.0], [-2.0, 1.0], [1.0, -1.0], [-1.0, 0.0]][(k / 2) % 4]) } else { ([-1.0, 0.0], [1.0, 0.0]) };
                    let whole = pen.clip; for (n, (d, c)) in [(d, [1.0, 0.0, 0.78]), (e, [0.0, 1.0, 0.976])].into_iter().enumerate() { if live { let band = [[0.0, 0.4], [0.4, 0.8], [0.7, 1.0], [0.1, 0.45]][(k + n * 2) % 4]; let (a, b) = (base - z * 0.95 + z * 1.25 * band[0], base - z * 0.95 + z * 1.25 * band[1]); pen.clip = [whole[0], whole[1].max(a), whole[2], whole[3].min(b)]; } pen.ink([at, base], said, family, l, Paint::Flat([c[0], c[1], c[2], 0.85]), [d[0] * z / 15.0, d[1] * z / 15.0], None); pen.clip = whole; }
                    pen.ink([at, base], said, family, l, paint, if live && (said.len() + k) % 23 == 0 { [1.5, 0.0] } else { [0.0; 2] }, spin); return; }
                pen.ink([at, base], said, family, l, paint, by, spin);
            };
            match h.moves {
                Move::Wave | Move::Bounce if live => for (n, (c, at, w)) in p.letters.iter().enumerate() { if c.trim().is_empty() { continue; } let n = (p.n + n) as f32; let up = if h.moves == Move::Wave { (1.0 - ((t - n * 0.07) * std::f32::consts::TAU / 1.3).cos()) / 2.0 * 0.28 } else { let k = ((t - n * 0.08) / 1.1).rem_euclid(1.0); if k < 0.4 { (k / 0.4 * std::f32::consts::PI).sin() * 0.42 } else { 0.0 } }; write(pen, c, px + at, *w, [0.0, -(up * z * 2.0).round() / 2.0], 0.0); },
                Move::Shake if live => { let k = (t * 12.0) as usize % 4; let (d, r) = ([[0.5, -0.5], [-1.0, 0.5], [1.0, 1.0], [-0.5, -1.0]][k], [-0.010, 0.010, 0.0, 0.014][k]); let m = (z / 15.0).max(1.0); write(pen, &p.t, px, p.w, [d[0] * m, d[1] * m], r); }
                _ => write(pen, &p.t, px, p.w, [0.0; 2], 0.0),
            }
            if h.under || h.link { bar(pen, 0.14, 0.06, flat, 0.9 * a); } if h.strike { bar(pen, -0.3, 0.07, flat, 0.9 * a); } pen.op = op;
        }
        pen.clip = clip;
    }
}

// ---- writing it

/// One tap: a whole way of writing. The website's sixteen (shared/markup/shelves.ts), in its order.
pub const LOOKS: [(&str, &str); 16] = [
    ("เลือด", "[font=drip][color=#c8001e]"), ("ผีหลอก", "[font=creepy][flicker][color=#b8ff3c]"), ("โกธิค", "[font=gothic][color=#ece6da]"), ("โครเมียม", "[font=y2k][outline=#0b0b0d][grad=#ffffff,#8c8c96,#f4f4f6]"),
    ("สติกเกอร์", "[font=chunky][outline=#ffffff][color=#ff2a3d][bounce]"), ("ป้ายไฟ", "[font=neon][flicker][glow=#ff3b3b]"), ("ไฟลุก", "[font=gothic][flicker][grad=#ff2a00,#ffb000]"), ("พิษ", "[font=glitchy][color=#39ff14][glitch]"),
    ("ตะโกน", "[font=impact][big][color=#ff2a2a][shake]"), ("สายรุ้ง", "[font=bubble][rainbow][wave]"), ("น้ำแข็ง", "[font=serif][sparkle][grad=#e9f9ff,#7fd3ff,#ffffff]"), ("จดหมายรัก", "[font=love][big][color=#ff8fab]"),
    ("อาร์เคด", "[font=pixel][outline=#0b0b0d][color=#ffe600]"), ("ไดอารี่", "[font=typewriter][color=#d9cfbf]"), ("ลายมือ", "[font=marker][color=#ffffff][bounce]"), ("กระซิบ", "[font=serif][small][color=#a3a7ae]")];
pub const COLOURS: [&str; 16] = ["#ffffff", "#ece6da", "#a9adb5", "#0b0b0d", "#c8001e", "#ff2a2a", "#ff7a00", "#ffe600", "#b8ff3c", "#39ff14", "#00e5c7", "#00d0ff", "#2f6bff", "#8a5cff", "#ff5fa2", "#ff8fab"];
pub const RAMPS: [&str; 7] = ["#ff2a00,#ffb000", "#ffffff,#8c8c96,#f4f4f6", "#e9f9ff,#7fd3ff,#ffffff", "#39ff14,#00e5c7", "#4a0010,#ff2a2a", "#ff7a00,#ff2a6d", "#00d0ff,#2f6bff"];
pub const MOVES: [&str; 7] = ["wave", "bounce", "shake", "glitch", "flicker", "blink", "marquee"];
/// Which kind of thing a tag is about, and how far out it stands: of one kind there is one.
fn kind(name: &str) -> (u8, u8) { match name { "spoiler" => (0, 0), "marquee" => (7, 1), "font" => (1, 2), "big" | "small" => (2, 3), "flicker" | "blink" => (7, 4), "glow" => (3, 5), "sparkle" => (4, 6), "outline" => (5, 7), "color" | "grad" | "rainbow" => (6, 8), _ => (7, 9) } }
pub fn tags(way: &str) -> Vec<(String, String)> { way.split('[').filter_map(|t| t.strip_suffix(']')).map(|t| t.split_once('=').map_or((t.into(), String::new()), |(a, b)| (a.into(), b.into()))).collect() }
fn way(mut t: Vec<(String, String)>) -> String { t.sort_by_key(|t| kind(&t.0).1); t.into_iter().map(|(n, a)| if a.is_empty() { format!("[{n}]") } else { format!("[{n}={a}]") }).collect() }
/// Puts one thing on a way of writing (it takes the place of what was of its kind), or takes it off when it is on. Light and a run of colours do
/// not go together.
pub fn toggled(now: &str, one: &str) -> String {
    let mut t = tags(now); let Some(new) = tags(one).pop() else { return now.into() }; if let Some(k) = t.iter().position(|o| *o == new) { t.remove(k); return way(t); }
    let run = |n: &str| matches!(n, "grad" | "rainbow"); t.retain(|o| kind(&o.0).0 != kind(&new.0).0 && !(new.0 == "glow" && run(&o.0) || run(&new.0) && o.0 == "glow")); t.push(new); way(t)
}
pub fn wears(now: &str, one: &str) -> bool { let t = tags(now); tags(one).iter().all(|o| t.contains(o)) }
/// The words in that way of writing, as they are sent.
pub fn written(way: &str, t: &str) -> String { if t.is_empty() { return String::new(); } let all = tags(way); format!("{way}{t}{}", all.iter().rev().map(|t| format!("[/{}]", t.0)).collect::<String>()) }
/// The way that was written in from end to end, and the words without it: what `written` was given. Words with marks of their own among them keep those.
pub fn undone(raw: &str) -> (String, String) {
    let (mut t, mut way) = (raw, String::new());
    while let Some(e) = t.strip_prefix('[').and_then(|r| r.find(']')) { let name = t[1..=e].split('=').next().unwrap_or(""); let shut = format!("[/{name}]"); if !NAMES.contains(&name) { break; } let Some(inner) = t[e + 2..].strip_suffix(shut.as_str()) else { break }; if inner.contains(&shut) { break; } way.push_str(&t[..e + 2]); t = inner; }
    if is_way(&way) { (way, t.into()) } else { (String::new(), raw.into()) }
}
/// What a system's own text field can show of a way of writing: a typeface, how large it is set, one colour. (What moves, shines or runs through
/// several colours is seen as soon as nobody types.)
pub struct Typed { pub face: Option<&'static str>, pub k: f32, /// how large the other letters are beside Thai ones, for the size of those
    pub latin: f32, pub bold: bool, pub lead: f32, pub ink: Option<Rgb> }
pub fn typed_in(way: &str, t: &str) -> Typed {
    let mut h = Hand { k: 1.0, big: 1.0, ..Hand::default() }; for (n, a) in tags(way) { if let Some(d) = dressed(&h, &n, (!a.is_empty()).then_some(a.as_str())) { h = d; } }
    // (Thai borrows another face, and that one is as large as it is)
    let both = t.chars().any(thai); Typed { face: h.face, k: h.big * if both { 1.0 } else { h.k }, latin: if both { h.k } else { 1.0 }, bold: h.bold, lead: if h.big > 1.2 { 1.24 } else { 1.42 }, ink: h.colour.or(h.ramp.first().copied()) }
}
/// Is this a way of writing at all? (It is kept on the machine, and may be of another version.)
pub fn is_way(w: &str) -> bool { let t = tags(w); t.len() <= LEVELS as usize && way(t.clone()) == w && t.iter().all(|(n, a)| NAMES.contains(&n.as_str()) && dressed(&Hand::default(), n, (!a.is_empty()).then_some(a.as_str())).is_some()) }

impl Type {
    /// The words of `raw` laid out as wide as `look.max`, kept until a typeface arrives.
    pub fn flow(&mut self, raw: &str, face: Option<&str>, look: Look) -> Arc<Flow> {
        let key = (raw.to_string(), face.unwrap_or_default().to_string(), [look.size, look.max, f32::from(look.side == Side::Centre)].map(f32::to_bits)); if let Some(f) = self.flows.get(&key) { return f.clone(); }
        let f = Arc::new(lay(self, raw, face, look)); if self.flows.len() > 400 { self.flows.clear(); } self.flows.insert(key, f.clone()); f
    }
    /// The same of what somebody said, with whom it calls (`lay_said`).
    pub fn flow_said(&mut self, t: &str, marks: bool, calls: &[Call], face: Option<&str>, look: Look) -> Arc<Flow> {
        if marks && calls.is_empty() { return self.flow(t, face, look); } let whom: String = calls.iter().map(|c| format!("\u{1}{}\u{2}{}{}", c.word, c.shown, if c.you { "!" } else { "" })).collect();
        let key = (format!("{t}\u{0}{}{whom}", u8::from(marks)), face.unwrap_or_default().to_string(), [look.size, look.max, f32::from(look.side == Side::Centre)].map(f32::to_bits)); if let Some(f) = self.flows.get(&key) { return f.clone(); }
        let f = Arc::new(lay_said(self, t, marks, calls, face, look)); if self.flows.len() > 400 { self.flows.clear(); } self.flows.insert(key, f.clone()); f
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// What the website's own reader made of these (scripts/gen-markup.mjs): the plain words, and each stretch with what is on it.
    #[test] fn words_are_read_as_the_website_reads_them() {
        let all: Vec<(String, String, Vec<(String, String)>)> = serde_json::from_str(include_str!("../tests/markup.json")).expect("reads"); assert!(all.len() > 150);
        let mut off = vec![]; for (raw, plainly, runs) in all {
            if plain(&raw) != plainly.trim() { off.push(format!("{raw:?}\n  mine {:?}\n  theirs {plainly:?}", plain(&raw))); } let mut leaves = vec![]; Read::new(&raw).all(&mut leaves);
            let mut mine: Vec<(String, String)> = vec![]; for l in &leaves { let Leaf::Words(t, h) = l else { continue }; let on = [(h.bold && h.face.is_none() && h.big < 1.2, "b"), (h.lean, "i"), (h.under, "u"), (h.strike, "s"), (h.hide, "h"), (h.code > 0, "c"), (h.quote, "q"), (h.link, "l"), (h.face.is_some(), "f"), (h.edge.is_some(), "o"), (h.rainbow || !h.ramp.is_empty(), "g")].iter().filter(|o| o.0).map(|o| o.1).collect::<String>(); if let Some(l) = mine.last_mut() && l.1 == on { l.0.push_str(t); } else { mine.push((t.clone(), on)); } }
            mine.retain(|m| !m.0.is_empty()); mine = mine.into_iter().fold(vec![], |mut o: Vec<(String, String)>, m| { if let Some(l) = o.last_mut() && l.1 == m.1 { l.0.push_str(&m.0); } else { o.push(m); } o }); if mine != runs { off.push(format!("{raw:?}\n  mine {mine:?}\n  theirs {runs:?}")); }
        } assert!(off.is_empty(), "{} differ:\n{}", off.len(), off.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
    }
    fn ty() -> Type { let mut t = Type::new(); for f in ["inter-400", "inter-700", "thai-400", "thai-700", "kanit", "charm", "unifraktur", "press", "anton", "itim", "marker", "cousine-700"] { t.add(f, std::fs::read(format!("../fonts/{f}.ttf")).expect("fonts/get.sh has run")); } t }
    #[test] fn words_stay_in_their_box_whatever_they_are_written_in() {
        let mut t = ty(); for raw in ["[font=gothic]พรุ่งนี้ไปดูหนังกันไหม เจอกันหน้าโรงตอนหกโมงเย็นนะ[/font]", "ธรรมดา **หนามาก** แล้วก็ [font=pixel]GAME OVER ลองใหม่อีกครั้ง[/font] ต่อ", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "[big]ใหญ่มากเลยนะเนี่ย[/big] เล็ก", "> พูดว่าอะไรนะ\nได้ยินแล้ว", "日本語のとても長い文章がここに入ります。"] { for max in [90.0, 180.0, 400.0] {
            let f = t.flow(raw, None, Look { max, ..Look::default() }); assert!(f.size[0] <= max + 1.0, "{raw} is {} in {max}", f.size[0]); assert!(f.all.iter().all(|p| p.base <= f.size[1] && p.x >= -0.1)); let said: String = f.all.iter().map(|p| p.t.as_str()).collect(); let bare = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>(); assert_eq!(bare(&said), bare(&plain(raw)));
        } }
    }
    /// Where everything in it is painted, `t` seconds on (None: nothing moves): a rectangle, what of it can be seen, and how much light it has.
    fn laid(kit: &mut crate::pen::Kit, raw: &str, look: Look, t: Option<f32>) -> ([f32; 2], Vec<([f32; 4], [f32; 4], f32)>) {
        let f = kit.ty.flow(raw, None, look); let mut pen = Pen { kit, items: vec![], op: 1.0, clip: crate::pen::NOCLIP, ratio: &|_| 1.0, here: &|_| true }; f.show(&mut pen, [10.0, 10.0], look, None, Air { ink: [0.0; 3], accent: [0.0; 3], t, open: true });
        (f.size, pen.items.iter().map(|i| { let q = &i.quad; ([q.a[1] - q.b[0], q.a[2] - q.b[1], q.a[1] + q.b[0], q.a[2] + q.b[1]], q.clip, q.tint[3]) }).collect())
    }
    #[test] fn whatever_moves_comes_to_rest_with_all_its_words_to_be_read() {
        let said = "ข่าวด่วน แมวหนีออกจากบ้านไปแล้วสามชั่วโมง ใครเห็นบอกที"; let mut kit = crate::pen::Kit::new(2.0); kit.ty = ty(); let look = Look { max: 200.0, ..Look::default() }; let plain = kit.ty.flow(said, None, look).size;
        for m in MOVES {
            let raw = format!("[{m}]{said}[/{m}]"); let (size, rest) = laid(&mut kit, &raw, look, None); assert_eq!(size, plain, "{m}: as high as it is without it"); assert!(size[0] <= 200.0 && size[1] > look.size * 2.0, "{m}: {size:?}");
            assert!(!rest.is_empty()); for (r, c, a) in &rest { assert!(r[0] >= c[0] - 1.0 && r[2] <= c[2] + 1.0 && r[0] > 0.0 && r[2] < 10.0 + size[0] + 12.0 && *a > 0.8, "{m}: {r:?} in {c:?}, {a}"); }
            // and when it may come to rest it is where it stands then
            let (_, back) = laid(&mut kit, &raw, look, Some(ROUND * 2.0)); if m == "marquee" { assert_eq!(rest, back); }
        }
    }
    #[test] fn news_runs_by_and_stands_to_be_read() {
        let raw = "[marquee]แมวหนีออกจากบ้าน[/marquee]"; let mut kit = crate::pen::Kit::new(2.0); kit.ty = ty(); let look = Look { max: 200.0, ..Look::default() }; let (size, rest) = laid(&mut kit, raw, look, None); let at = |kit: &mut crate::pen::Kit, t: f32| laid(kit, raw, look, Some(t)).1[0];
        let first = rest[0].0[0]; assert_eq!((at(&mut kit, 0.0).0[0], at(&mut kit, 2.9).0[0]), (first, first)); let (out, back) = (at(&mut kit, 4.0), at(&mut kit, 9.0)); assert!(out.0[0] < first && back.0[0] > first, "out on the left, in on the right"); for q in [out, back] { assert_eq!((q.1[0], q.1[2]), (10.0, 10.0 + size[0]), "and nowhere but in its own line"); }
    }
    #[test] fn a_way_of_writing_is_put_together_one_thing_at_a_time() {
        let a = toggled("", "[color=#ff2a2a]"); let a = toggled(&a, "[font=gothic]"); let a = toggled(&a, "[wave]"); assert_eq!(a, "[font=gothic][color=#ff2a2a][wave]"); assert_eq!(toggled(&a, "[wave]"), "[font=gothic][color=#ff2a2a]"); assert_eq!(toggled(&a, "[shake]"), "[font=gothic][color=#ff2a2a][shake]"); assert_eq!(toggled(&a, "[glow=#ffffff]"), "[font=gothic][glow=#ffffff][color=#ff2a2a][wave]"); assert_eq!(toggled("[glow=#ffffff]", "[rainbow]"), "[rainbow]");
        assert_eq!(written(&a, "ดี"), "[font=gothic][color=#ff2a2a][wave]ดี[/wave][/color][/font]"); assert_eq!(plain(&written(&a, "ดี")), "ดี"); for (_, l) in LOOKS { assert!(is_way(l), "{l}"); assert!(!kept(&written(l, "x")).is_empty()); assert_eq!(plain(&written(l, "สวัสดี x")), "สวัสดี x"); } assert!(!is_way("[script]") && is_way(""));
        // and taken off again as it was put on
        for (_, l) in LOOKS { assert_eq!(undone(&written(l, "สวัสดี x\nบ๊าย")), (l.to_string(), "สวัสดี x\nบ๊าย".to_string())); } for t in ["plain", "[big]a[/big] and [big]b[/big]", "[nothing]x[/nothing]", "[", "[]", "[big]open"] { assert_eq!(undone(t), (String::new(), t.to_string())); } assert_eq!(undone("[wave]say **it**[/wave]"), ("[wave]".into(), "say **it**".into()));
        let g = typed_in("[font=gothic][color=#ff2a2a][wave]", "abc"); assert_eq!((g.face, g.ink), (Some("unifraktur"), colour("#ff2a2a"))); assert!(g.k > 1.1 && g.latin == 1.0); let t = typed_in("[font=gothic]", "ก a"); assert!(t.k == 1.0 && t.latin == g.k);
    }
    #[test] fn what_cannot_be_read_gets_a_ground_of_its_own() { let mut t = ty(); let mut g = |raw: &str, p: Rgb| t.flow(raw, None, Look { max: 300.0, ..Look::default() }).ground(p); let (white, black) = ([1.0; 3], [0.05; 3]); assert!(g("[color=#ffffff]x[/color]", white).is_some_and(|g| light(g) < 0.1)); assert!(g("[color=#ffffff]x[/color]", black).is_none()); assert!(g("[color=#0b0b0d]x[/color]", black).is_some_and(|g| light(g) > 0.8)); assert!(g("x **y**", white).is_none()); assert!(g("[glow=#ff3b3b]x[/glow]", white).is_some_and(|g| light(g) < 0.1), "light is only seen in the dark"); }
}
