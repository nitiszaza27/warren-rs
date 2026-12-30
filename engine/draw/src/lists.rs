//! The word lists that say where a line may break in languages that write without spaces. An app has them inside (Parley's
//! `complex-scripts`); on the web the shell hands over the ones that are asked for, and Parley looks them up here instead.
//! For Thai it is given one made for the words at hand (thai.rs), on every machine.
//!
//! Chinese and Japanese have one too, by far the largest (2 of the 3 MB). It is only for where a word ends, which nothing here asks;
//! a line of theirs may break between almost any two letters, and that takes no list.
//!
//! A file, as `file` writes it: how many bytes the list's alphabet takes, the alphabet, the list.
use icu_collections::codepointinvlist::CodePointInversionList;
use icu_provider::prelude::*;
use icu_segmenter::provider::{DictionaryBreakData, SegmenterDictionaryAutoV2, SegmenterDictionaryExtendedV2};
use std::collections::HashMap;
use zerotrie::ZeroTrieSimpleAscii;
use zerovec::ZeroVec;

pub const LISTS: [&str; 4] = ["thaidict", "laodict", "khmerdict", "burmesedict"];
/// Which list this letter needs.
pub fn list_for(c: char) -> Option<&'static str> {
    match c as u32 { 0xe00..=0xe7f => Some("thaidict"), 0xe80..=0xeff => Some("laodict"), 0x1780..=0x17ff => Some("khmerdict"), 0x1000..=0x109f | 0xa9e0..=0xa9ff | 0xaa60..=0xaa7f => Some("burmesedict"), _ => None }
}

#[derive(Default)]
pub struct Lists(HashMap<String, &'static DictionaryBreakData<'static>>);
impl Lists {
    /// Takes in a file; it stays for as long as the app runs. Nothing when it is not one.
    pub fn add(&mut self, id: &str, bytes: Vec<u8>) -> Option<()> {
        if self.has(id) { return Some(()); }
        let n = u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?) as usize; if n == 0 || bytes.len() < n.checked_add(5)? { return None; }
        let b: &'static [u8] = Box::leak(bytes.into_boxed_slice()); let (alphabet, list) = b[4..].split_at(n);
        let data = DictionaryBreakData::ZeroTrie { alphabet: CodePointInversionList::try_from_inversion_list(ZeroVec::parse_bytes(alphabet).ok()?).ok()?, trie: ZeroTrieSimpleAscii::from_store(ZeroVec::new_borrowed(list)) };
        self.0.insert(id.into(), Box::leak(Box::new(data))); Some(())
    }
    pub fn has(&self, id: &str) -> bool { self.0.contains_key(id) }
    pub fn get(&self, id: &str) -> Option<&'static DictionaryBreakData<'static>> { self.0.get(id).copied() }
}
/// What Parley is given for one text: a list of the Thai words in it, and the other lists as they are, from the shell or (`rest` is none) from inside.
pub struct For<'a> { thai: Option<Thai>, rest: Option<&'a Lists> }
/// That list, made: the same words are laid out again and again, at another size or where another line ends.
pub type Thai = std::sync::Arc<DictionaryBreakData<'static>>;
impl<'a> For<'a> {
    pub fn new(thai: Option<Thai>, rest: Option<&'a Lists>) -> For<'a> { For { thai, rest } }
    /// None: there is no Thai in it, or nobody knows any yet.
    pub fn words(text: &str, rest: Option<&Lists>) -> Option<Thai> {
        if !text.chars().any(|c| matches!(c, '\u{e01}'..='\u{e4e}')) { return None; }
        let known = match rest { Some(l) => l.get("thaidict"), None => own("thaidict") }.and_then(crate::thai::Known::new)?; crate::thai::list(text, Some(&known)).map(Thai::new)
    }
    pub fn thai(&self) -> bool { self.thai.is_some() }
}
#[cfg(not(target_arch = "wasm32"))] fn own(id: &str) -> Option<&'static DictionaryBreakData<'static>> { inside(id)?.get_static() }
#[cfg(target_arch = "wasm32")] fn own(_: &str) -> Option<&'static DictionaryBreakData<'static>> { None }

macro_rules! gives { ($($m:ty),*) => { $(impl DataProvider<$m> for Lists {
    fn load(&self, r: DataRequest) -> Result<DataResponse<$m>, DataError> {
        self.0.get(r.id.marker_attributes.as_str()).map(|d| DataResponse { metadata: Default::default(), payload: DataPayload::from_static_ref(*d) }).ok_or(DataErrorKind::IdentifierNotFound.into_error())
    }
}
impl DataProvider<$m> for For<'_> {
    fn load(&self, r: DataRequest) -> Result<DataResponse<$m>, DataError> {
        if let Some(d) = &self.thai && r.id.marker_attributes.as_str() == "thaidict" { return Ok(DataResponse { metadata: Default::default(), payload: DataPayload::from_owned((**d).clone()) }); }
        if let Some(l) = self.rest { return l.load(r); }
        #[cfg(not(target_arch = "wasm32"))] return DataProvider::<$m>::load(&icu_segmenter::provider::Baked, r);
        #[cfg(target_arch = "wasm32")] Err(DataErrorKind::IdentifierNotFound.into_error())
    }
})* } }
gives!(SegmenterDictionaryAutoV2, SegmenterDictionaryExtendedV2);

/// The list an app has inside.
#[cfg(not(target_arch = "wasm32"))] pub fn inside(id: &str) -> Option<DataPayload<SegmenterDictionaryExtendedV2>> {
    let ask = DataRequest { id: DataIdentifierBorrowed::for_marker_attributes(DataMarkerAttributes::try_from_str(id).ok()?), ..Default::default() };
    Some(DataProvider::<SegmenterDictionaryExtendedV2>::load(&icu_segmenter::provider::Baked, ask).ok()?.payload)
}
/// The list an app has inside, as a file for the web (web/examples/lists.rs).
#[cfg(not(target_arch = "wasm32"))] pub fn file(id: &str) -> Option<Vec<u8>> {
    let found = inside(id)?; let DictionaryBreakData::ZeroTrie { alphabet, trie } = found.get() else { return None };
    let a: Vec<u8> = alphabet.iter_ranges().flat_map(|r| [*r.start(), *r.end() + 1]).flat_map(|c| { let [a, b, c, _] = c.to_le_bytes(); [a, b, c] }).collect();
    Some([&(a.len() as u32).to_le_bytes(), &a[..], trie.as_bytes()].concat())
}

#[cfg(test)] mod tests {
    use super::*;
    use parley::{FontContext, FontFamily, LayoutContext, OverflowWrap, StyleProperty};
    /// What people write, by language, with Latin and emoji in it. web/proof/lines.html breaks the same words in a browser.
    const SAID: &str = include_str!("../../web/proof/lines.json");

    #[test] fn a_line_breaks_where_it_does_with_the_lists_inside() {
        let said: serde_json::Value = serde_json::from_str(SAID).expect("reads"); let mut lists = Lists::default(); for l in LISTS { assert!(lists.add(l, file(l).expect(l)).is_some(), "{l}"); }
        let mut fonts = FontContext::new(); for f in ["inter-400", "thai-400", "sarabun", "kosugi"] { fonts.collection.register_fonts(std::fs::read(format!("../fonts/{f}.ttf")).expect(f).into(), None); }
        let mut lay = LayoutContext::<()>::new(); let mut lines = |text: &str, face: &'static str, max: f32, from: Option<&Lists>| {
            let mut b = lay.ranged_builder(&mut fonts, text, 1.0, true); let own = For::new(For::words(text, from), from); b.set_dictionary_provider(Some(&own));
            b.push_default(StyleProperty::FontFamily(FontFamily::Source(face.into()))); b.push_default(StyleProperty::FontSize(16.0)); b.push_default(StyleProperty::OverflowWrap(OverflowWrap::Anywhere)); let mut l = b.build(text); l.break_all_lines(Some(max)); l.lines().map(|n| n.text_range()).collect::<Vec<_>>()
        };
        let (mut told, mut differ) = (0, 0);
        for (lang, texts) in said["said"].as_object().expect("by language") { for t in texts.as_array().expect("some").iter().map(|t| t.as_str().expect("words")) {
            assert_eq!(t.chars().any(|c| list_for(c).is_some()), !matches!(lang.as_str(), "japanese" | "chinese"), "{lang}");
            for face in ["Inter, Noto Sans Thai", "Kosugi Maru, Sarabun"] { for max in (60..=900).step_by(20) {
                let inside = lines(t, face, max as f32, None); assert_eq!(lines(t, face, max as f32, Some(&lists)), inside, "{lang}, {face}, {max}: {t}"); told += 1; if lines(t, face, max as f32, Some(&Lists::default())) != inside { differ += 1; }
            } }
        } }
        assert!(told > 1000 && differ > told / 4, "the lists matter: {differ} of {told} come out otherwise without them");
    }
    #[test] fn what_is_not_a_list_is_left_alone() { let mut l = Lists::default(); for b in [vec![], vec![1], vec![0; 4], vec![255; 64], vec![9, 0, 0, 0, 1]] { assert!(l.add("thaidict", b).is_none()); } assert!(!l.has("thaidict")); assert!(file("nosuchdict").is_none()); }
}
