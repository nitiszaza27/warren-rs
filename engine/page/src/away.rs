//! What was put away stays away in another year. See "Put away" in lib.rs. What somebody did last with their words counts: `hide` and
//! `show` speak for every year, `wear` for nothing but how the page looks, and going to another year and back gives the same page.
//!
//! What they said is in two places. `off` with a part: they put it away, in that year. `back`: words that can be seen although such a part
//! of another year has them (it stays away there because of what else is in it). `wear` changes neither. A part with `off` and `too` is away
//! only because of what they said in another year; it follows from the rest, so it is worked out again and never handed on.
use crate::{Moved, Page, Year, year};
use std::collections::BTreeMap;

/// a place in a year: is it for a photo, and what it is called ("pet" is both)
type Place = (bool, &'static str);
type Parts = BTreeMap<String, Moved>;
fn name(s: &Place) -> String { format!("{}.{}", if s.0 { "photos" } else { "words" }, s.1) }
/// Does `part` lie on `on`, or is it that?
fn lies_on(y: &'static Year, part: &str, on: &str) -> bool { let mut p = y.part(part); for _ in 0..8 { let Some(q) = p else { break }; if q.id == on { return true; } p = q.up.and_then(|o| y.part(o)); } false }
fn hidden(y: &'static Year, moved: &Parts, part: &str) -> bool { moved.iter().any(|(k, m)| m.off && lies_on(y, part, k)) }
fn all(y: &'static Year) -> impl Iterator<Item = (Place, &'static str)> { y.words.iter().map(|w| ((false, w.id), w.part)).chain(y.photos.iter().map(|w| ((true, w.id), w.part))) }
/// Every place in a part, and in those that lie on it.
fn held(y: &'static Year, part: &str) -> Vec<Place> { all(y).filter(|(_, q)| lies_on(y, q, part)).map(|p| p.0).collect() }
/// Is something of its owner's in it?
fn filled(p: &Page, s: &Place) -> bool { if s.0 { p.photos.contains_key(s.1) } else { p.words.get(s.1).is_some_and(|t| !t.trim().is_empty()) } }
/// Every place they put away, in any year.
fn said(p: &Page) -> Vec<Place> { let worn = std::iter::once((&p.id, &p.moved)); worn.chain(&p.before).filter_map(|(id, m)| Some((year(id)?, m))).flat_map(|(y, m)| m.iter().filter(|m| m.1.off && !m.1.too).flat_map(move |m| held(y, m.0))).collect() }

/// After anything that has to do with it. What can be seen now is seen because they want it; and what is away in another year is away here.
pub(crate) fn follow(p: &mut Page) {
    let Some(y) = year(&p.id) else { return }; let said = said(p); let were = std::mem::take(&mut p.back); let mut back: Vec<String> = all(y).filter(|(s, part)| filled(p, s) && !hidden(y, &p.moved, part)).map(|s| name(&s.0)).chain(were).filter(|n| said.iter().any(|s| name(s) == *n)).collect(); back.sort(); back.dedup(); p.back = back; along(p, y, &said);
}
fn along(p: &mut Page, y: &'static Year, said: &[Place]) {
    for m in p.moved.values_mut().filter(|m| m.too) { (m.off, m.too) = (false, false); }
    let too: Vec<&str> = all(y).filter(|(s, part)| filled(p, s) && said.contains(s) && !p.back.contains(&name(s)) && !hidden(y, &p.moved, part)).map(|s| s.1).collect();
    for q in too.iter().filter(|q| !too.iter().any(|on| on != *q && lies_on(y, q, on))) { let m = p.moved.entry(q.to_string()).or_default(); (m.off, m.too) = (true, true); } plain(&mut p.moved);
}
fn plain(m: &mut Parts) { m.retain(|_, m| *m != Moved::default()); }

/// The page puts on another year.
pub(crate) fn wear(p: &mut Page, y: &'static Year) {
    follow(p); let was = std::mem::replace(&mut p.id, y.id.into()); let mut left = std::mem::take(&mut p.moved); for m in left.values_mut().filter(|m| m.too) { (m.off, m.too) = (false, false); } plain(&mut left);
    p.before.remove(&was); if !left.is_empty() && !was.is_empty() { p.before.insert(was, left); } p.moved = p.before.remove(y.id).unwrap_or_default(); let said = said(p); along(p, y, &said);
}
/// Its owner puts a part away, or brings it back, and with it what is in it: in every year that has that.
pub(crate) fn hide(p: &mut Page, y: &'static Year, part: &str) { let m = p.moved.entry(part.into()).or_default(); (m.off, m.too) = (true, false); let these = held(y, part); p.back.retain(|n| !these.iter().any(|s| name(s) == *n)); follow(p); }
pub(crate) fn show(p: &mut Page, y: &'static Year, part: &str) {
    if let Some(m) = p.moved.get_mut(part) { (m.off, m.too) = (false, false); } plain(&mut p.moved); follow(p); let these = held(y, part); let mut before = std::mem::take(&mut p.before);
    // it is back in the years before as well, unless something else in the same part there is still away
    for (id, m) in &mut before { let Some(w) = year(id) else { continue }; for (_, m) in m.iter_mut().filter(|(k, m)| m.off && { let theirs = held(w, k); theirs.iter().any(|s| these.contains(s)) && theirs.iter().filter(|s| filled(p, s)).all(|s| p.back.contains(&name(s))) }) { m.off = false; } plain(m); }
    before.retain(|_, m| !m.is_empty()); p.before = before; follow(p);
}
/// The parts that are away and have something of their owner's in them.
pub(crate) fn parts(p: &Page, y: &'static Year) -> Vec<String> { let mut o: Vec<String> = vec![]; for (s, part) in all(y) { if filled(p, &s) && hidden(y, &p.moved, part) && !o.iter().any(|q| q == part) { o.push(part.into()); } } o }
