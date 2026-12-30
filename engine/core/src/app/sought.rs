//! Going to somebody, or to some talk, by typing: the field at the top (Cmd or Ctrl and K put you in it). Whoever you know comes first, then what is
//! talked in, then everybody else, then what was said (recall.rs); up and down choose among them, return goes there, and escape takes you back to where you were.
use super::{bar::solid, stand::{End, Stands}, *};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Found { Who(usize), Talk(To), Crew(usize), /// something that was said (recall.rs)
    Line(usize) }
/// So many talks at the most: what one means is among the last ones, or it takes another letter.
const TALKS: usize = 6;
const PLATE: f32 = 72.0;

#[derive(Default)]
pub(super) struct Sought { /// which of them return would go to; a key chose it, and it has to come into sight; that moved what lies there
    at: usize, keys: bool, moved: bool, pub(super) again: bool, /// where each lies, as far as they are drawn
    lie: Vec<(Found, [f32; 4])>, /// where one was before the keys brought one here
    from: Option<ways::Way>, /// how the keys that put one there are written on this machine
    by: String }

impl App {
    /// This machine has keys, and those that lead to the field are called this ("⌘K").
    pub fn keyed(&mut self, seek: &str) { self.sought.by = seek.into(); }
    /// So it says beside the field, where nothing is typed yet: `r` is its right end, `room` what is free there.
    pub(super) fn sought_hint(&self, pen: &mut Pen, [r, y]: [f32; 2], room: f32) { let t = &self.sought.by; if t.is_empty() { return; } let look = Look { size: 12.0, side: Side::Right, ..Look::default() }; if pen.kit.ty.measure(t, None, look).0 <= room { pen.text(r, y - 8.5, t, None, look, self.tone().soft, 1.0); } }
    fn sought_word(&self) -> String { self.text("find").trim().trim_start_matches('@').to_lowercase() }
    /// Talks by what they are called, or who is in them; crews by their name.
    fn talks_found(&self) -> Vec<Found> {
        let q = self.sought_word(); if q.is_empty() { return vec![]; } let has = |t: &str| t.to_lowercase().contains(&q); let named = |i: usize| { let r = &self.house.rooms[i]; has(&self.name(i)) || has(&r.handle) };
        let mut v: Vec<(bool, i64, Found)> = self.talks().into_iter().filter_map(|t| { let own = has(&self.title(t)); let by = match t { To::One(i) => named(i), To::Many(g) => self.house.groups[g].who.iter().filter_map(|w| self.house.find(w)).any(named), To::Under(_) => false }; (own || by).then(|| (!own, -self.said_last(t), Found::Talk(t))) }).collect();
        for c in 0..self.house.crews.len() { if !self.in_crew(&self.house.crews[c].id) { continue; } if has(&self.crew_name(c)) || self.crew_room(c).is_some_and(|i| has(&self.house.rooms[i].handle)) { v.push((false, i64::MIN, Found::Crew(c))); } for t in 0..self.house.crews[c].talks.len() { if let Some(t) = self.talk_of(c, t).filter(|t| has(&self.title(*t))) { v.push((false, -self.said_last(t), Found::Talk(t))); } } }
        v.sort_by_key(|f| (f.0, f.1)); v.truncate(TALKS); v.into_iter().map(|f| f.2).collect()
    }
    /// All of it, in the order it stands there.
    pub(super) fn sought(&self) -> [Vec<Found>; 4] { let (near, far): (Vec<usize>, Vec<usize>) = self.found().into_iter().partition(|i| *i == 0 || matches!(self.house.rooms[*i].bond, Bond::Friend | Bond::Asks | Bond::Asked)); let who = |v: Vec<usize>| v.into_iter().map(Found::Who).collect(); [who(near), self.talks_found(), who(far), self.recall_found()] }
    /// Is somebody choosing among what was found? Then up and down are for that.
    pub(super) fn sought_open(&self) -> bool { self.live == "find" && self.typing && self.place == Place::People && self.over.is_none() && !self.sought_word().is_empty() && self.sought().iter().any(|v| !v.is_empty()) }
    pub(super) fn sought_key(&mut self, k: &str) { let n = self.sought().iter().map(Vec::len).sum::<usize>(); let s = &mut self.sought; let at = s.at.min(n.saturating_sub(1)); (s.at, s.keys, s.moved) = (if k == "up" { at.saturating_sub(1) } else { (at + 1).min(n.saturating_sub(1)) }, true, true); self.asks.push(Ask::Tick); }
    /// Another letter: the first of them again.
    pub(super) fn sought_anew(&mut self) { (self.sought.at, self.sought.keys, self.sought.moved) = (0, false, false); }
    /// Return: there.
    pub(super) fn sought_go(&mut self) {
        if self.sought_word().is_empty() { return; } let v = self.sought().concat(); let Some(f) = v.get(self.sought.at.min(v.len().saturating_sub(1))).copied() else { return }; self.sought.from = None; if let Found::Line(k) = f { return self.act(Act::Recall(recall::Do::To(false, k))); } self.texts.remove("find"); self.sought_anew();
        self.act(match f { Found::Who(i) => Act::Card(i), Found::Talk(to) => Act::Open(to), Found::Crew(c) => Act::Crew(crews::Do::To(c)), Found::Line(k) => Act::Recall(recall::Do::To(false, k)) });
    }
    /// The keys put you in the field.
    pub(super) fn sought_by_key(&mut self) { let here = self.way(); let was = (self.place != Place::People).then_some(here); self.act(Act::Seek); self.sought_anew(); if was.is_some() { self.sought.from = was; } }
    /// Nobody is looked for after all: back to where the keys took you from. False when it was not they that did.
    pub(super) fn sought_back(&mut self) -> bool { if self.live != "find" || self.place != Place::People || self.over.is_some() { return false; } let Some(w) = self.sought.from.take() else { return false }; self.texts.remove("find"); self.asks.push(Ask::Blur); self.walk(w); true }
    pub(super) fn sought_past(&mut self) { self.sought.from = None; }

    /// What was found, from `y` on. Gives back how high it is.
    pub(super) fn sought_list(&mut self, pen: &mut Pen, [x, y, w]: [f32; 3]) -> f32 {
        let c = self.tone(); let [near, talks, far, lines] = self.sought(); let all: Vec<Found> = [near.clone(), talks.clone(), far.clone(), lines].concat(); self.sought.lie.clear(); let who = |v: &[Found]| v.iter().filter_map(|f| if let Found::Who(i) = f { Some(*i) } else { None }).collect::<Vec<usize>>(); let mut at = y; let (near, far) = (who(&near), who(&far));
        let title = |a: &App, pen: &mut Pen, at: &mut f32, t: &'static str| { pen.text(x, *at, a.tr(t), None, Look { size: 16.0, bold: true, ..Look::default() }, c.ink, 1.0); *at += 32.0; };
        at += self.cards(pen, &near, [x, at, w]);
        if !talks.is_empty() {
            if !near.is_empty() { at += 6.0; } title(self, pen, &mut at, "แชท"); let cols = ((w / 360.0) as usize).clamp(1, 3); let gap = 12.0; let cw = ((w + gap) / cols as f32 - gap).floor();
            for (n, f) in talks.iter().enumerate() { let r = [x + (n % cols) as f32 * (cw + gap), at + (n / cols) as f32 * PLATE, cw, PLATE - 8.0]; let r = if self.wide() { r } else { [r[0] - 6.0, r[1], r[2] + 12.0, r[3]] };
                match *f { Found::Talk(to) => match self.crew_of(to) { None => self.name_plate(pen, to, r), Some((k, _)) => { let (room, line) = (self.crew_room(k), self.crew_name(k)); let name = self.title(to); let line = format!("{name}: {line}"); self.stand(pen, room.map_or(to, To::One), r, Stands { line: &line, end: End::Nothing, act: Some(Act::Open(to)), ..Stands::default() }); } },
                    Found::Crew(k) => { let line = self.tr("แก๊ง").to_string(); if let Some(i) = self.crew_room(k) { self.stand(pen, To::One(i), r, Stands { line: &line, end: End::Nothing, act: Some(Act::Crew(crews::Do::To(k))), ..Stands::default() }); } } Found::Who(_) | Found::Line(_) => {} }
                self.sought.lie.push((*f, r)); }
            at += talks.len().div_ceil(cols) as f32 * PLATE;
        }
        if !far.is_empty() { if !talks.is_empty() { at += 14.0; title(self, pen, &mut at, "คนอื่นใน Warren"); } at += self.cards(pen, &far, [x, at, w]); }
        at += self.recall_part(pen, [x, at, w], at == y); self.sought_mark(pen, &all); at - y
    }
    /// Somebody's card or plate lies here.
    pub(super) fn sought_lies(&mut self, i: usize, r: [f32; 4]) { self.sought.lie.push((Found::Who(i), r)); }
    pub(super) fn sought_line(&mut self, k: usize, r: [f32; 4]) { self.sought.lie.push((Found::Line(k), r)); }
    /// What return goes to has a line around it, wherever there are keys: on a wide window, and as soon as one of them was pressed.
    fn sought_mark(&mut self, pen: &mut Pen, all: &[Found]) {
        if !self.typing || self.live != "find" || !self.wide() && !self.sought.keys { return; } let Some(f) = all.get(self.sought.at.min(all.len().saturating_sub(1))) else { return }; let Some((_, r)) = self.sought.lie.iter().find(|l| l.0 == *f).copied() else { return };
        pen.flat([r[0] - 5.0, r[1] - 5.0, r[2] + 10.0, r[3] + 10.0], solid(self.tone().ink), 16.0, 0, 2.0, None);
        // (far down: it comes into sight)
        if std::mem::take(&mut self.sought.moved) { let (top, foot) = (self.top + if self.wide() { 14.0 } else { 60.0 }, self.floor() - 14.0); let by = if r[1] < top { r[1] - top } else if r[1] + r[3] > foot { r[1] + r[3] - foot } else { 0.0 }; if by != 0.0 { let r = self.rolls.entry(Pane::People).or_default(); r[0] = (r[0] + by).max(0.0); r[1] = r[1].max(r[0]); self.sought.again = true; } }
    }
}
