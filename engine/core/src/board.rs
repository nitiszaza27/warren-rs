//! The pages of an older web that Warren has (eras/), laid out once by `warren-draw`.
pub use warren_draw::board::*;
use crate::app::{Once, pages};

fn read(end: &str, k: usize) -> Vec<(&'static str, Board)> { pages().map(|(y, p)| (y, Board::read(p[k]).unwrap_or_else(|e| panic!("eras/{y}{end}: {e}")))).collect() }
/// Every era there is, oldest first, as it lies on a desk.
pub fn all() -> &'static [(&'static str, Board)] { static B: Once<(&str, Board)> = Once::new(); B.get(|| read(".json", 0)) }
/// The same years laid out for a phone. Everything in them has the names it has on the wide ones.
pub fn phones() -> &'static [(&'static str, Board)] { static B: Once<(&str, Board)> = Once::new(); B.get(|| read(".phone.json", 1)) }
pub fn of(id: &str) -> Option<&'static Board> { all().iter().find(|b| b.0 == id).map(|b| &b.1) }
pub fn small(id: &str) -> Option<&'static Board> { phones().iter().find(|b| b.0 == id).map(|b| &b.1) }
