//! Type: one shaper, one set of font files, so a word breaks and draws the same way on every machine. A language those files
//! do not have (Chinese, Korean, Hindi, Khmer…) is written in the machine's own, and an emoji is a picture the shell hands in.
use crate::lists::For;
use crate::shape::Mask;
use parley::fontique::{Blob, Collection, CollectionOptions, SourceCache};
use parley::{Alignment, AlignmentOptions, FontContext, FontFamily, FontFamilyName, FontStyle, FontWeight, FontWidth, Layout, LayoutContext, InlineBox, LineHeight, OverflowWrap, PositionedLayoutItem, StyleProperty, VerticalAlign};
use skrifa::{MetadataProvider, instance::LocationRef, outline::{DrawSettings, HintingInstance, Target}};
use std::{borrow::Cow, collections::{HashMap, HashSet, hash_map::Entry}, sync::Arc};
use swash::{FontRef, scale::{Render, ScaleContext, Source, image::Image}, zeno::{Format, Stroke, Vector}};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Side { Left, Centre, Right }

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Look { pub size: f32, pub bold: bool, pub max: f32, pub side: Side, pub lead: f32, /// pixels, not greys: letters as screens drew them before 2010
    pub hard: bool, pub track: f32, pub lean: bool, /// drawn over with a round pen this wide on each side of the outline
    pub fat: f32, /// how far it is out of focus: light round letters
    pub soft: f32 }
impl Default for Look {
    fn default() -> Self { Look { size: 15.0, bold: false, max: f32::INFINITY, side: Side::Left, lead: 1.42, hard: false, track: 0.0, lean: false, fat: 0.0, soft: 0.0 } }
}

/// A paragraph as pixels. `w` and `h` are its layout box in points; the bitmap reaches `pad` pixels past it.
pub struct Bitmap { pub px_w: usize, pub px_h: usize, pub a: Vec<u8>, pub pad: usize, pub w: f32, pub h: f32, /// where the first line stands, from the top of the box
    pub base: f32, /// the emoji in it: which, and where its square starts, in points from the box
    pub marks: Vec<Mark> }
pub type Mark = (String, [f32; 3]);

/// What a caret steps over in one go: a letter with its marks, an emoji, a new line. `from` and `to` are places in the text, `x` and `w` points.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Stop { pub from: usize, pub to: usize, pub row: usize, pub x: f32, pub w: f32, /// read from right to left
    pub back: bool, /// a word (or what lies between two) starts here
    pub word: bool }
/// Every stop of a text as it is drawn, in the order it is read; where each row starts and ends; how far a row is from the next.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Stops { pub all: Vec<Stop>, pub rows: Vec<[usize; 2]>, pub lead: f32 }

pub struct Type { fonts: FontContext, layouts: LayoutContext<()>, scale: ScaleContext, hints: HashMap<(u64, u32), Cut>, dots: HashMap<(u64, u32, u32, bool), Option<Image>>, /// the same for smooth letters: a line of twenty has the same e four times (`Smooth`)
    smooth: HashMap<Smooth, [Option<Image>; 2]>, smooth_bytes: usize, /// how much was made so far, one for about ten millionths of a second on a fast machine
    pub made: u32, loose: [Option<Image>; 2], /// what `dots` works in
    bench: zeno::Scratch, faces: HashMap<String, (String, FontWeight, FontWidth, FontStyle)>, /// the files that came with the app
    /// what was measured, and what was cut: the same line is asked about every frame
    sizes: HashMap<Key, (f32, f32)>, crowns: HashMap<Key, [f32; 2]>, cuts: HashMap<(Key, usize), Option<String>>, /// words with marks in them, laid out (words.rs)
    pub flows: HashMap<(String, String, [u32; 3]), Arc<crate::words::Flow>>, /// where the words of a text end (thai.rs)
    thai: HashMap<String, Option<crate::lists::Thai>>, own: HashSet<u64>, /// the brush that writes Thai for the blackletter (`sits`)
    brush: Option<u64>, kanji: Vec<(String, Blob<u8>)>, /// what the app's own letters can write, where there are no others: a browser does not say which it has.
    /// Whatever is not in it is drawn by the browser, one letter at a time, like an emoji but in the colour of the words
    pub known: Option<HashSet<char>>, /// and what only words written in a typeface of the older web can: the app's own type leaves Japanese to the machine
    dressed: HashSet<char>, /// files of ours that something shown needs and that are not here yet. Each is named once: a shell that could not get one tries again by itself.
    /// a typeface by its name, a list of words as "words/thaidict"
    pub wants: Vec<String>, /// the same, for what is laid out but further down than anybody sees yet (`far`)
    pub ahead: Vec<String>, pub far: bool, #[cfg(target_arch = "wasm32")] told: HashSet<String>, #[cfg(target_arch = "wasm32")] lists: crate::lists::Lists }

/// Which face and which of its letters, how large, how far into its pixel (in quarters), what was done to it, how thick a pen went round it.
type Smooth = (u64, u32, u32, u32, u8, [bool; 2], u32);
/// How much of those is kept, and how large one may be: a title is drawn once and not looked for again.
const SMOOTH: usize = 3 << 20; const TITLE: f32 = 72.0;
type Key = (String, String, [u32; 6], [bool; 3], Side);
fn key(t: &str, face: Option<&str>, l: Look) -> Key { (t.into(), face.unwrap_or_default().into(), [l.size, l.max, l.lead, l.track, l.fat, l.soft].map(f32::to_bits), [l.bold, l.hard, l.lean], l.side) }

/// How much of a pixel a hard letter must cover to have it.
const HARD: f32 = 0.42;
/// The faces the web was written in, or open ones of the same widths.
const ERA: [&str; 10] = ["tinos", "arimo", "cousine", "comic", "gelasio", "deja", "kosugi", "silkscreen", "michroma", "sarabun"];
/// A Latin display face has no Thai letters; each borrows one of the same mood.
pub fn thai_for(face: &str) -> &'static str {
    match face { "pirata" | "unifraktur" | "greatvibes" | "creepster" => "charm", "bodoni" | "playfair" | "nosifer" => "chonburi", "sniglet" | "marker" | "pacifico" => "itim", "yusei" | "hachi" | "fredoka" => "mali", "elite" => "sarabun", "inter-400" => "thai-400", "inter-700" => "thai-700", f if ERA.iter().any(|e| f.starts_with(e)) => if f.contains("-700") { "sarabun-700" } else { "sarabun" }, _ => "kanit" }
}

/// What stands in a line for an emoji.
const HOLE: char = '\u{fffc}';
/// How large its picture is, for letters of size 1.
const SQUARE: f32 = 1.16;
/// Does this one come as a picture without being asked? (Emoji_Presentation, UTS 51.) A heart or a star that does not is a letter.
fn picture(c: char) -> bool {
    matches!(c as u32, 0x231a..=0x231b | 0x23e9..=0x23ec | 0x23f0 | 0x23f3 | 0x25fd..=0x25fe | 0x2614..=0x2615 | 0x2648..=0x2653 | 0x267f | 0x2693 | 0x26a1 | 0x26aa..=0x26ab | 0x26bd..=0x26be | 0x26c4..=0x26c5 | 0x26ce | 0x26d4 | 0x26ea | 0x26f2..=0x26f3 | 0x26f5 | 0x26fa | 0x26fd | 0x2705 | 0x270a..=0x270b | 0x2728 | 0x274c | 0x274e | 0x2753..=0x2755 | 0x2757 | 0x2795..=0x2797 | 0x27b0 | 0x27bf | 0x2b1b..=0x2b1c | 0x2b50 | 0x2b55
        | 0x1f004 | 0x1f0cf | 0x1f18e | 0x1f191..=0x1f19a | 0x1f201 | 0x1f21a | 0x1f22f | 0x1f232..=0x1f236 | 0x1f238..=0x1f23a | 0x1f250..=0x1f251 | 0x1f300..=0x1f64f | 0x1f680..=0x1f6ff | 0x1f7e0..=0x1f7eb | 0x1f7f0 | 0x1f90c..=0x1f9ff | 0x1fa70..=0x1faff)
}
/// Can this letter be drawn without its neighbours? Not where they join or stack (Arabic, Hindi, Khmer…), nor what only changes another.
fn alone(c: char) -> bool { !matches!(c as u32, 0..=0x36f | 0x590..=0x10ff | 0x1780..=0x18af | 0x1a00..=0x1cff | 0x200b..=0x200f | 0x2028..=0x202e | 0x2060..=0x206f | 0x3099..=0x309a | 0xa840..=0xabff | 0xfb00..=0xfdff | 0xfe00..=0xfe2f | 0xfe70..=0xfeff | 0xe0000..=0xe01ef) }
/// `text` with a hole for every emoji (and for a letter outside `known`, told apart by a "=" before it), and the emoji in order: flags, families and skin colours are one each.
fn holes<'a>(text: &'a str, known: Option<&HashSet<char>>, also: Option<&HashSet<char>>) -> (Cow<'a, str>, Vec<String>) {
    if text.is_ascii() { return (Cow::Borrowed(text), vec![]); }
    let c: Vec<char> = text.chars().collect(); let (mut out, mut all, mut i) = (String::with_capacity(text.len()), vec![], 0);
    let flag = |c: Option<&char>| c.is_some_and(|c| ('\u{1f1e6}'..='\u{1f1ff}').contains(c)); let vs = '\u{fe0f}';
    while i < c.len() {
        let from = i;
        // one picture, with what may follow it
        let one = |mut i: usize| -> Option<usize> {
            let base = c[i];
            if flag(c.get(i)) { return flag(c.get(i + 1)).then_some(i + 2); }
            if matches!(base, '0'..='9' | '#' | '*') { return (c.get(i + 1) == Some(&vs) && c.get(i + 2) == Some(&'\u{20e3}')).then_some(i + 3); }
            if !(picture(base) || (c.get(i + 1) == Some(&vs) && base as u32 >= 0xa9)) || c.get(i + 1) == Some(&'\u{fe0e}') { return None; }
            i += 1; while c.get(i).is_some_and(|c| *c == vs || ('\u{1f3fb}'..='\u{1f3ff}').contains(c) || ('\u{e0020}'..='\u{e007f}').contains(c)) { i += 1; }
            Some(i)
        };
        match one(i) {
            None if known.is_some_and(|k| !k.is_empty() && !k.contains(&c[i]) && !also.is_some_and(|k| k.contains(&c[i]))) && alone(c[i]) => { all.push(format!("={}", c[i])); out.push(HOLE); i += 1; }
            None => { if !matches!(c[i], HOLE | '\u{fe0f}' | '\u{fe0e}') { out.push(c[i]); } i += 1; }
            Some(mut to) => {
                while c.get(to) == Some(&'\u{200d}') && to + 1 < c.len() { let next = c[to + 1]; to = match one(to + 1) { Some(n) => n, None if next as u32 >= 0x2190 => to + 2, None => break }; }
                all.push(c[from..to].iter().collect()); out.push(HOLE); i = to;
            }
        }
    }
    (Cow::Owned(out), all)
}

/// Every emoji in it, in order.
pub fn emoji_in(text: &str) -> Vec<String> { holes(text, None, None).1 }
/// How many emoji this is, when it is nothing else.
pub fn only_emoji(text: &str) -> Option<usize> { let (t, all) = holes(text, None, None); (!all.is_empty() && t.chars().all(|c| c == HOLE || c.is_whitespace())).then_some(all.len()) }

impl Default for Type { fn default() -> Self { Self::new() } }
impl Type {
    pub fn new() -> Type {
        // what the machine has of its own is looked up once: every test begins with an app of its own, and asked the machine anew
        static BASE: std::sync::LazyLock<std::sync::Mutex<Collection>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(Collection::new(CollectionOptions { shared: false, system_fonts: cfg!(not(target_arch = "wasm32")) })));
        let collection = BASE.lock().unwrap_or_else(|e| e.into_inner()).clone();
        Type { fonts: FontContext { collection, source_cache: SourceCache::default() }, layouts: LayoutContext::new(), scale: ScaleContext::new(), hints: HashMap::new(), dots: HashMap::new(), smooth: HashMap::new(), smooth_bytes: 0, made: 0, loose: [None, None], bench: zeno::Scratch::new(), faces: HashMap::new(), own: HashSet::new(), brush: None, kanji: vec![], sizes: HashMap::new(), flows: HashMap::new(), thai: HashMap::new(), crowns: HashMap::new(), cuts: HashMap::new(), known: cfg!(target_arch = "wasm32").then(HashSet::new), dressed: HashSet::new(), wants: vec![], ahead: vec![], far: false, #[cfg(target_arch = "wasm32")] told: HashSet::new(), #[cfg(target_arch = "wasm32")] lists: Default::default() }
    }
    #[cfg(target_arch = "wasm32")] fn want(&mut self, id: &str) { if !self.told.contains(id) { self.told.insert(id.into()); if self.far { self.ahead.push(id.into()) } else { self.wants.push(id.into()) } } }
    /// Words as they are laid out, and the emoji taken out of them. The one way to `lay`, so nothing is laid out without its files being asked for.
    fn ready<'a>(&mut self, text: &'a str, face: Option<&str>, look: Look) -> (Cow<'a, str>, Vec<String>) { self.need(text, face, look); holes(text, self.known.as_ref(), face.map(|_| &self.dressed)) }
    /// Asks for what these words need. Only where the shell brings files as they are needed.
    #[cfg(not(target_arch = "wasm32"))] fn need(&mut self, _: &str, _: Option<&str>, _: Look) {}
    #[cfg(target_arch = "wasm32")] fn need(&mut self, text: &str, face: Option<&str>, look: Look) {
        if let Some(f) = face && !self.faces.contains_key(f) { self.want(f); } if text.is_ascii() { return; }
        let mut next = text.chars().skip(1);
        for c in text.chars() { let then = next.next(); if c.is_ascii() { continue; }
            if let Some(l) = crate::lists::list_for(c) { if !self.lists.has(l) { self.want(&format!("words/{l}")); }
                if l == "thaidict" && let Some(f) = face && !self.faces.contains_key(thai_for(f)) { self.want(thai_for(f)); } }
            else if matches!(c as u32, 0x3041..=0x30ff | 0x3400..=0x9fff | 0xf900..=0xfaff) { if face.is_some() { self.want("kosugi"); } }
            // the small signs names are dressed with; those that come as emoji are not letters
            else if matches!(c as u32, 0x2010..=0x2bff) && !picture(c) && then != Some('\u{fe0f}') && self.known.as_ref().is_some_and(|k| !k.contains(&c)) { self.want("dejavu-400"); if look.bold { self.want("dejavu-700"); } }
        }
    }
    /// Is every typeface here that these words are written in? What is not is asked for. (Always, where the app has them inside)
    pub fn whole(&mut self, text: &str, face: &str) -> bool {
        if self.known.is_none() { return true; } self.need(text, Some(face), Look::default()); let has = |f: &str| self.faces.contains_key(f);
        has(face) && text.chars().filter(|c| !c.is_ascii()).all(|c| match crate::lists::list_for(c) { Some("thaidict") => has(thai_for(face)), _ => !matches!(c as u32, 0x3041..=0x30ff | 0x3400..=0x9fff | 0xf900..=0xfaff) || has("kosugi") })
    }
    /// A list of words came (`wants`).
    #[cfg(target_arch = "wasm32")] pub fn words(&mut self, id: &str, bytes: Vec<u8>) { self.lists.add(id, bytes); self.thai.clear(); self.sizes.clear(); self.flows.clear(); self.cuts.clear(); }

    /// Lets go of what can be worked out again.
    pub fn forget(&mut self) { self.thai.clear(); self.sizes.clear(); self.crowns.clear(); self.flows.clear(); self.cuts.clear(); self.dots.clear(); self.smooth.clear(); self.smooth_bytes = 0; self.hints.clear(); }
    pub fn add(&mut self, id: &str, bytes: impl AsRef<[u8]> + Send + Sync + 'static) {
        if let Some(k) = &mut self.known && matches!(id, "inter-400" | "thai-400" | "dejavu-400" | "kosugi") && let Ok(f) = skrifa::FontRef::new(bytes.as_ref()) { (if id == "kosugi" { &mut self.dressed } else { k }).extend(f.charmap().mappings().filter_map(|m| char::from_u32(m.0))); }
        let blob = Blob::new(Arc::new(bytes)); self.own.insert(blob.id()); if id == "charm" { self.brush = Some(blob.id()); } self.sizes.clear(); self.crowns.clear(); self.flows.clear(); self.cuts.clear();
        if matches!(id, "kosugi" | "yusei" | "hachi") { self.kanji.push((id.into(), blob.clone())); }
        for (family, infos) in self.fonts.collection.register_fonts(blob, None) {
            let name = self.fonts.collection.family_name(family).unwrap_or_default().to_string();
            self.faces.insert(id.to_string(), (name, infos.first().map_or(FontWeight::NORMAL, |i| i.weight()), infos.first().map_or(FontWidth::NORMAL, |i| i.width()), infos.first().map_or(FontStyle::Normal, |i| i.style())));
        }
    }

    /// Chinese in a Japanese face comes out half in it and half not: then all of it goes to one that has everything.
    fn lacks(&self, id: &str, text: &str) -> bool {
        self.kanji.iter().find(|k| k.0 == id).is_some_and(|k| skrifa::FontRef::new(k.1.as_ref()).is_ok_and(|f| { let m = f.charmap(); text.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c) && m.map(c).is_none()) }))
    }
    /// `text` has its emoji taken out already (`holes`); `all` are those.
    fn lay(&mut self, text: &str, all: &[String], face: Option<&str>, look: Look, px: f32) -> Layout<()> {
        let face = face.filter(|f| !self.lacks(f, text)); let kosugi = face.is_some() && !self.lacks("kosugi", text);
        let mut names: Vec<FontFamilyName> = Vec::new();
        let mut weight = FontWeight::new(if look.bold { 700.0 } else { 400.0 });
        let (mut width, mut style) = (FontWidth::NORMAL, FontStyle::Normal);
        if let Some((name, w, wd, st)) = face.and_then(|f| self.faces.get(f)) {
            names.push(FontFamilyName::Named(Cow::Owned(name.clone())));
            (weight, width, style) = (*w, *wd, *st);
            if let Some((name, ..)) = self.faces.get(thai_for(face.unwrap_or_default())) { names.push(FontFamilyName::Named(Cow::Owned(name.clone()))); }
        }
        if kosugi { names.extend(["Kosugi Maru", "DejaVu Sans"].map(|n| FontFamilyName::Named(Cow::Borrowed(n)))); }
        // the last ones are the machine's own, for the small signs names are dressed with (a Mac, Windows, Android)
        names.extend(["Inter", "Noto Sans Thai", "DejaVu Sans", "Apple Symbols", "Arial Unicode MS", "Segoe UI Symbol", "Segoe UI Historic", "Noto Sans Symbols 2", "STIX Two Math", "Noto Sans Egyptian Hieroglyphs", "Helvetica Neue", "Euphemia UCAS", "Noto Sans Yi", "Kailasa", "Noto Sans Javanese", "Noto Sans Batak", "Noto Sans Kannada"].map(|n| FontFamilyName::Named(Cow::Borrowed(n))));
        // where the words of a language without spaces end (thai.rs)
        #[cfg(target_arch = "wasm32")] let lists = Some(&self.lists);
        #[cfg(not(target_arch = "wasm32"))] let lists = None;
        let words = For::new(if text.is_ascii() { None } else { if self.thai.len() > 400 { self.thai.clear(); } match self.thai.get(text) { Some(w) => w.clone(), None => { let w = For::words(text, lists); self.thai.insert(text.into(), w.clone()); w } } }, lists);
        let mut b = self.layouts.ranged_builder(&mut self.fonts, text, 1.0, true);
        if words.thai() || cfg!(target_arch = "wasm32") { b.set_dictionary_provider(Some(&words)); }
        b.push_default(StyleProperty::FontFamily(FontFamily::List(Cow::Owned(names))));
        b.push_default(StyleProperty::FontSize(look.size * px));
        b.push_default(StyleProperty::FontWeight(weight));
        b.push_default(StyleProperty::FontWidth(width));
        b.push_default(StyleProperty::FontStyle(style));
        b.push_default(StyleProperty::LetterSpacing(look.track * px));
        // letters set apart, or close: in Thai every vowel and tone above a letter would count as one, and words come to pieces
        if look.track != 0.0 {
            let mut from = None;
            for (i, c) in text.char_indices().chain([(text.len(), ' ')]) {
                let thai = matches!(c as u32, 0xe00..=0xe7f);
                match from { None if thai => from = Some(i), Some(a) if !thai => { b.push(StyleProperty::LetterSpacing(0.0), a..i); from = None; } _ => {} }
            }
        }
        b.push_default(StyleProperty::LineHeight(LineHeight::Absolute((look.size * look.lead * px).round())));
        b.push_default(StyleProperty::OverflowWrap(OverflowWrap::Anywhere));
        if look.hard { b.push_default(StyleProperty::WordSpacing(0.5)); } // a space is never rounded down
        if look.hard { b.push_default(StyleProperty::FontFeatures("\"kern\" 0, \"liga\" 0".into())); } // screens before 2010 had neither
        // Thai has more to draw in a letter than Latin: under 12.5 pixels its loops close up
        if look.hard && look.size < 12.5 {
            let mut from = None;
            for (i, c) in text.char_indices().chain([(text.len(), ' ')]) {
                let thai = matches!(c as u32, 0x900..=0xe7f | 0x1000..=0x109f | 0x1780..=0x17ff | 0xac00..=0xd7af); // and so have these
                match from { None if thai => from = Some(i), Some(a) if !thai => { b.push(StyleProperty::FontSize(12.5 * px), a..i); from = None; } _ => {} }
            }
        }
        for (k, ((i, _), e)) in text.match_indices(HOLE).zip(all).enumerate() {
            let letter = e.starts_with('='); let s = (look.size * if letter { 1.1 } else { SQUARE } * px).round(); b.push_inline_box(InlineBox { id: k as u64, index: i, width: if letter { (look.size * px).round() } else { s }, height: s, baseline: Some((s * 0.8).round()), vertical_align: VerticalAlign::BASELINE });
        }
        let mut l = b.build(text);
        let side = match look.side { Side::Left => Alignment::Left, Side::Centre => Alignment::Center, Side::Right => Alignment::Right };
        l.set_alignment(side, AlignmentOptions::default());
        l.break_all_lines(look.max.is_finite().then_some(look.max * px));
        if look.hard && look.max.is_finite() { fit(&mut l, look.max * px); }
        l
    }

    fn glyphs(&mut self, l: &Layout<()>, tube: f32, look: Look, mut put: impl FnMut(&Image, i32, i32, bool), mut mark: impl FnMut(usize, f32, f32, f32)) {
        for line in l.lines() {
            // hard letters stand on whole pixels, each as wide everywhere as the screens of the time had it, and a line keeps
            // to its side of the box. (eras/compile.js lays the pages out by the same widths.)
            let mut now = None;
            let lead = match look.side { _ if !look.hard => 0.0, Side::Left => 0.0, Side::Centre => (whole(&line) - line.metrics().advance) / 2.0, Side::Right => whole(&line) - line.metrics().advance };
            for item in line.items() {
                let run = match item {
                    PositionedLayoutItem::GlyphRun(run) => run,
                    PositionedLayoutItem::InlineBox(b) => { let x = if look.hard { now.unwrap_or((b.x - lead).round()) } else { b.x }; mark(b.id as usize, x - (b.height - b.width) / 2.0, b.y, b.height); if look.hard { now = Some(x + b.width.round()); } continue }
                };
                let font = run.run().font(); let own = self.own.contains(&font.data.id());
                let Some(face) = FontRef::from_index(font.data.as_ref(), font.index as usize) else { continue };
                let size = run.run().font_size();
                let brush = (self.brush == Some(font.data.id())).then(|| face.glyph_metrics(&[])); let mut was = run.offset(); let old = look.hard && own && look.fat == 0.0 && tube == 0.0;
                // (`dots` reads the face by itself: made ready for nothing, this one took a sixth of the time an old page needed to open)
                let mut scaler = (!old || brush.is_some()).then(|| self.scale.builder(face).size(size).hint(look.hard && own).normalized_coords(run.run().normalized_coords().iter().map(|c| c.to_bits())).build());
                for g in run.positioned_glyphs() {
                    let on = now.unwrap_or((was - lead).round());
                    let (x, y) = (if look.hard { on + (g.x - was).round() } else { g.x.floor() }, g.y.floor());
                    (was, now) = (was + g.advance, Some(on + g.advance.round()));
                    let sit = brush.as_ref().zip(scaler.as_mut()).and_then(|(m, s)| sits(s, m, g.id as u16, size));
                    if old {
                        let key = (font.data.id(), size.to_bits(), u32::from(g.id), look.lean);
                        let made = &mut self.made; let im = self.dots.entry(key).or_insert_with(|| { *made = made.wrapping_add(2); dots(&mut self.bench, font.data.as_ref(), font.index, self.hints.entry((key.0, key.1)), key.2, size, look.lean, sit) });
                        if let Some(im) = im { put(im, x as i32 + im.placement.left, g.y.round() as i32 + im.placement.top, false); }
                        continue;
                    }
                    // (in a moving face the letter is not known by its number alone)
                    let part = if look.hard { 0.0 } else { ((g.x - x) * 4.0).round() }; let pen = look.fat * 2.0 * size / look.size; let keep = size <= TITLE && tube == 0.0 && run.run().normalized_coords().is_empty();
                    let key: Smooth = (font.data.id(), font.index, u32::from(g.id), size.to_bits(), part as u8, [look.lean, look.hard], pen.to_bits());
                    let two = match self.smooth.get(&key).filter(|_| keep) { Some(two) => two, None => {
                        let Some(scaler) = &mut scaler else { continue }; let mut r = Render::new(&[Source::Outline]);
                        r.format(Format::Alpha).offset(Vector::new(part / 4.0, 0.0));
                        let lean = look.lean.then(|| zeno::Transform::skew(zeno::Angle::from_degrees(12.0), zeno::Angle::ZERO)); let sat = sit.map(|[k, up]| zeno::Transform::new(1.0, 0.0, 0.0, k, 0.0, up)); r.transform(match (sat, lean) { (Some(a), Some(b)) => Some(a.then(&b)), (a, b) => a.or(b) });
                        if tube > 0.0 { r.style(*Stroke::new(tube * size).join(swash::zeno::Join::Round)); }
                        let one = r.render(scaler, g.id as u16); self.made = self.made.wrapping_add(if look.fat > 0.0 { 4 } else { 1 } + one.as_ref().map_or(0, |i| i.data.len() as u32 / 512));
                        let round = if look.fat > 0.0 { r.style(*Stroke::new(pen).join(swash::zeno::Join::Round)); r.render(scaler, g.id as u16) } else { None };
                        if !keep { self.loose = [one, round]; &self.loose } else {
                            self.smooth_bytes += 96 + [&one, &round].into_iter().flatten().map(|i| i.data.len()).sum::<usize>(); if self.smooth_bytes > SMOOTH { self.smooth.clear(); self.smooth_bytes = 0; }
                            self.smooth.entry(key).or_insert([one, round])
                        }
                    } };
                    if let Some(im) = &two[0] { put(im, x as i32 + im.placement.left, (g.y.round() - y) as i32 + y as i32 - im.placement.top, !own); }
                    if let Some(im) = &two[1] { put(im, x as i32 + im.placement.left, g.y.round() as i32 - im.placement.top, !own); }
                }
            }
        }
    }

    /// The words of each line as they come out; an emoji is a U+FFFC.
    pub fn lines(&mut self, text: &str, face: Option<&str>, look: Look) -> Vec<String> { let (text, all) = self.ready(text, face, look); let l = self.lay(&text, &all, face, look, if look.hard { 1.0 } else { 4.0 }); l.lines().map(|n| text[n.text_range()].to_string()).collect() }
    /// How many letters of `text` nobody here can write (they would show as empty boxes).
    pub fn missing(&mut self, text: &str) -> usize {
        let (text, all) = self.ready(text, None, Look::default()); let l = self.lay(&text, &all, None, Look::default(), 1.0);
        l.lines().map(|n| n.items().map(|i| match i { PositionedLayoutItem::GlyphRun(r) => r.glyphs().filter(|g| g.id == 0).count(), _ => 0 }).sum::<usize>()).sum()
    }
    pub fn measure(&mut self, text: &str, face: Option<&str>, look: Look) -> (f32, f32) {
        let k = key(text, face, look); if let Some(s) = self.sizes.get(&k) { return *s; } let s = self.measured(text, face, look);
        if self.sizes.len() > 6000 { self.sizes.clear(); } self.sizes.insert(k, s); s
    }
    fn measured(&mut self, text: &str, face: Option<&str>, look: Look) -> (f32, f32) {
        let (text, all) = self.ready(text, face, look); let l = self.lay(&text, &all, face, look, if look.hard { 1.0 } else { 4.0 });
        if look.hard { return (l.lines().map(|n| whole(&n)).fold(0.0, f32::max), l.height()); }
        (l.width() / 4.0, l.height() / 4.0)
    }

    /// Where every letter stands when `draw` draws it: for a caret, and for what is chosen with it (app/edit.rs).
    pub fn stops(&mut self, text: &str, face: Option<&str>, look: Look, px: f32) -> Stops {
        let (laid, all) = holes(text, self.known.as_ref(), face.map(|_| &self.dressed)); let l = self.lay(&laid, &all, face, look, px);
        // a place in the words with holes, as a place in the words themselves
        let mut at = vec![0; laid.len() + 1]; let (mut o, mut e) = (0, all.iter());
        for (i, c) in laid.char_indices() {
            let one = if c == HOLE { e.next().map_or("", |e| e.strip_prefix('=').unwrap_or(e)) } else { &laid[i..i + c.len_utf8()] };
            while !text[o..].starts_with(one) && let Some(c) = text[o..].chars().next() { o += c.len_utf8(); }
            at[i] = o; o += one.len();
        }
        at[laid.len()] = text.len(); let mut s = Stops { lead: (look.size * look.lead * px).round() / px, ..Stops::default() };
        for (row, line) in l.lines().enumerate() {
            let mut x = line.metrics().offset + line.metrics().inline_min_coord; let r = line.text_range(); s.rows.push([at[r.start], at[r.end]]);
            for c in line.runs().flat_map(|r| r.visual_clusters()) { let (r, w) = (c.text_range(), c.advance()); s.all.push(Stop { from: at[r.start], to: at[r.end], row, x: x / px, w: if c.is_hard_line_break() { 0.0 } else { w / px }, back: c.is_rtl(), word: c.is_word_boundary() }); x += w; }
        }
        s.all.sort_by_key(|s| s.from); if s.rows.is_empty() || (text.ends_with('\n') && s.rows.last().is_some_and(|r| r[0] != text.len())) { s.rows.push([text.len(); 2]); }
        s
    }

    /// The part of `text` that fits in so many lines, dots at its end; nothing if it all does.
    pub fn cut(&mut self, text: &str, face: Option<&str>, look: Look, lines: usize) -> Option<String> {
        let k = (key(text, face, look), lines); if let Some(s) = self.cuts.get(&k) { return s.clone(); } let s = self.cut_now(text, face, look, lines);
        if self.cuts.len() > 3000 { self.cuts.clear(); } self.cuts.insert(k, s.clone()); s
    }
    fn cut_now(&mut self, text: &str, face: Option<&str>, look: Look, lines: usize) -> Option<String> {
        let (text, all) = self.ready(text, face, look); let text = &*text; let tidy = |t: &mut Vec<char>| while t.last().is_some_and(|c| c.is_whitespace() || ('\u{e31}'..='\u{e3a}').contains(c) || ('\u{e40}'..='\u{e44}').contains(c) || ('\u{e47}'..='\u{e4e}').contains(c)) { t.pop(); };
        let full = |t: String| { let mut e = all.iter(); t.chars().fold(String::new(), |mut s, c| { match c { HOLE => s.push_str(e.next().map_or("", |e| e.strip_prefix('=').unwrap_or(e))), c => s.push(c) } s }) };
        // one line: as many letters as fit, wherever its words may end
        if lines == 1 && !text.contains('\n') {
            let px = if look.hard { 1.0 } else { 4.0 }; let free = Look { max: f32::INFINITY, side: Side::Left, ..look }; let mut fits = |t: &str| self.lay(t, &all, face, free, px).width() <= look.max * px + 0.5; if fits(text) { return None; }
            let c: Vec<char> = text.chars().collect(); let (mut lo, mut hi) = (0, c.len() - 1); while lo < hi { let mid = (lo + hi).div_ceil(2); if fits(&(c[..mid].iter().collect::<String>() + "...")) { lo = mid; } else { hi = mid - 1; } }
            let mut t = c[..lo].to_vec(); tidy(&mut t); return Some(full(t.into_iter().collect::<String>() + "..."));
        }
        let l = self.lay(text, &all, face, look, if look.hard { 1.0 } else { 4.0 });
        // a word longer than its line breaks in the middle: that does not count as fitting
        let whole = l.lines().take(l.len().saturating_sub(1)).all(|n| { let e = n.text_range().end; text[..e].ends_with(char::is_whitespace) || !text[..e].ends_with(|c: char| c.is_ascii_alphanumeric()) || !text[e..].starts_with(|c: char| c.is_ascii_alphanumeric()) });
        if l.len() <= lines && whole { return None; }
        if l.len() <= lines { return Some(full(text.into())); }
        // of the last line only as much goes as the dots need
        let r = l.lines().nth(lines - 1)?.text_range(); let (before, last) = (&text[..r.start], text[r].trim_end()); let px = if look.hard { 1.0 } else { 4.0 }; let free = Look { max: f32::INFINITY, side: Side::Left, ..look }; let mut t: Vec<char> = last.chars().collect();
        let gone = before.matches(HOLE).count(); while !t.is_empty() && self.lay(&(t.iter().collect::<String>() + "..."), all.get(gone..).unwrap_or(&[]), face, free, px).width() > look.max * px { t.pop(); } if t.len() < last.chars().count() { tidy(&mut t); }
        Some(full(before.to_string() + &t.into_iter().collect::<String>() + "..."))
    }

    /// The same words with their lines ended where they end now, so that they do at any size.
    pub fn rows(&mut self, text: &str, face: Option<&str>, look: Look) -> String {
        let look = Look { hard: false, side: Side::Left, ..look }; let k = (key(text, face, look), usize::MAX); if let Some(s) = self.cuts.get(&k) { return s.clone().unwrap_or_default(); }
        let (t, all) = holes(text, self.known.as_ref(), face.map(|_| &self.dressed)); let l = self.lay(&t, &all, face, look, 4.0); let mut e = all.iter(); let mut o = String::new();
        for (n, line) in l.lines().enumerate() { if n > 0 { o.push('\n'); } for c in t[line.text_range()].trim_end().chars() { match c { HOLE => o.push_str(e.next().map_or("", |e| e.strip_prefix('=').unwrap_or(e))), c => o.push(c) } } }
        self.cuts.insert(k, Some(o.clone())); o
    }
    /// How far the ink goes above the line the first words stand on: a vowel and a tone on a Thai letter go higher than any line has room for.
    pub fn crown(&mut self, text: &str, face: Option<&str>, look: Look) -> f32 { self.ink(text, face, look)[0] }
    /// The same, and how far it goes under the last line: a vowel hangs there too.
    pub fn ink(&mut self, text: &str, face: Option<&str>, look: Look) -> [f32; 2] {
        let k = key(text, face, look); if let Some(c) = self.crowns.get(&k) { return *c; } let (t, all) = self.ready(text, face, look); let l = self.lay(&t, &all, face, look, 1.0);
        let mut top = i32::MAX; let mut foot = i32::MIN; self.glyphs(&l, 0.0, look, |im, _, y, _| if im.placement.height > 0 { top = top.min(y); foot = foot.max(y + im.placement.height as i32) }, |_, _, _, _| {}); let line = |n: Option<parley::Line<()>>| n.map_or(0.0, |n| n.metrics().baseline); let (base, last) = (line(l.lines().next()), line(l.lines().last()));
        let c = if top == i32::MAX { [0.0; 2] } else { [(base - top as f32).max(0.0), (foot as f32 - last).max(0.0)] }; if self.crowns.len() > 500 { self.crowns.clear(); } self.crowns.insert(k, c); c
    }
    pub fn draw(&mut self, text: &str, face: Option<&str>, look: Look, px: f32) -> Bitmap {
        let (text, all) = self.ready(text, face, look); let l = self.lay(&text, &all, face, look, px);
        // the brush that writes Thai for the blackletter throws its vowels far above the line
        let tall = face.is_some_and(|f| thai_for(f) == "charm") && text.chars().any(|c| ('\u{e00}'..='\u{e7f}').contains(&c));
        let pad = ((look.size * if tall { 0.85 } else { 0.35 } + look.fat + look.soft * 2.4) * px).ceil() as usize + 1;
        let wide = if look.max.is_finite() && look.side != Side::Left { look.max * px } else if look.hard { l.lines().map(|n| whole(&n)).fold(0.0, f32::max) } else { l.width() };
        let (w, h) = (wide.ceil() as usize + pad * 2, l.height().ceil() as usize + pad * 2);
        let mut a = vec![0u8; w * h]; let mut marks = vec![];
        self.glyphs(&l, 0.0, look, |im, gx, gy, soft| {
            // a thin line (a heart, a star) never fills a pixel: what counts as ink follows the darkest one in the letter
            let hard = look.hard && !soft; let ink = if hard { (im.data.iter().copied().max().unwrap_or(255) as f32 * HARD) as u8 } else { 0 };
            blend(im, gx + pad as i32, gy + pad as i32, w, h, |i, v| a[i] = if hard { if v > ink { 255 } else { a[i] } } else { a[i].saturating_add(v) })
        }, |k, x, y, s| marks.push((if look.bold && let Some(c) = all[k].strip_prefix('=') { format!("=!{c}") } else { all[k].clone() }, [x / px, y / px, s / px])));
        self.made = self.made.wrapping_add(1 + (w * h) as u32 / 8192); if look.soft > 0.0 { blur(&mut a, w, h, look.soft * px); self.made = self.made.wrapping_add((w * h) as u32 / 1024); }
        let base = l.lines().next().map_or(0.0, |n| n.metrics().baseline) / px;
        Bitmap { px_w: w, px_h: h, a, pad, w: wide / px, h: l.height() / px, base, marks }
    }

    /// A word as a shape, its ink exactly `width` pixels wide. `tube` > 0 draws its outline as a bent tube instead.
    pub fn mask(&mut self, text: &str, face: Option<&str>, width: f32, tube: f32) -> Mask {
        let look = |size| Look { size, lead: 1.6, ..Look::default() };
        let (text, all) = self.ready(text, face, Look::default()); let text = &*text;
        let l = self.lay(text, &all, face, look(160.0), 1.0);
        let mut b = [i32::MAX, i32::MIN];
        self.glyphs(&l, tube, Look::default(), |im, x, _, _| b = [b[0].min(x), b[1].max(x + im.placement.width as i32)], |_, _, _, _| {});
        if b[1] <= b[0] { return Mask { w: 4, h: 4, a: vec![0.0; 16] }; }
        let l = self.lay(text, &all, face, look((160.0 * width / (b[1] - b[0]) as f32).min(1400.0)), 1.0);
        let mut b = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
        self.glyphs(&l, tube, Look::default(), |im, x, y, _| b = [b[0].min(x), b[1].min(y), b[2].max(x + im.placement.width as i32), b[3].max(y + im.placement.height as i32)], |_, _, _, _| {});
        let (w, h) = ((b[2] - b[0]) as usize + 4, (b[3] - b[1]) as usize + 4);
        let mut a = vec![0.0f32; w * h];
        self.glyphs(&l, tube, Look::default(), |im, x, y, _| blend(im, x - b[0] + 2, y - b[1] + 2, w, h, |i, v| a[i] = (a[i] + v as f32 / 255.0).min(1.0)), |_, _, _, _| {});
        Mask { w, h, a }
    }
}

/// Charm writes Thai with a brush, and its vowels and tones as flourishes: a fifth of a letter above the letter, and longer than it. As large as a title is set they are read as something else that floats there. So they are lowered onto their letter, and shortened as much, all of them alike, for a tone stands on a vowel: how much of its height each keeps, and how far it goes up again. None: not such a mark.
fn sits(scaler: &mut swash::scale::Scaler, m: &swash::GlyphMetrics, id: u16, size: f32) -> Option<[f32; 2]> {
    if m.advance_width(id) != 0.0 || scaler.scale_outline(id)?.bounds().min.y < size * 0.5 { return None; }
    const KEEPS: f32 = 0.64; Some([KEEPS, (0.558 - 0.58 * KEEPS) * size])
}
/// How a face is cut at one size: its own instructions if it has any, and how much each upright gives up (or gains) on
/// either side so that it is a whole number of pixels thick. Without that an m has one thin leg and one fat one.
struct Cut { hint: Option<HintingInstance>, give: f32 }
/// A letter as the screens of 1995 to 2009 drew it, by TrueType's own rules: hinted for black and white, a pixel is ink when
/// its middle is inside the outline, and a stroke that slips between two middles still gets one.
fn dots(bench: &mut zeno::Scratch, data: &[u8], index: u32, cut: Entry<(u64, u32), Cut>, id: u32, size: f32, lean: bool, sit: Option<[f32; 2]>) -> Option<Image> {
    const N: i32 = 16; // looked at this much finer each way
    let font = skrifa::FontRef::from_index(data, index).ok()?; let all = font.outline_glyphs();
    let at = skrifa::instance::Size::new(size);
    let cut = cut.or_insert_with(|| {
        let hint = if font.table_data(skrifa::Tag::new(b"fpgm")).is_some() { HintingInstance::new(&all, at, LocationRef::default(), Target::Mono).ok() } else { None };
        let mut l = Trace(vec![], 0.0, None); // an l is one upright
        let drawn = font.charmap().map('l').and_then(|g| all.get(g)).is_some_and(|g| match &hint { Some(h) => g.draw(DrawSettings::hinted(h, false), &mut l).is_ok(), None => g.draw(DrawSettings::unhinted(at, LocationRef::default()), &mut l).is_ok() });
        let give = if drawn && !l.0.is_empty() {
            let (a, p) = zeno::Mask::new(&l.0[..]).transform(Some(zeno::Transform::scale(32.0, 32.0))).render();
            let row = (p.height / 2 * p.width) as usize; let thick = a[row..row + p.width as usize].iter().filter(|v| **v > 127).count() as f32 / 32.0;
            let bold = font.attributes().weight.value() >= 600.0 && size >= 10.0;
            ((thick - (thick - 0.1).round().max(if bold { 2.0 } else { 1.0 })) / 2.0).clamp(-0.4, 0.35)
        } else { 0.0 };
        Cut { hint, give }
    });
    let give = (cut.give.abs() * N as f32).round() as i32;
    let mut path = Trace(vec![], if lean { 0.2126 } else { 0.0 }, sit); let glyph = all.get(skrifa::GlyphId::new(id))?;
    if cut.hint.as_ref().is_none_or(|h| glyph.draw(DrawSettings::hinted(h, false), &mut path).is_err()) {
        path.0.clear(); glyph.draw(DrawSettings::unhinted(at, LocationRef::default()), &mut path).ok()?;
    }
    if path.0.is_empty() { return None; }
    let (fine, p) = zeno::Mask::with_scratch(&path.0[..], bench).transform(Some(zeno::Transform::scale(N as f32, N as f32))).render();
    let (x0, y0) = (p.left.div_euclid(N) - 1, p.top.div_euclid(N) - 1);
    let (w, h) = ((p.left + p.width as i32).div_euclid(N) + 2 - x0, (p.top + p.height as i32).div_euclid(N) + 2 - y0);
    // only the lines through the middles of the pixels are ever looked at: each is written down once, `give` taken off or put on
    let (fw, fh) = (p.width as i32, p.height as i32); let (dx, dy) = (x0 * N - p.left, y0 * N - p.top);
    let thin = cut.give > 0.0; let both = |a: bool, b: bool| if thin { a && b } else { a || b }; let (wide, tall) = ((w * N) as usize, (h * N) as usize);
    // a row at a time, with as much nothing on either side of it as is looked at there
    let mut across = vec![false; wide * h as usize]; let mut row = vec![false; wide + 2 * give as usize]; let (from, skip) = ((-(dx - give)).max(0) as usize, (dx - give).max(0) as usize);
    for (j, out) in across.chunks_exact_mut(wide).enumerate() {
        let y = j as i32 * N + N / 2 + dy; if y < 0 || y >= fh { continue; }
        row.fill(false); if from < row.len() { for (o, v) in row[from..].iter_mut().zip(fine[(y * fw) as usize..][..fw as usize].iter().skip(skip)) { *o = *v > 127; } }
        let far = &row[2 * give as usize..]; if thin { for ((o, a), b) in out.iter_mut().zip(&row).zip(far) { *o = *a & *b; } } else { for ((o, a), b) in out.iter_mut().zip(&row).zip(far) { *o = *a | *b; } }
    }
    let mut down = vec![false; tall * w as usize]; let first = (-dy).max(0) as usize;
    for (j, out) in down.chunks_exact_mut(tall).enumerate() {
        let x = j as i32 * N + N / 2 + dx; let at = |x: i32| (x >= 0 && x < fw).then_some(x as usize); let (a, b) = (at(x - give), at(x + give)); if a.is_none() && b.is_none() { continue; }
        for (o, line) in out[first.min(tall)..].iter_mut().zip(fine.chunks_exact(fw as usize).skip(dy.max(0) as usize)) { *o = both(a.is_some_and(|a| line[a] > 127), b.is_some_and(|b| line[b] > 127)); }
    }
    let mut a = vec![0u8; (w * h) as usize];
    for y in 0..h { for x in 0..w { if across[(y * w * N + x * N + N / 2) as usize] { a[(y * w + x) as usize] = 255; } } }
    // strokes no middle fell in: along the rows, then down the columns
    for (long, all, down) in [(w, &across, false), (h, &down, true)] {
        for (j, line) in all.chunks_exact((long * N) as usize).enumerate() {
            let j = j as i32; let mut end = 0;
            while let Some(s) = line[end..].iter().position(|v| *v) {
                let s = end + s; end = line[s..].iter().position(|v| !*v).map_or(line.len(), |n| s + n); let (s, i) = (s as i32, end as i32);
                let first = (s - N / 2 + N - 1).div_euclid(N); // the first middle at or after the start
                if first * N + N / 2 >= i && i - s > 1 {
                    let put = |k: i32| if down { (k * w + j) as usize } else { (j * w + k) as usize };
                    let lit = |k: i32, a: &[u8]| k >= 0 && k < long && a[put(k)] > 0;
                    if !lit(first - 1, &a) && !lit(first, &a) { let k = ((s + i) / 2).div_euclid(N).clamp(0, long - 1); a[put(k)] = 255; }
                }
            }
        }
    }
    Some(Image { placement: zeno::Placement { left: x0, top: y0, width: w as u32, height: h as u32 }, data: a, ..Image::new() })
}
struct Trace(Vec<zeno::Command>, f32, Option<[f32; 2]>);
impl Trace { fn at(&self, x: f32, y: f32) -> zeno::Point { let y = self.2.map_or(y, |[k, up]| y * k + up); zeno::Point::new(x + y * self.1, -y) } }
impl skrifa::outline::OutlinePen for Trace {
    fn move_to(&mut self, x: f32, y: f32) { let p = self.at(x, y); self.0.push(zeno::Command::MoveTo(p)); }
    fn line_to(&mut self, x: f32, y: f32) { let p = self.at(x, y); self.0.push(zeno::Command::LineTo(p)); }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) { let (c, p) = (self.at(a, b), self.at(x, y)); self.0.push(zeno::Command::QuadTo(c, p)); }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) { let (c, d, p) = (self.at(a, b), self.at(c, d), self.at(x, y)); self.0.push(zeno::Command::CurveTo(c, d, p)); }
    fn close(&mut self) { self.0.push(zeno::Command::Close); }
}
/// Out of focus by so many pixels: three times the mean of its neighbours is as good as any curve. What is thin is not lost in it.
fn blur(a: &mut [u8], w: usize, h: usize, r: f32) {
    let k = ((r * 1.88) as usize / 2).max(1); let mut v: Vec<f32> = a.iter().map(|v| f32::from(*v)).collect(); crate::shape::meant(&mut v, w, h, [k; 3]);
    for (a, v) in a.iter_mut().zip(v) { *a = (v * 1.7).min(255.0) as u8; }
}
/// How wide a line is when every letter is a whole number of pixels.
/// Hard letters are wider than the ones the lines were broken by: a line that would run out of its box ends a word sooner.
fn fit(l: &mut Layout<()>, max: f32) {
    let mut each: Vec<f32> = vec![];
    for _ in 0..80 {
        let over: Vec<f32> = l.lines().map(|n| whole(&n) - n.metrics().hanging_advance.round() - max).collect(); let Some(i) = over.iter().position(|o| *o > 1.0) else { return };
        each.resize(i, max); let had = l.lines().nth(i).map_or(max, |n| n.metrics().advance - n.metrics().hanging_advance); each.push((had - 1.0).max(1.0)); // the lines after it begin anew
        let mut b = l.break_lines(); b.state_mut().set_layout_max_advance(max); let mut k = 0;
        loop { b.state_mut().set_line_max_advance(each.get(k).copied().unwrap_or(max)); match b.break_next() { Some(parley::YieldData::LineBreak(_)) => k += 1, Some(_) => {} None => break } }
        b.finish();
        if l.lines().nth(i).is_some_and(|n| n.text_range().len() < 2) { return; } // a box narrower than a letter
    }
}
fn whole(line: &parley::Line<()>) -> f32 {
    line.items().map(|i| match i { PositionedLayoutItem::GlyphRun(r) => r.glyphs().map(|g| g.advance.round()).sum::<f32>(), PositionedLayoutItem::InlineBox(b) => b.width.round() }).sum()
}
fn blend(im: &Image, x0: i32, y0: i32, w: usize, h: usize, mut put: impl FnMut(usize, u8)) {
    for y in 0..im.placement.height as i32 {
        for x in 0..im.placement.width as i32 {
            let (px, py) = (x0 + x, y0 + y);
            let v = im.data[(y * im.placement.width as i32 + x) as usize];
            if v > 0 && px >= 0 && py >= 0 && (px as usize) < w && (py as usize) < h { put(py as usize * w + px as usize, v); }
        }
    }
}

/// A sign, from layers laid on each other: `+` puts something there, `-` cuts it out; `f` is what the path encloses, `s24` a round
/// line 2.4 wide along it, `b16` both.
pub fn icon(path: &str, px: usize) -> Vec<u8> {
    let s = px as f32 / 24.0; let mut all = vec![0f32; px * px];
    for l in path.split('|') {
        let (how, d) = l.split_once(' ').unwrap_or(("+f", l)); let (cut, kind, wide) = (how.starts_with('-'), how.as_bytes().get(1).copied().unwrap_or(b'f'), how.get(2..).and_then(|w| w.parse::<f32>().ok()).unwrap_or(0.0) / 10.0);
        let mut lay = |style: zeno::Style| { let (data, _) = zeno::Mask::new(d).style(style).transform(Some(zeno::Transform::scale(s, s))).size(px as u32, px as u32).render(); for (a, v) in all.iter_mut().zip(data) { let v = v as f32 / 255.0; *a = if cut { *a * (1.0 - v) } else { *a + v - *a * v }; } };
        if kind != b's' { lay(zeno::Fill::NonZero.into()); } if kind != b'f' { lay(zeno::Stroke::new(wide).cap(zeno::Cap::Round).join(zeno::Join::Round).into()); }
    }
    all.into_iter().map(|v| (v * 255.0).round() as u8).collect()
}

/// A disc, for the material samples.
pub fn disc(px: f32) -> Mask {
    let n = px.ceil() as usize + 4;
    let (c, r) = (n as f32 / 2.0, px / 2.0);
    Mask { w: n, h: n, a: (0..n * n).map(|i| (r + 0.5 - ((i % n) as f32 + 0.5 - c).hypot((i / n) as f32 + 0.5 - c)).clamp(0.0, 1.0)).collect() }
}
