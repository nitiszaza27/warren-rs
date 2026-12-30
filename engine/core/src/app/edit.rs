//! Typing, for a shell whose system has no text field to lend: Windows and Linux (Swift and a browser lay their own over the
//! engine's). The shell hands in letters, keys, the mouse and what an input method is composing; the caret, the selection and
//! what was undone live here, and the words are drawn where the app has its `Field`. Off until `App::words_own`.
use super::*;
use crate::text::{Stop, Stops};
use std::ops::Range;

/// Seconds after which a caret nobody moves stops blinking, as it does on Windows: a window left alone has nothing to paint.
const TIRED: f32 = 5.0;
const DOT: char = '\u{2022}';

/// What was done last, so that a word typed in one go is undone in one go.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Deed { #[default] Other, Typed, Back, Delete }

#[derive(Default)]
pub(super) struct Edit {
    whose: (String, Option<To>), text: String, /// the caret, and where the selection was begun from
    at: usize, from: usize, /// at a place where a row was broken: does the caret stand at the end of the first, or before the next?
    tail: bool, /// what an input method has not finished yet, and the part of it being chosen for
    draft: Option<(Range<usize>, Range<usize>)>,
    undo: Vec<(String, usize, usize)>, redo: Vec<(String, usize, usize)>, last: (Deed, f32), goal: Option<f32>,
    /// the field was asked to take the keys, and is not drawn yet; where the hand came down, if that was why
    due: bool, down: Option<[f32; 2]>, /// the mouse is held: it chooses by letters (1), words (2) or everything (3), from here
    held: Option<(u32, Range<usize>)>,
    slid: [f32; 2], since: f32, blink: f32, ink: [f32; 3], stops: Stops, seen: String, stand: Option<[f32; 4]> }

fn space(t: &str, at: usize) -> bool { t[at..].chars().next().is_some_and(char::is_whitespace) }
impl Edit {
    fn chosen(&self) -> Range<usize> { self.at.min(self.from)..self.at.max(self.from) }
    fn go(&mut self, to: usize, keep: bool) { self.at = to; if !keep { self.from = to; } self.tail = false; self.last.0 = Deed::Other; }
    fn stop(&self, at: usize) -> Option<&Stop> { self.stops.all.iter().find(|s| s.from == at) }
    fn next(&self, at: usize) -> usize { self.stops.all.iter().find(|s| s.to > at).map_or(self.text.len(), |s| s.to) }
    fn prev(&self, at: usize) -> usize { self.stops.all.iter().rev().find(|s| s.from < at).map_or(0, |s| s.from) }
    /// Where the next word starts, and where this one (or the one before) did.
    fn next_word(&self, at: usize) -> usize { self.stops.all.iter().find(|s| s.from > at && s.word && !space(&self.text, s.from)).map_or(self.text.len(), |s| s.from) }
    fn prev_word(&self, at: usize) -> usize { self.stops.all.iter().rev().find(|s| s.from < at && s.word && !space(&self.text, s.from)).map_or(0, |s| s.from) }
    fn word(&self, at: usize) -> Range<usize> {
        let at = if at >= self.text.len() { self.prev(at) } else { at }; let a = self.stops.all.iter().rev().find(|s| s.from <= at && s.word).map_or(0, |s| s.from);
        a..self.stops.all.iter().find(|s| s.from > a && s.word).map_or(self.text.len(), |s| s.from)
    }
    /// The row the caret is in, and how far along it.
    fn spot(&self, at: usize, tail: bool) -> (usize, f32) {
        let end = |s: &Stop| (s.row, if s.back { s.x } else { s.x + s.w });
        let before = self.stops.all.iter().rev().find(|s| s.to <= at && s.to > 0);
        match self.stop(at) {
            Some(s) if tail && let Some(b) = before && b.row != s.row && !self.text[..at].ends_with('\n') => end(b),
            Some(s) => (s.row, if s.back { s.x + s.w } else { s.x }),
            None if self.text[..at].ends_with('\n') => (self.stops.rows.len().saturating_sub(1), 0.0),
            None => before.map_or((0, 0.0), end),
        }
    }
    /// The place nearest to a point, measured from the corner of the text.
    fn nearest(&self, x: f32, row: usize) -> (usize, bool) {
        let mut best = (f32::INFINITY, self.stops.rows.get(row).map_or(self.text.len(), |r| r[0]), false);
        for s in self.stops.all.iter().filter(|s| s.row == row) {
            let new = self.text[s.from..s.to].starts_with('\n'); let (a, b) = if s.back { (s.x + s.w, s.x) } else { (s.x, s.x + s.w) };
            if (x - a).abs() < best.0 { best = ((x - a).abs(), s.from, false); }
            // past the last letter of a row that was broken: still that row
            if !new && (x - b).abs() < best.0 { best = ((x - b).abs(), s.to, self.stop(s.to).is_some_and(|n| n.row != row)); }
        }
        (best.1, best.2)
    }
    fn measure(&mut self, kit: &mut Kit, f: &Field) {
        let t = shown(f, &self.text); let key = format!("{t}\u{1}{}{}{}{}{}{}", f.face, f.size, if f.lines { f.w } else { 0.0 }, kit.px, f.bold, f.lead); if self.seen == key { return; }
        self.stops = kit.ty.stops(&t, face(f), look(f), kit.px); self.seen = key; if !f.secret { return; }
        let real: Vec<usize> = self.text.char_indices().map(|c| c.0).chain([self.text.len()]).collect(); let on = |i: usize| real[i / DOT.len_utf8()];
        for s in &mut self.stops.all { (s.from, s.to) = (on(s.from), on(s.to)); } for r in &mut self.stops.rows { *r = r.map(on); }
    }
    fn keep(&mut self, deed: Deed, now: f32) {
        let goes_on = deed != Deed::Other && deed == self.last.0 && now - self.last.1 < 2.0; self.last = (deed, now); self.redo.clear(); if goes_on { return; }
        if self.undo.last().is_none_or(|u| u.0 != self.text) { self.undo.push((self.text.clone(), self.from, self.at)); if self.undo.len() > 300 { self.undo.remove(0); } }
    }
    fn put(&mut self, r: Range<usize>, t: &str) { self.text.replace_range(r.clone(), t); self.at = r.start + t.len(); self.from = self.at; self.tail = false; self.goal = None; }
    fn turn(&mut self, back: bool) -> bool {
        let Some(u) = (if back { self.undo.pop() } else { self.redo.pop() }) else { return false }; let now = (std::mem::replace(&mut self.text, u.0), self.from, self.at);
        if back { self.redo.push(now); } else { self.undo.push(now); } (self.from, self.at, self.tail, self.goal, self.last.0) = (u.1, u.2, false, None, Deed::Other); true
    }
    /// The app has other words in the field than these: sent, put there by a button, or another field altogether.
    fn take(&mut self, whose: (String, Option<To>), t: &str) {
        if self.whose != whose { *self = Edit { whose, due: self.due, down: self.down, blink: self.blink, ink: self.ink, since: self.since, ..Edit::default() }; self.text = t.into(); (self.at, self.from) = (t.len(), t.len()); return; }
        if self.text == t { return; }
        if t.is_empty() { (self.undo, self.redo) = (vec![], vec![]); } else { self.keep(Deed::Other, 0.0); }
        let same = self.text.chars().rev().zip(t.chars().rev()).take_while(|(a, b)| a == b).map(|c| c.0.len_utf8()).sum::<usize>();
        self.draft = None; self.held = None; self.text = t.into(); (self.at, self.from, self.tail) = (t.len() - same, t.len() - same, false);
    }
}

/// A row of what is being typed, for a screen reader: its letters (how many bytes of `text` each is), where they stand from its left, and
/// which of them begin a word. Never more than 250: some count them in a byte.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row { pub text: String, pub at: [f32; 4], pub long: Vec<u8>, pub x: Vec<f32>, pub wide: Vec<f32>, pub words: Vec<u8> }

/// What is shown for the words: themselves, or a dot for every letter of a password.
fn shown(f: &Field, t: &str) -> String { if f.secret { DOT.to_string().repeat(t.chars().count()) } else { t.into() } }
/// (a page is as wide as what it lies on, to the last point: a line breaks where it will)
pub(super) fn look(f: &Field) -> Look { Look { size: f.size, bold: f.bold, lead: if f.lead > 0.0 { f.lead } else { 1.42 }, max: if f.page { f.w } else if f.lines { (f.w - 4.0).max(20.0) } else { f32::INFINITY }, ..Look::default() } }
fn face(f: &Field) -> Option<&str> { (!f.face.is_empty()).then_some(f.face.as_str()) }

impl App {
    // ---- what the shell calls, when it has no text field of its own
    /// The engine draws what is typed and keeps the caret. `blink`: seconds between on and off, 0 for one that does not. `ink`: the colour of what is chosen.
    pub fn words_own(&mut self, blink: f32, ink: [f32; 3]) { let e = self.edit.get_or_insert_default(); (e.blink, e.ink) = (blink, ink); }
    /// `Ask::Focus` and `Ask::Blur`: the field takes the keys, or lets go of them.
    pub fn words_hold(&mut self, on: bool) {
        let Some(e) = &mut self.edit else { return }; e.due = on; e.held = None; if on { if self.field.as_ref().is_some_and(|f| f.id == self.live) { self.words_frame(); } return; }
        e.down = None; e.draft = None; e.from = e.at; if self.typing { self.is_typing(false); }
    }
    /// Is something being typed? (Then keys go to `words_key`, letters to `words_in`.)
    pub fn words_held(&self) -> bool { self.typing && self.field.is_some() }
    /// Letters, as the keyboard or an input method gives them, or from the clipboard. Typed while nothing has the keys, they start a conversation.
    pub fn words_in(&mut self, t: &str) {
        let Some(f) = self.field.clone() else { return }; if !self.typing { if f.id == "word" { return; } if let Some(e) = &mut self.edit { e.down = None; } self.words_hold(true); }
        let t: String = t.replace("\r\n", "\n").chars().filter_map(|c| match c { '\n' | '\r' => Some(if f.lines { '\n' } else { ' ' }), '\t' => Some(' '), c if c.is_control() => None, c => Some(c) }).collect();
        self.editing(|e, now| { let r = e.draft.take().map_or(e.chosen(), |d| d.0); if t.is_empty() && r.is_empty() { return false; } let one = t.chars().count() == 1 && r.is_empty() && !t.starts_with(char::is_whitespace); e.keep(if one { Deed::Typed } else { Deed::Other }, now); e.put(r, &t); true });
    }
    /// What an input method has so far, shown where it will stand; `part` is what it is choosing for, or where its caret is. Empty: it is gone, or about to be written.
    pub fn words_draft(&mut self, t: &str, part: Option<(usize, usize)>) {
        if self.field.as_ref().is_none_or(|f| f.secret || (!self.typing && f.id == "word")) { return; } if !self.typing { if t.is_empty() { return; } self.words_hold(true); }
        let t = t.to_string(); self.editing(|e, now| {
            let r = match e.draft.take() { Some(d) => d.0, None if t.is_empty() => return false, None => { e.keep(Deed::Other, now); e.chosen() } };
            e.put(r.clone(), &t); if t.is_empty() { return true; }
            let on = |i: usize| (0..=i.min(t.len())).rev().find(|i| t.is_char_boundary(*i)).unwrap_or(0); let (a, b) = part.map_or((t.len(), t.len()), |p| (on(p.0.min(p.1)), on(p.0.max(p.1))));
            e.draft = Some((r.start..r.start + t.len(), r.start + a..r.start + b)); (e.at, e.from) = (r.start + b, r.start + b); true
        });
    }
    /// The next thing here that can be typed in, or the one before, and round again.
    pub(super) fn next_field(&mut self, back: bool) {
        let Some(f) = self.field.clone() else { return }; if f.id == "word" && self.dressing() { return self.next_words(back); } let from = self.hits.iter().rposition(|h| h.act == Act::Shut && h.half[0] >= self.w / 2.0).map_or(0, |i| i + 1); let mut all: Vec<&'static str> = vec![]; for h in &self.hits[from..] { if let Act::Type(id) = h.act && !all.contains(&id) { all.push(id); } }
        if let Some(i) = all.iter().position(|id| *id == f.id) && all.len() > 1 { self.act(Act::Type(all[(i + if back { all.len() - 1 } else { 1 }) % all.len()])); }
    }
    /// A key that moves the caret or takes letters away. `keep`: choose on the way (Shift). `far`: by words, or to the very end (Ctrl).
    pub fn words_key(&mut self, k: &str, keep: bool, far: bool) {
        let Some(f) = self.field.clone().filter(|_| self.typing) else { return self.key(k) }; if k != "return" && !keep && !far && self.naming_key(k) { return; } if k == "up" && !keep && self.edit.as_ref().is_none_or(|e| e.text.is_empty()) && self.mend_last() { return; }
        match k {
            "return" if f.page && far => return self.key("send"), "return" if f.lines && (keep || f.page) => return self.words_in("\n"),
            "return" => { let t = self.edit.as_ref().map(|e| e.text.clone()).unwrap_or_default(); self.typed(&t, true); return self.sync(&f); }
            "escape" => { if f.page || ["find", "who", "reply", "login", "pass"].contains(&f.id.as_str()) || Self::account_field(&f.id).is_some() { self.key("escape"); } return self.words_hold(false); }
            "tab" => return self.next_field(keep),
            _ => {}
        }
        let one = !f.lines; self.editing(|e, now| {
            let c = e.chosen(); let del = |e: &mut Edit, r: Range<usize>, d| { if r.is_empty() { return false; } e.keep(d, now); e.put(r, ""); true };
            match k {
                "back" | "delete" if !c.is_empty() => return del(e, c, Deed::Other),
                "back" if far => { let a = if f.secret { 0 } else { e.prev_word(e.at) }; let r = a..e.at; return del(e, r, Deed::Other); }
                "back" => {
                    // one mark at a time in Thai; an emoji is one thing however many letters it is made of
                    let a = e.prev(e.at); let whole = f.secret || crate::text::only_emoji(&e.text[a..e.at]).is_some(); let a = if whole && !f.secret { a } else { e.text[..e.at].char_indices().next_back().map_or(0, |c| c.0) }; let r = a..e.at; return del(e, r, Deed::Back);
                }
                "delete" => { let r = e.at..if far { if f.secret { e.text.len() } else { e.next_word(e.at) } } else { e.next(e.at) }; return del(e, r, if far { Deed::Other } else { Deed::Delete }); }
                "undo" | "redo" => { let back = k == "undo"; let was = e.text.clone(); while e.turn(back) { if e.text != was { return true; } } }
                "all" => { (e.from, e.at, e.tail, e.goal) = (0, e.text.len(), false, None); e.last.0 = Deed::Other; }
                "left" | "right" => {
                    // to the left is forward in a language written that way
                    let fore = (k == "right") != e.stop(e.at.min(e.prev(e.text.len()))).is_some_and(|s| s.back); e.goal = None;
                    let to = match (fore, far) { _ if !keep && !far && !c.is_empty() => if fore { c.end } else { c.start }, (_, true) if f.secret => if fore { e.text.len() } else { 0 }, (true, true) => e.next_word(e.at), (false, true) => e.prev_word(e.at), (true, false) => e.next(e.at), (false, false) => e.prev(e.at) }; e.go(to, keep);
                }
                "up" | "down" if one => { let to = if k == "up" { 0 } else { e.text.len() }; e.go(to, keep); }
                "up" | "down" => {
                    let (row, x) = e.spot(e.at, e.tail); let x = *e.goal.get_or_insert(x);
                    let (to, tail) = match (k, row) { ("up", 0) => (0, false), ("down", r) if r + 1 >= e.stops.rows.len() => (e.text.len(), false), ("up", r) => e.nearest(x, r - 1), (_, r) => e.nearest(x, r + 1) }; e.go(to, keep); e.tail = tail;
                }
                "home" | "end" => {
                    let row = e.spot(e.at, e.tail).0; let [a, b] = e.stops.rows.get(row).copied().unwrap_or([0, e.text.len()]); e.goal = None;
                    let to = match (k, far) { ("home", true) => 0, ("home", false) => a, (_, true) => e.text.len(), _ => if e.text[a..b].ends_with('\n') { b - 1 } else { b } }; e.go(to, keep); e.tail = k == "end" && !far && e.stop(to).is_some_and(|s| s.row != row);
                }
                _ => {}
            }
            false
        });
    }
    /// What is chosen, for the clipboard; `cut` takes it out. A password is never given away.
    pub fn words_take(&mut self, cut: bool) -> Option<String> {
        if !self.typing || self.field.as_ref().is_none_or(|f| f.secret) { return None; } let e = self.edit.as_ref()?; let t = e.text[e.chosen()].to_string(); if t.is_empty() { return None; }
        if cut { self.words_key("back", false, false); } Some(t)
    }
    /// The mouse came down (`times` in a row). True: on the words being typed, and nobody else should hear of it.
    pub fn words_down(&mut self, x: f32, y: f32, times: u32, keep: bool) -> bool {
        let [x, y] = [x, y].map(|v| self.from_window(v)); if self.edit.is_none() { return false; } let on = self.words_lie(x, y); let typing = self.typing; if let Some(e) = &mut self.edit { e.down = on.then_some([x, y]); } if !on || !typing { return false; }
        self.words_point(times, keep); true
    }
    /// It moves, still held: what lies between is chosen. True as long as it began on the words.
    pub fn words_drag(&mut self, x: f32, y: f32) -> bool { let [x, y] = [x, y].map(|v| self.from_window(v));
        let Some((times, first)) = self.edit.as_ref().and_then(|e| e.held.clone()) else { return false };
        let Some((to, tail)) = self.words_at(x, y) else { return true };
        self.editing(|e, _| { let (a, b) = match times { 1 => (to, to), 2 => { let w = e.word(to); (w.start, w.end) } _ => (0, e.text.len()) }; (e.from, e.at) = if to < first.start { (first.end, a) } else { (first.start, b.max(first.end)) }; if times == 1 { (e.from, e.at) = (first.start, to); } e.tail = tail && times == 1; e.goal = None; false }); true
    }
    pub fn words_up(&mut self) -> bool { self.edit.as_mut().is_some_and(|e| e.held.take().is_some()) }
    /// Is this where words are typed? (the I-shaped pointer)
    pub fn words_here(&self, x: f32, y: f32) -> bool { self.words_lie(self.from_window(x), self.from_window(y)) }
    fn words_lie(&self, x: f32, y: f32) -> bool {
        let Some(f) = &self.field else { return false }; if self.edit.as_ref().is_some_and(|e| e.held.is_some()) { return true; }
        match self.hit([x, y]) { Act::Type(id) => id == f.id, Act::Talk => f.id == "talk", _ => f.id == "word" && x >= f.x - 6.0 && x <= f.x + f.w + 6.0 && y >= f.y - 6.0 && y <= f.y + f.h + 6.0 }
    }
    /// Where the caret stands, in the window: an input method lays its choices beside it.
    pub fn words_caret(&self) -> Option<[f32; 4]> { self.edit.as_ref().filter(|_| self.typing).and_then(|e| e.stand).map(|r| r.map(|v| self.in_window(v))) }

    // ---- inside
    /// Changes the words with everything measured first; what the app has to know of it is told after.
    fn editing(&mut self, f: impl FnOnce(&mut Edit, f32) -> bool) {
        let Some(field) = self.field.clone() else { return }; self.sync(&field); let now = self.time; let Some(mut e) = self.edit.take() else { return };
        e.measure(self.kit(), &field); let new = f(&mut e, now); e.since = now; let t = e.text.clone(); if new { e.measure(self.kit(), &field); } self.edit = Some(e); if new { self.typed(&t, false); }
    }
    fn sync(&mut self, f: &Field) {
        // the app knows the words of all fields but the one on a page, where they are what the field said when it was last drawn
        let t = if f.id == "word" { None } else { Some(self.text(&f.id)) }; let whose = (f.id.clone(), self.whom(&f.id)); let Some(e) = &mut self.edit else { return }; if let Some(t) = t { e.take(whose, &t); } else if e.whose != whose { e.take(whose, &f.text); }
    }
    /// The first line's top: in the middle of a field one line high, at the top of a taller one.
    fn words_top(f: &Field, lead: f32) -> f32 { let line = if f.h < f.size * 2.0 { f.h } else if f.lines { return f.y } else { f.size * 1.45 }; f.y + (line - lead) / 2.0 }
    /// Which place in the words this point in the window is.
    fn words_at(&mut self, x: f32, y: f32) -> Option<(usize, bool)> {
        let f = self.field.clone()?; let mut e = self.edit.take()?; e.measure(self.kit(), &f); let row = ((y - Self::words_top(&f, e.stops.lead) + e.slid[1]) / e.stops.lead.max(1.0)).floor().clamp(0.0, e.stops.rows.len() as f32 - 1.0) as usize;
        let at = e.nearest(x - f.x + e.slid[0], if f.lines { row } else { 0 }); self.edit = Some(e); Some(at)
    }
    /// The hand came down on the words: once for a place, twice for a word, three times for all of it.
    fn words_point(&mut self, times: u32, keep: bool) {
        let Some([x, y]) = self.edit.as_mut().and_then(|e| e.down.take()) else { return }; if let Some(f) = self.field.clone() { self.sync(&f); } let Some((to, tail)) = self.words_at(x, y) else { return }; let secret = self.field.as_ref().is_some_and(|f| f.secret);
        self.editing(|e, _| { e.draft = None; e.goal = None; match times { 2 if !secret => { let w = e.word(to); (e.from, e.at, e.tail) = (w.start, w.end, false); } 0 | 1 => { e.go(to, keep); e.tail = tail; } _ => (e.from, e.at, e.tail) = (0, e.text.len(), false) } let first = if times < 2 { e.from..e.from } else { e.chosen() }; e.held = Some((times, first)); false });
    }
    /// After the app has said where its field is: the words are brought up to date, and the keys taken if they were waited for.
    pub(super) fn words_frame(&mut self) {
        if self.edit.is_none() { return; }
        let Some(f) = self.field.clone() else { if self.typing { self.is_typing(false); } return };
        if f.id == "word" { let w = (f.id.clone(), None); if let Some(e) = &mut self.edit { e.take(w, &f.text); } } else { self.sync(&f); }
        let Some(e) = &mut self.edit else { return }; if !std::mem::take(&mut e.due) { return; }
        let all = f.id == "word" && e.down.is_none(); (e.from, e.at, e.tail, e.since) = (if all { 0 } else { e.text.len() }, e.text.len(), false, self.time);
        self.is_typing(true); self.words_point(1, false); if let Some(e) = &mut self.edit { e.held = None; }
    }
    /// What is being typed row by row, and where the selection was begun and the caret stands: (row, letter). (A password is dots here too.)
    pub fn words_read(&self) -> Option<(Vec<Row>, [(usize, usize); 2])> {
        let (f, e) = (self.field.as_ref()?, self.edit.as_ref()?); if !self.typing { return None; } let lead = e.stops.lead; let (ox, oy) = (f.x - e.slid[0], Self::words_top(f, lead) - e.slid[1]);
        let mut rows: Vec<Row> = vec![]; let mut row = usize::MAX; let mut place = [None; 2]; let ends = [e.from, e.at];
        for s in &e.stops.all {
            if s.row != row || rows.last().is_none_or(|r| r.long.len() >= 250) { row = s.row; rows.push(Row { at: [ox + s.x, oy + s.row as f32 * lead, 0.0, lead], ..Row::default() }); }
            let k = rows.len() - 1; let r = &mut rows[k]; for (p, at) in place.iter_mut().zip(ends) { if s.from <= at && at < s.to { *p = Some((k, r.long.len())); } }
            let dot = DOT.to_string(); let t = if f.secret { dot.as_str() } else { &e.text[s.from..s.to] }; if s.word && !space(&e.text, s.from) { r.words.push(r.long.len() as u8); } r.text.push_str(t); r.long.push(t.len().min(255) as u8); r.x.push(ox + s.x - r.at[0]); r.wide.push(s.w); r.at[2] = r.at[2].max(ox + s.x + s.w - r.at[0]);
        }
        if rows.is_empty() || e.text.ends_with('\n') { rows.push(Row { at: [ox, oy + (e.stops.rows.len().max(1) - 1) as f32 * lead, 0.0, lead], ..Row::default() }); }
        let end = (rows.len() - 1, rows.last().map_or(0, |r| r.long.len())); Some((rows, place.map(|p| p.unwrap_or(end))))
    }
    /// The words in the field, what is chosen of them, the caret.
    pub(super) fn words_draw(&mut self, pen: &mut Pen) {
        let Some(f) = self.field.clone() else { return }; let Some(mut e) = self.edit.take() else { return }; e.measure(pen.kit, &f);
        let (lead, top, px) = (e.stops.lead, Self::words_top(&f, e.stops.lead), pen.kit.px); let (row, x) = e.spot(e.at, e.tail); let wide = e.stops.all.iter().map(|s| s.x + s.w).fold(0.0, f32::max); let tall = e.stops.rows.len() as f32 * lead; let high = if f.lines { f.h.max(lead) } else { lead };
        // the caret is always in sight, and there is no gap at the end
        let slide = |slid: f32, a: f32, b: f32, room: f32, all: f32| slid.max(b - room).min(a).clamp(0.0, (all - room).max(0.0));
        e.slid = if self.typing { [if f.lines { 0.0 } else { slide(e.slid[0], x, x + 1.5, f.w, wide + 1.5) }, if f.lines { slide(e.slid[1], row as f32 * lead, (row + 1) as f32 * lead, high, tall) } else { 0.0 }] } else { [0.0; 2] };
        let (ox, oy) = (f.x - e.slid[0], top - e.slid[1]); let clip = std::mem::replace(&mut pen.clip, [f.x - 1.0, top - if f.lines { 0.0 } else { 6.0 }, f.x + f.w + 1.0, top + high + if f.lines { 2.0 } else { 6.0 }]); if f.page { /* (some letters reach out of their line) */ pen.clip = [f.x - 10.0, (top - 18.0).max(f.band[0]), f.x + f.w + 10.0, (top + high + 18.0).min(f.band[1])]; self.caret_at(row as f32 * lead, (row + 1) as f32 * lead); }
        // (it lies under a bar, or out of its frame: neither its words nor the caret are over that)
        let seen = if f.band == [0.0; 2] { NOCLIP } else { [NOCLIP[0], f.band[0], NOCLIP[2], f.band[1]] }; (pen.clip[1], pen.clip[3]) = (pen.clip[1].max(seen[1]), pen.clip[3].min(seen[3]));
        let at = |v: f32| (v * px).round() / px; let band = |pen: &mut Pen, r: &Range<usize>, dy: f32, h: f32, c: [f32; 4], new: f32| for (n, _) in e.stops.rows.iter().enumerate() {
            let mut b = [f32::INFINITY, f32::NEG_INFINITY]; for s in e.stops.all.iter().filter(|s| s.row == n && s.from >= r.start && s.from < r.end) { let w = if s.w == 0.0 { new } else { s.w }; b = [b[0].min(s.x), b[1].max(s.x + w)]; }
            if b[1] > b[0] { let (l, r) = (at(ox + b[0]), at(ox + b[1])); pen.flat([l, at(oy + n as f32 * lead + dy), r - l, h], c, 0.0, 0, 0.0, None); }
        };
        let awake = self.typing && self.stand.is_none(); let chosen = e.chosen(); if awake && !chosen.is_empty() && e.draft.is_none() { band(pen, &chosen, 0.0, lead, [e.ink[0], e.ink[1], e.ink[2], if self.front { 0.42 } else { 0.22 }], f.size * 0.3); }
        // word by word: a letter more is one small picture more, not the whole text again
        let (l, c) = (Look { max: f32::INFINITY, ..look(&f) }, [f.ink[0], f.ink[1], f.ink[2], 1.0]); let mut k = 0;
        while k < e.stops.all.len() {
            let a = e.stops.all[k]; let mut n = k + 1; let mut left = a.x; while let Some(s) = e.stops.all.get(n) && s.row == a.row && s.back == a.back && !(s.word && !f.secret) { left = left.min(s.x); n += 1; }
            let y = oy + a.row as f32 * lead; if y + lead > pen.clip[1] && y < pen.clip[3] && !space(&e.text, a.from) { let t = shown(&f, &e.text[a.from..e.stops.all[n - 1].to]); pen.typed(ox + left, y, t.trim_end_matches('\n'), face(&f), l, c); } k = n;
        }
        if let Some((all, part)) = &e.draft { let y = lead / 2.0 + f.size * 0.56; band(pen, all, y, 1.0, [c[0], c[1], c[2], 0.6], 0.0); band(pen, part, y, 2.0, c, 0.0); }
        let h = f.size * 1.3; let r = [at(ox + x), at(oy + row as f32 * lead + (lead - h) / 2.0), (px.round() / px).max(1.0), h]; e.stand = Some(r); let since = self.time - e.since;
        if awake && self.front && (chosen.is_empty() || e.draft.is_some()) && (e.blink <= 0.0 || since > TIRED || (since / e.blink) as u32 % 2 == 0) { pen.clip = if f.page { NOCLIP } else { seen }; if r[0] <= f.x + f.w + 1.5 { pen.flat(r, c, 0.0, 0, 0.0, None); } }
        pen.clip = clip; self.edit = Some(e);
    }
}

#[cfg(test)] mod tests {
    use super::*;
    fn open() -> App {
        let mut a = App::new(serde_json::from_str(include_str!("../../../house.json")).expect("the sample house reads")); (a.house.been, a.around_in) = (true, true);
        for f in ["inter-400", "inter-700", "thai-400", "thai-700", "arimo-400", "sarabun", "kosugi"] { a.kit().ty.add(f, std::fs::read(format!("../fonts/{f}.ttf")).expect("fonts/get.sh has run")); }
        a.manner("en", true); a.resize(1470.0, 849.0, 2.0, [0.0; 2]); a.clock(1_798_000_000_000, 420); a.words_own(0.53, [0.0, 0.47, 0.84]); a.key("4"); shell(&mut a); a
    }
    /// What a shell does after every touch and key.
    fn shell(a: &mut App) { for _ in 0..30 { a.frame(); for x in a.asks() { match x { Ask::Focus => a.words_hold(true), Ask::Blur => a.words_hold(false), _ => {} } } a.tick(0.01); } a.frame(); }
    fn text(a: &App) -> &str { &a.edit.as_ref().unwrap().text }
    fn chosen(a: &App) -> &str { let e = a.edit.as_ref().unwrap(); &e.text[e.chosen()] }
    fn at(a: &App) -> usize { a.edit.as_ref().unwrap().at }
    fn keys(a: &mut App, k: &str) { for k in k.split(' ') { let (mut n, mut keep, mut far) = (k, false, false); while let Some((m, r)) = n.split_once('+') { match m { "s" => keep = true, _ => far = true } n = r; } a.words_key(n, keep, far); } }
    /// Where a place in the words is, in the window.
    fn point(a: &mut App, i: usize) -> (f32, f32) { a.frame(); let f = a.field().unwrap(); let e = a.edit.as_ref().unwrap(); let (row, x) = e.spot(i, false); (f.x + x - e.slid[0], App::words_top(&f, e.stops.lead) + (row as f32 + 0.5) * e.stops.lead - e.slid[1]) }

    #[test] fn a_chat_is_written_in_at_once_and_sent() {
        let mut a = open(); assert!(a.words_held(), "the chats open with the caret in the field"); let to = a.chat.unwrap(); let n = a.house.talk(to).len();
        for c in "hey you".chars() { a.words_in(&c.to_string()); } assert_eq!(a.field().map(|f| f.text), Some("hey you".into()), "also before the next picture"); a.frame(); assert_eq!(a.field().map(|f| f.text), Some("hey you".into()));
        keys(&mut a, "return"); assert_eq!(text(&a), "", "a letter typed before the next picture starts a new message"); assert_eq!(a.field().map(|f| f.text), Some(String::new())); a.words_in("x"); assert_eq!(text(&a), "x"); let t = a.house.talk(to); assert_eq!((t.len(), t[n].text.as_str()), (n + 1, "hey you"));
        keys(&mut a, "back"); keys(&mut a, "s+return"); a.words_in("b"); assert_eq!(text(&a), "\nb", "Shift and Return is a new line"); assert_eq!(a.house.talk(to).len(), n + 1);
    }
    #[test] fn the_caret_goes_by_letters_words_and_rows() {
        let mut a = open(); a.words_in("one two  three"); keys(&mut a, "home"); assert_eq!(at(&a), 0); keys(&mut a, "c+right"); assert_eq!(at(&a), 4); keys(&mut a, "c+right"); assert_eq!(at(&a), 9); keys(&mut a, "c+right c+right"); assert_eq!(at(&a), 14); keys(&mut a, "c+left"); assert_eq!(at(&a), 9);
        keys(&mut a, "c+s+left"); assert_eq!(chosen(&a), "two  "); keys(&mut a, "right"); assert_eq!((at(&a), chosen(&a)), (9, ""), "an arrow lets go at that end"); keys(&mut a, "c+back"); assert_eq!(text(&a), "one three"); keys(&mut a, "c+delete"); assert_eq!(text(&a), "one ");
        a.words_in("\nsecond row\n"); assert_eq!(a.edit.as_ref().unwrap().stops.rows.len(), 3); keys(&mut a, "up"); assert_eq!(at(&a), 5); keys(&mut a, "end"); assert_eq!(at(&a), 15); keys(&mut a, "up"); assert_eq!(at(&a), 4); keys(&mut a, "down"); assert_eq!(at(&a), 15, "back to where it was across"); keys(&mut a, "c+home s+c+end"); assert_eq!(chosen(&a), "one \nsecond row\n");
    }
    #[test] fn thai_is_stepped_over_by_letters_and_taken_away_by_marks() {
        let mut a = open(); a.words_in("กี่ที่"); keys(&mut a, "home right"); assert_eq!(&text(&a)[..at(&a)], "กี่"); keys(&mut a, "back"); assert_eq!(text(&a), "กีที่", "the tone alone"); keys(&mut a, "delete"); assert_eq!(text(&a), "กี", "all of the next letter"); keys(&mut a, "back back back"); assert_eq!(text(&a), "");
        a.words_in("ฉันรักแมวมาก"); keys(&mut a, "c+left"); assert_eq!(&text(&a)[at(&a)..], "มาก", "words without spaces are words"); keys(&mut a, "c+left"); assert_eq!(&text(&a)[at(&a)..], "แมวมาก");
        let (x, y) = point(&mut a, "ฉันรักแม".len()); assert!(a.words_down(x, y, 2, false)); assert_eq!(chosen(&a), "แมว"); a.words_up();
    }
    #[test] fn an_emoji_is_one_thing() {
        let mut a = open(); a.words_in("hi 👨‍👩‍👧🇹🇭❤️ok"); keys(&mut a, "end left left"); assert_eq!(&text(&a)[at(&a)..], "ok"); keys(&mut a, "left"); assert_eq!(&text(&a)[at(&a)..], "❤️ok"); keys(&mut a, "back"); assert_eq!(text(&a), "hi 👨‍👩‍👧❤️ok"); keys(&mut a, "back"); assert_eq!(text(&a), "hi ❤️ok"); keys(&mut a, "delete"); assert_eq!(text(&a), "hi ok");
    }
    #[test] fn what_was_typed_can_be_undone_word_by_word() {
        let mut a = open(); for c in "one two".chars() { a.words_in(&c.to_string()); } keys(&mut a, "undo"); assert_eq!(text(&a), "one "); keys(&mut a, "undo undo"); assert_eq!(text(&a), ""); keys(&mut a, "undo"); assert_eq!(text(&a), ""); keys(&mut a, "redo redo redo redo"); assert_eq!(text(&a), "one two");
        keys(&mut a, "all"); assert_eq!(a.words_take(true).as_deref(), Some("one two")); assert_eq!(text(&a), ""); keys(&mut a, "undo"); assert_eq!((text(&a), chosen(&a)), ("one two", "one two")); a.words_in("x"); assert_eq!(text(&a), "x", "what is chosen is written over");
        keys(&mut a, "return"); keys(&mut a, "undo"); assert_eq!(text(&a), "", "what was sent does not come back");
    }
    #[test] fn an_input_method_composes_in_place() {
        let mut a = open(); a.words_in("ab"); keys(&mut a, "left"); a.words_draft("に", None); a.words_draft("にほ", None); a.words_draft("日本", Some((0, 6))); assert_eq!(text(&a), "a日本b"); assert_eq!(a.edit.as_ref().unwrap().draft, Some((1..7, 1..7)));
        a.frame(); assert_eq!(a.field().map(|f| f.text), Some("a日本b".into()), "the field makes room for it"); a.words_draft("", None); a.words_in("日本"); assert_eq!((text(&a), at(&a)), ("a日本b", 7)); assert!(a.edit.as_ref().unwrap().draft.is_none()); keys(&mut a, "undo"); assert_eq!(text(&a), "ab");
        a.words_draft("か", None); a.words_draft("", None); assert_eq!(text(&a), "ab", "given up"); a.words_in("日"); a.frame(); let c = a.words_caret(); a.words_draft("ん", None); a.frame(); assert!(a.words_caret().unwrap()[0] > c.unwrap()[0], "its list of choices goes along");
    }
    #[test] fn the_mouse_puts_the_caret_and_chooses() {
        let mut a = open(); a.words_in("some words to choose"); let (x, y) = point(&mut a, 5); assert!(a.words_here(x, y)); assert!(a.words_down(x + 0.5, y, 1, false)); assert_eq!(at(&a), 5); let (x, y) = point(&mut a, 10); assert!(a.words_drag(x, y + 60.0)); assert_eq!(chosen(&a), "words"); assert!(a.words_up() && !a.words_up());
        let (x, y) = point(&mut a, 7); a.words_down(x, y, 2, false); let (x, y) = point(&mut a, 16); a.words_drag(x, y); assert_eq!(chosen(&a), "words to choose", "by whole words"); let (x, y) = point(&mut a, 1); a.words_drag(x, y); assert_eq!(chosen(&a), "some words"); a.words_up(); a.words_down(x, y, 3, false); assert_eq!(chosen(&a), "some words to choose"); a.words_up();
        let (x, y) = point(&mut a, 4); a.words_down(x, y, 1, false); a.words_up(); let (x, y) = point(&mut a, 10); a.words_down(x, y, 1, true); assert_eq!(chosen(&a), " words", "with Shift, from where the caret was"); a.words_up(); assert!(!a.words_down(20.0, 400.0, 1, false), "elsewhere it is not for the words");
    }
    #[test] fn a_password_is_dots_and_stays_here() {
        let mut a = open(); a.act(Act::Door); shell(&mut a); a.words_in("me"); assert_eq!(a.field().map(|f| f.id), Some("login".into())); keys(&mut a, "tab"); shell(&mut a); assert_eq!(a.field().map(|f| f.id), Some("pass".into())); assert!(a.words_held());
        a.words_in("sécret"); assert_eq!(a.text("pass"), "sécret"); keys(&mut a, "home right right right"); assert_eq!(at(&a), 4); keys(&mut a, "all"); assert_eq!(a.words_take(true), None); assert_eq!(text(&a), "sécret"); a.words_draft("か", None); assert_eq!(text(&a), "sécret"); keys(&mut a, "end back"); assert_eq!(text(&a), "sécre"); keys(&mut a, "tab"); shell(&mut a); assert_eq!(text(&a), "me"); keys(&mut a, "undo"); assert_eq!(text(&a), "me", "each field has its own past");
    }
    #[test] fn a_long_line_slides_and_many_rows_scroll() {
        let mut a = open(); a.key("find"); shell(&mut a); a.words_in(&"wide ".repeat(40)); a.frame(); let f = a.field().unwrap(); let c = a.words_caret().unwrap(); assert!(c[0] > f.x + f.w - 12.0 && c[0] <= f.x + f.w + 1.0, "{c:?} {f:?}"); keys(&mut a, "home"); a.frame(); assert!((a.words_caret().unwrap()[0] - f.x).abs() < 1.0);
        let mut a = open(); a.words_in(&"row\n".repeat(12)); a.frame(); a.frame(); let (f, c) = (a.field().unwrap(), a.words_caret().unwrap()); assert!(c[1] > f.y && c[1] + c[3] <= f.y + f.h + 2.0, "{c:?} {f:?}"); keys(&mut a, "c+home"); a.frame(); assert!(a.words_caret().unwrap()[1] < f.y + 8.0);
    }
    #[test] fn a_screen_reader_is_told_letters_and_the_caret() {
        let mut a = open(); let (r, p) = a.words_read().expect("the caret is in the field"); assert_eq!((r.len(), r[0].text.as_str(), p), (1, "", [(0, 0); 2]), "also when nothing is written");
        a.words_in("กี่ hi\nyou"); a.frame(); let (r, p) = a.words_read().unwrap(); assert_eq!((r[0].text.as_str(), r[1].text.as_str()), ("กี่ hi\n", "you")); assert_eq!(r[0].long, [9, 1, 1, 1, 1], "a letter with its marks is one"); assert_eq!((r[0].words.as_slice(), r[1].words.as_slice()), ([0, 2].as_slice(), [0].as_slice())); assert_eq!(p, [(1, 3); 2]);
        assert!(r[1].at[1] > r[0].at[1] && r[0].x[2] > r[0].x[1] && r[0].at[2] > 20.0); keys(&mut a, "c+s+left"); a.frame(); assert_eq!(a.words_read().unwrap().1, [(1, 3), (1, 0)]);
        a.words_in("\n"); a.frame(); let (r, p) = a.words_read().unwrap(); assert_eq!((r.len(), r[2].text.as_str(), p[1]), (3, "", (2, 0)));
    }
    #[test] fn a_letter_typed_anywhere_starts_talking_and_emoji_come_from_the_picker() {
        let mut a = open(); keys(&mut a, "escape"); assert!(!a.words_held()); a.words_in("h"); assert!(a.words_held()); assert_eq!(text(&a), "h"); a.words_in("ey"); keys(&mut a, "left"); let to = a.taker().expect("open"); a.act(Act::Pick(pick::Do::Open(pick::For::Talk(to), pick::Tab::Emoji))); a.act(Act::Pick(pick::Do::Put(0))); a.frame(); let t = text(&a).to_string(); assert!(t.starts_with("hey") && t.len() > 3); assert_eq!(at(&a), t.len());
        let other = a.talks()[1]; a.act(Act::Open(other)); shell(&mut a); assert_eq!(text(&a), "", "somebody else, other words"); keys(&mut a, "undo"); assert_eq!(text(&a), ""); let first = a.talks().into_iter().find(|t| a.drafts.contains_key(t) && *t != other).unwrap(); a.act(Act::Open(first)); shell(&mut a); assert_eq!(text(&a), t);
    }
}
