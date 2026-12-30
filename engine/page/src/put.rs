//! Where a thing stands in another year, and on the phone. See "Two sizes" in lib.rs.
//!
//! What a thing says of itself (`on`, `x`, `y`, `w`, `r`) is its place on the wide page of the year that is worn. `at` has the others: "2007" the
//! wide page of a year worn before, "2007.phone" the phone's. One that is not in there is nobody's: it follows from the rule. A thing that came along to
//! a year where nobody put it is `loose`: it says where it was put in the year nearest to this one, for whoever does not know the rule.
use crate::{Moved, Page, Thing, Year, ratio, settle, year, years};
use serde::Serialize;
use serde_json::{Map, Value};

/// `x`, `y`: from the middle of the part it is `on`, in points of that very page: 1440 wide, or a phone's 390.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Put { #[serde(skip_serializing_if = "String::is_empty")] pub on: String, pub x: f32, pub y: f32, pub w: f32, #[serde(skip_serializing_if = "crate::nil")] pub r: f32, #[serde(flatten)] pub rest: Map<String, Value> }

pub(crate) fn small(year: &str) -> String { format!("{year}.phone") }
/// The year a place is of, and whether it is the phone's.
pub(crate) fn of(key: &str) -> Option<(&'static Year, bool)> { let (y, phone) = key.strip_suffix(".phone").map_or((key, false), |y| (y, true)); Some((year(y)?, phone)) }
impl Thing {
    fn put(&self) -> Put { Put { on: self.on.clone(), x: self.x, y: self.y, w: self.w, r: self.r, rest: Map::new() } }
    fn goes(&mut self, p: Put) { (self.on, self.x, self.y, self.w, self.r) = (p.on, p.x, p.y, p.w, p.r); }
    /// Where somebody put it on the phone's page of this year.
    pub fn on_phone(&self, year: &str) -> Option<&Put> { self.at.get(&small(year)) }
}

/// The page puts on `new`; it wore `was`.
pub(crate) fn wear(p: &mut Page, was: &str, new: &'static Year) {
    let far = |id: &str| { let n = |t: &str| t.parse::<i32>().unwrap_or(0); (n(id) - n(new.id)).abs() };
    for t in &mut p.things {
        // (one that is on a part this year does not have came along before that was written down: nobody put it here)
        if !was.is_empty() && !t.loose && (t.on.is_empty() || year(was).is_none_or(|y| y.part(&t.on).is_some())) { let here = t.put(); t.at.insert(was.into(), here); }
        if let Some(here) = t.at.remove(new.id) { t.goes(here); t.loose = false; }
        else if let Some(k) = years().iter().map(|y| y.id).filter(|k| t.at.contains_key(*k)).min_by_key(|k| (far(k), n_of(k))) { let near = t.at[k].clone(); t.goes(Put { rest: Map::new(), ..near }); t.loose = true; }
    }
    let left: std::collections::BTreeMap<String, Moved> = std::mem::take(&mut p.phone); if !left.is_empty() && !was.is_empty() { p.before.insert(small(was), left); } p.phone = p.before.remove(&small(new.id)).unwrap_or_default();
}
fn n_of(k: &str) -> i32 { k.parse().unwrap_or(0) }

/// Things and parts can only be put on parts the phone has.
pub(crate) fn there(year: &str, part: &str) -> Result<(), String> { settle::small(year, part).map(|_| ()).ok_or_else(|| format!("the phone's page of {year} has no part \"{part}\"")) }
/// A thing is put somewhere on the phone, and nowhere else. What is not said stays as it is there; `Seen` in ops.rs has put it down where it was seen.
pub(crate) fn thing(p: &mut Page, id: &str, [x, y, s, r, w]: [Option<f32>; 5], on: Option<&str>) -> Result<(), String> {
    let worn = p.id.clone(); let mut to = p.thing(id).and_then(|t| t.on_phone(&worn)).cloned().unwrap_or_default();
    if let Some(on) = on { to.on = on.into(); } if let Some(v) = x { to.x = v; } if let Some(v) = y { to.y = v; } if let Some(v) = r { to.r = v; } if let Some(v) = w { to.w = v; } if let Some(s) = s { to.w *= s; } there(&worn, &to.on)?;
    (to.x, to.y, to.w, to.r) = (crate::round(to.x, 10.0), crate::round(to.y, 10.0), crate::round(to.w, 10.0), crate::round(to.r, 10000.0)); if let Some(t) = p.things.iter_mut().find(|t| t.id == id) { t.at.insert(small(&worn), to); } Ok(())
}
/// A part of the year is put somewhere on the phone, and nowhere else.
pub(crate) fn part(p: &mut Page, id: &str, [x, y, s, r]: [Option<f32>; 4]) -> Result<(), String> {
    there(&p.id, id)?; let mut m = p.phone.get(id).cloned().unwrap_or_else(|| {
        // as it is seen there now: as far as on the wide page, for its size
        let (wide, k) = (p.moved.get(id).cloned().unwrap_or_default(), year(&p.id).and_then(|y| y.part(id)).zip(settle::small(&p.id, id)).map_or([1.0; 2], |(q, here)| ratio(q.at, here))); Moved { x: crate::round(wide.x * k[0], 10.0), y: crate::round(wide.y * k[1], 10.0), s: wide.s, r: wide.r, ..Moved::default() }
    });
    if let Some(v) = x { m.x = crate::round(v, 10.0); } if let Some(v) = y { m.y = crate::round(v, 10.0); } if let Some(v) = s { m.s = crate::round(v, 1000.0); } if let Some(v) = r { m.r = crate::round(v, 10000.0); } p.phone.insert(id.into(), m); Ok(())
}
