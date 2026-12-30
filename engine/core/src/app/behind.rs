//! What somebody has behind their whole page in place of what the year has there: a photo of theirs, a cloth of any year, or a film. The page stays
//! one that can be read, whatever that is: as much of the year's own paper lies over it as the words on it need, and that is worked out from the
//! picture, so that a dark one on a black page is seen as it is and a bright one is only a shimmer (`board::veil`).
use super::{suit::{Row, Year}, *};
use crate::board::{self, Behind, Board, Lies};
use warren_page::Page;

/// Every cloth there is, by the name of its picture, and how large one of it lies: what each year has behind everything, then what it is otherwise known by.
/// A new year brings its own. The rest are those that letters are cut from.
pub(super) static CLOTHS: Row<(String, [f32; 2])> = Row::of(|| {
    let mut v: Vec<(String, [f32; 2])> = vec![]; let mut one = |art: String, z: [f32; 2]| if z[0] > 0.0 && !v.iter().any(|o| o.0 == art) { v.push((art, z)); };
    for y in Year::all() { if let Some(b) = board::of(y.id()) && let Some(a) = b.ground.a.and_then(|a| b.art.get(a)) { one(format!("era/{}", a.0), if b.ground.z[0] > 0.0 { b.ground.z } else { [a.1, a.2] }); } if let Some((art, z)) = y.least().cloth { one(art.into(), z); } }
    for (art, z) in [("era/crystal.jpg", 260.0), ("era/satin.jpg", 420.0)] { one(art.into(), [z; 2]); } v
});
/// Which film a page has behind it: its place among `WORLDS`.
pub(super) fn film(ground: &str) -> Option<usize> { let id = ground.strip_prefix("scene/")?; WORLDS.iter().position(|w| w.id == id) }
/// Never less than this over a picture: what is in it goes on under small words.
const LEAST: f32 = 0.3;

impl App {
    /// The film behind this page, when it is the page itself that is looked at and not a picture of it.
    pub(super) fn film_behind(&self, i: usize) -> Option<usize> { self.worn(i)?; film(&self.house.rooms[i].era.as_ref()?.ground) }
    /// Which film has to run for somebody's page.
    pub(super) fn film_of(&self, i: usize) -> Option<usize> { if self.worn(i).is_none() { Some(self.world(i)) } else { self.film_behind(i) } }
    /// `live`: the page itself, behind which a film runs. In a picture of it that film stands still.
    pub(super) fn laid_behind(&mut self, e: &Page, b: &'static Board, live: bool) -> Option<Behind> {
        if e.ground.is_empty() { return None; } let cloth = CLOTHS.iter().find(|c| c.0 == e.ground).map(|c| c.1); let film = film(&e.ground); if film.is_none() && e.ground.starts_with("scene/") { return None; } // (one that a newer app has)
        let pic = match film { Some(n) => Pic::Poster(n as u32), None => self.pic(&e.ground) }; let dye = |c: [f32; 3]| if e.hue == 0.0 { c } else { board::turned(c, e.hue) }; let mut ends = self.touch.light.ends(pic).unwrap_or([[0.0; 3], [1.0; 3]]); if film.is_some() { ends = [ends[0].map(|v| (v - 0.08).max(0.0)), ends[1].map(|v| (v + 0.08).min(1.0))]; }
        let own = |c: [f32; 4]| dye([c[0], c[1], c[2]]); let paper = own(b.ground.c.unwrap_or_else(|| era::hex(Year::like(&e.id).least().paper))); let words = |v: &[([f32; 3], f32)]| v.iter().map(|w| (dye(w.0), w.1)).collect::<Vec<_>>(); let (bare, on) = (words(&b.base.bare), words(&b.base.on));
        let sheet = b.base.sheets.first().and_then(|n| if let board::What::Box { c, .. } = &b.draw[*n].what { Some(own(*c)) } else { None }).unwrap_or(paper);
        Some(Behind { pic, lies: match (cloth, film) { (Some(z), _) => Lies::Tiled(z), (_, Some(_)) if live => Lies::Open, _ => Lies::Whole }, paper, veil: if bare.is_empty() { 0.0 } else { board::veil(paper, bare.into_iter(), ends).max(LEAST) }, sheet: board::veil(sheet, on.into_iter(), ends).max(LEAST) })
    }
}
