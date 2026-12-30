//! Where a line of Thai may break, seen: `cargo run -p warren-draw --example thai < words.txt` puts a | there. With `list` behind it as ICU reads its
//! list (the longest word, again and again), with `all` as ICU reads the one made for each text: what is laid out in the end.
use icu_provider::prelude::*;
use icu_segmenter::{LineSegmenter, provider::*};
use std::io::BufRead;
struct Only(DictionaryBreakData<'static>);
impl DataProvider<SegmenterDictionaryExtendedV2> for Only { fn load(&self, r: DataRequest) -> Result<DataResponse<SegmenterDictionaryExtendedV2>, DataError> { if r.id.marker_attributes.as_str() == "thaidict" { Ok(DataResponse { metadata: Default::default(), payload: DataPayload::from_owned(self.0.clone()) }) } else { Err(DataErrorKind::IdentifierNotFound.into_error()) } } }
fn main() {
    let how = std::env::args().nth(1).unwrap_or_default(); let old = LineSegmenter::new_dictionary(Default::default()); let lists = warren_draw::lists::inside("thaidict").expect("inside"); let known = warren_draw::thai::Known::new(lists.get());
    let t = std::time::Instant::now(); let mut spent = 0.0;
    for l in std::io::stdin().lock().lines() {
        let l = l.expect("words").replace('|', "¦"); let t0 = t.elapsed(); let at: Vec<usize> = match how.as_str() {
            "list" => old.segment_str(&l).collect(),
            "all" => { let mut s = LineSegmenter::new_for_non_complex_scripts(Default::default()).static_to_owned(); if let Some(d) = warren_draw::thai::list(&l, known.as_ref()) { s.load_dictionary_unstable(&Only(d)).expect("loads"); } s.as_borrowed().segment_str(&l).collect() }
            _ => warren_draw::thai::breaks(&l, known.as_ref()),
        }; spent += (t.elapsed() - t0).as_secs_f64();
        let mut o = String::new(); let mut from = 0; for k in at { if k > 0 && k < l.len() { o += &l[from..k]; o.push('|'); from = k; } } println!("{o}{}", &l[from..]);
    }
    eprintln!("{:.1} ms", spent * 1000.0);
}
