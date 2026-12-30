//! Warren itself: the whole app, and not one call to a system. A shell hands in touches, answers and the time, and does what is asked (`app::Ask`).
//! How it draws is a crate of its own (`warren-draw`), under the names it has always had here.
#![forbid(unsafe_code)]
pub mod app;
pub mod board;
pub mod data;
pub mod say;
pub mod tape;
pub mod when;
pub use warren_draw::{icons, lists, page, pen, settle, shape, signs, text, thai, words};
