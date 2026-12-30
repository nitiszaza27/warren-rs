//! Warren's way to draw, on its own: words, icons, shapes and whole laid-out pages go in, a list of quads comes out (`pen::Scene`). It asks the
//! system for nothing: no files, no clock, no graphics card. Whoever has a screen can paint the list: `warren-paint` does it with wgpu.
//!
//! - `pen`: glass here, this word in gold there, turned into numbers, and the sheet of letters they stand on (`pen::Kit`)
//! - `text`, `lists`, `thai`: one shaper and one set of font files, so a word breaks and draws the same way on every machine
//! - `words`: text with a manner, `[font=gothic][color=#c8001e]hi[/color][/font]`
//! - `board`: a page of an older web as data, laid out
//! - `shape`: letters with a body, for gold, chrome and glass
//! - `page`: what a page is
#![forbid(unsafe_code)]
pub mod board;
pub mod icons;
pub mod lists;
pub mod page;
pub mod pen;
pub mod shape;
pub mod signs;
pub mod text;
pub mod thai;
pub mod words;
pub use warren_page::settle;
