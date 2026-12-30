//! Where a line of Thai may break. Thai is written without spaces, so somebody has to know its words. ICU's way of asking its list (the longest word
//! from the left, again and again) loses its step at the first word that could also be longer ("กันยา|วจนลื|มเว|ลา" for กัน|ยาว|จน|ลืม|เวลา) and comes to
//! pieces at every word it does not know. Here the letters that belong together are put together first, and then the whole run is looked at: the
//! fewest words that cover it, and what nobody knows (a name, a joke) in one piece, unless a word stands in it (มิว|น่า): then between two syllables. The list is the same one everywhere (lists.rs), and so are the breaks.
//!
//! Parley only takes a list, not places. So it gets one made for the very text it lays out, with the words found here (`list`): read ICU's way that
//! one can only end where a word ends. What a caret steps over, word by word, follows from it too.
use icu_collections::codepointinvlist::CodePointInversionList;
use icu_segmenter::provider::DictionaryBreakData;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;
use zerotrie::ZeroTrieSimpleAscii;
use zerovec::ZeroVec;

/// What people write here every day and the list does not have; with a + before it
/// what is said all the time, with a - what the list has and is no word.
const MORE: &str = include_str!("thai.txt");
static OURS: LazyLock<ZeroTrieSimpleAscii<Vec<u8>>> = LazyLock::new(|| trie(MORE.lines().filter(|l| !l.starts_with('#')).flat_map(str::split_whitespace).map(|w| { let w = w.split_at(usize::from(w.starts_with(['+', '-']))); (w.1.chars().map(place).collect(), match w.0 { "" => 0, "-" => 1, _ => 2 }) })));

/// A Thai letter as the lists made here have it.
fn place(c: char) -> u8 { (c as u32).wrapping_sub(0xe00).min(127) as u8 }
fn trie(words: impl Iterator<Item = (Vec<u8>, usize)>) -> ZeroTrieSimpleAscii<Vec<u8>> { ZeroTrieSimpleAscii::try_from(&words.filter(|w| !w.0.is_empty()).collect::<BTreeMap<_, _>>()).unwrap_or_else(|_| ZeroTrieSimpleAscii::from_store(vec![])) }

/// Letters that are looked up in a list (digits, the baht and what ends a chapter are not).
fn letter(c: char) -> bool { matches!(c, '\u{e01}'..='\u{e3a}' | '\u{e40}'..='\u{e4e}') }
fn consonant(c: char) -> bool { matches!(c, 'ก'..='ฮ') }
fn first(c: char) -> bool { matches!(c, 'เ'..='ไ') }
fn tone(c: char) -> bool { matches!(c, '\u{e48}'..='\u{e4b}') }
/// Stands on, under or behind a letter, and never without it.
fn mark(c: char) -> bool { matches!(c, 'ะ' | '\u{e31}' | 'า' | '\u{e33}' | '\u{e34}'..='\u{e3a}' | 'ๅ' | '\u{e47}'..='\u{e4e}') }
/// Two letters said as one after a vowel that is written before them: เกล่า, ใหม่, ไกล. Only where the second cannot begin a word of its own (ไป|ร้าน,
/// แก|รู้): what the list knows may end anywhere, and too much put together would keep it from that.
fn pair(v: char, a: char, b: char, n: char) -> bool {
    let two = (match b { 'ร' => "กขคตปผพทบดฟส", 'ล' => "กขคปผพฟบ", 'ว' => "กขค", 'ง' | 'ญ' | 'น' | 'ม' | 'ย' => "ห", _ => "" }).contains(a) || a == 'ห' && "รลว".contains(b);
    two && match v { 'เ' => matches!(n, '\u{e34}'..='\u{e37}' | '\u{e47}' | 'า' | 'ะ') || tone(n), 'แ' | 'โ' => matches!(n, '\u{e47}' | 'ะ'), _ => "หกค".contains(a) && (tone(n) || !mark(n)) }
}

/// Letters no line may come between: from where to where, and how far that is without what is only drawn out (นะะะ, ๆ).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Lump { from: usize, core: usize, to: usize, /// a letter by itself, with nothing in it that can be said
    mute: bool, /// and one that ends what stands before it, with a letter that is not said (มต์)
    dead: bool }
fn lumps(c: &[char]) -> Vec<Lump> {
    let at = |i: usize| c.get(i).copied().unwrap_or(' '); let mut v: Vec<Lump> = vec![]; let mut i = 0;
    while i < c.len() {
        let from = i; let led = first(c[i]); while first(at(i)) { i += 1; }
        let head = i; if consonant(at(i)) { i += 1; } else if i == from { i += 1; }
        if led && head < i && pair(at(head - 1), at(head), at(i), at(i + 1)) { i += 1; }
        // what stands on it; the same one twice is only drawn out
        while mark(at(i)) && at(i) != at(i - 1) { i += 1; }
        let said = |v: char, i: usize| c[from..i].contains(&v);
        // these are never the end of a syllable
        if consonant(at(i)) && (said('\u{e31}', i) && !said('ะ', i) || said('\u{e37}', i) || said('\u{e47}', i) && c[from..i] != ['ก', '\u{e47}']) { i += 1; if at(i) == 'ะ' && at(i - 1) == 'ว' { i += 1; } }
        else if c[from] == 'เ' && said('\u{e35}', i) && at(i) == 'ย' { i += 1; }
        let mut core = i;
        loop {
            let same = c[i - 1]; let n = c[i..].iter().take_while(|x| **x == same).count();
            // a letter that is not said ends what was before it, with whatever stands between: ศุก+ร์, จัน+ทร์, สิท+ธิ์
            let dead = |k: usize| (0..k).all(|j| consonant(at(i + j))) && (at(i + k) == '์' || matches!(at(i + k), '\u{e34}' | '\u{e38}') && at(i + k + 1) == '์');
            if core == i && let Some(k) = (1..=2).find(|k| dead(*k)) { while at(i + k) != '์' { i += 1; } i += k + 1; core = i; }
            else if matches!(at(i), 'ๆ' | 'ฯ') { i += 1; }
            else if n > 0 && mark(same) { i += n; }
            else if core < i && mark(at(i)) { i += 1; }
            else { break; }
        }
        let dead = c[from..core].contains(&'์') && !c[from..core].iter().any(|c| first(*c) || mark(*c) && *c != '์' && !tone(*c)); let mute = c[from..core].iter().filter(|c| consonant(**c)).count() < 2 && !c[from..core].iter().any(|c| (first(*c) || mark(*c)) && *c != '์' && !tone(*c));
        v.push(Lump { from, core, to: i, mute, dead });
    }
    v
}

/// What the machine has, or the shell brought.
pub struct Known<'a> { place: [u8; 128], trie: &'a ZeroTrieSimpleAscii<ZeroVec<'a, u8>> }
impl<'a> Known<'a> {
    pub fn new(d: &'a DictionaryBreakData<'a>) -> Option<Known<'a>> {
        let DictionaryBreakData::ZeroTrie { alphabet, trie } = d else { return None }; let mut place = [0xff; 128];
        for (k, p) in place.iter_mut().enumerate() { if let Some(n) = char::from_u32(0xe00 + k as u32).and_then(|c| alphabet.position(c)) { *p = n as u8; } } Some(Known { place, trie })
    }
}

/// What it costs to say that something is a word: any that is known the same, so that few long ones win over many short ones.
const WORD: u32 = 100;
/// Two letters: the list has every one that ever was a word, and most are only pieces of names now (ฟุ|มิ|โกะ). These cost so much more, but for the
/// ones that are said all the time.
const SHORT: u32 = 40;
/// And one that is said all the time (+ in thai.txt) a little less than any other: of two ways to read a run it is mostly the one.
const COMMON: u32 = 10;
/// A last letter that is drawn out.
const AGAIN: u32 = 50;
/// The first piece of what nobody knows, and every further one: dearer than a word, so that it ends where words begin again.
const STRANGE: [u32; 2] = [165, 135];
/// Something that cannot be said by itself.
const MUTE: u32 = 220;
/// A letter by itself at the head of what nobody knows: it may as well be the end of what is before it (เซส|ที่ and not เซ|สที่).
const LONE: u32 = 30;
/// No way at all.
const FAR: u32 = 1 << 30;

/// Where the words of one run end, as places in `c`. `cut`: dots stand where it went on, and the last word may be only the beginning of one.
fn ends(c: &[char], cut: bool, known: Option<&Known>) -> Vec<usize> {
    let l = lumps(c); let n = l.len(); if n < 2 { return vec![c.len()]; }
    let mut stop = vec![0; c.len() + 1]; for (k, x) in l.iter().enumerate() { stop[x.core] = k + 1; stop[x.to] = k + 1; }
    // from each lump on, the cheapest way to the end of the run: with a word that is known (and where it ends; of two as cheap the longer), or on with
    // what is not known, which goes on until a word is cheaper
    let mut word = vec![(FAR, n); n + 1]; word[n].0 = 0; let mut on = vec![0; n + 1]; let mut all = vec![0; n + 1]; let strange = |a: usize, on: &[u32], word: &[(u32, usize)]| STRANGE[0] + if l[a].dead { MUTE } else { 0 } + if l[a].mute { LONE + (word[a + 1].0 + MUTE).min(STRANGE[1] + on.get(a + 2).copied().unwrap_or(FAR)) } else { on[a + 1] };
    for a in (0..n).rev() {
        let (mut t, mut o) = (known.map(|d| (d, d.trie.cursor())), OURS.cursor()); for (k, x) in c[l[a].from..].iter().enumerate() {
            if let Some((d, t)) = &mut t { t.step(d.place.get(place(*x) as usize).copied().unwrap_or(0xff)); } o.step(place(*x)); if o.is_empty() && t.as_ref().is_none_or(|t| t.1.is_empty()) { break; }
            let ours = o.take_value(); let is = t.as_mut().is_some_and(|t| t.1.take_value().is_some()) && ours != Some(1) || matches!(ours, Some(0 | 2));
            let b = stop[l[a].from + k + 1]; if cut && b == n && !is && word[a].0 > WORD { word[a] = (WORD, n); } if !is || b <= a { continue; }
            // (and its last letter again and again, as one says it: มากกก)
            let own = if ours == Some(2) { WORD - COMMON } else if k < 2 { WORD + SHORT } else { WORD }; let again = l[b..].iter().take_while(|m| m.mute && m.core == m.from + 1 && c[m.from] == *x).count();
            for (b, more) in [(b, 0), (b + again, AGAIN)].into_iter().take(1 + usize::from(again > 0)) { let cost = all[b] + own + more; if cost < word[a].0 || cost == word[a].0 && b > word[a].1 { word[a] = (cost, b); } }
        }
        all[a] = word[a].0.min(strange(a, &on, &word)); on[a] = word[a].0.min(STRANGE[1] + on[a + 1]);
    }
    let mut v = vec![]; let mut a = 0; while a < n { a = if word[a].0 <= strange(a, &on, &word) { word[a].1 } else { let mut b = a + 1; if l[a].mute && b < n && STRANGE[1] + on[b + 1] < word[b].0 + MUTE { b += 1; } while b < n && on[b] < word[b].0 { b += 1; } b }; v.push(l[a - 1].to); } v
}

/// What is written in Thai letters without anything between: where it begins, its letters, and whether dots cut it short.
fn runs(text: &str) -> impl Iterator<Item = (usize, Vec<char>, bool)> + '_ {
    let mut at = 0; text.split(|c| !letter(c)).filter_map(move |r| { let from = at; let to = at + r.len(); let after = &text[to..]; at = to + after.chars().next().map_or(0, char::len_utf8); (!r.is_empty()).then(|| (from, r.chars().collect(), after.starts_with("...") || after.starts_with('…'))) })
}
/// A list for this text alone, with which ICU ends its words where they end here. None: there is no Thai in it.
pub fn list(text: &str, known: Option<&Known>) -> Option<DictionaryBreakData<'static>> {
    let runs: Vec<Vec<Vec<u8>>> = runs(text).map(|(_, c, cut)| { let mut from = 0; ends(&c, cut, known).into_iter().map(|to| { let w = c[from..to].iter().map(|c| place(*c)).collect(); from = to; w }).collect() }).collect(); if runs.is_empty() { return None; } let mut all: BTreeSet<Vec<u8>> = runs.iter().flatten().cloned().collect();
    // ICU takes the longest that fits, and what is a word here may fit too far somewhere else: there it gets this one with the next ones as one word
    loop { let had = all.len(); for r in &runs { let whole = r.concat(); let mut at = 0; for (k, w) in r.iter().enumerate() {
        let rest = &whole[at..]; let far = all.range(w.clone()..).take_while(|x| x.starts_with(w)).filter(|x| rest.starts_with(x)).map(Vec::len).max().unwrap_or(w.len());
        if far > w.len() { let mut to = 0; for w in &r[k..] { to += w.len(); if to >= far { break; } } all.insert(rest[..to].to_vec()); } at += w.len();
    } } if all.len() == had { break; } }
    let t = trie(all.into_iter().map(|w| (w, 0))).into_store(); static LETTERS: [u32; 2] = [0xe00, 0xe80]; let letters: Vec<u8> = LETTERS.iter().flat_map(|c| { let [a, b, c, _] = c.to_le_bytes(); [a, b, c] }).collect();
    Some(DictionaryBreakData::ZeroTrie { alphabet: CodePointInversionList::try_from_inversion_list(ZeroVec::parse_bytes(&letters).ok()?.into_owned()).ok()?, trie: ZeroTrieSimpleAscii::from_store(ZeroVec::from(t)) })
}
/// Where a line may break in the Thai of `text`, as a place in it: for looking at (examples/thai.rs) and for the tests.
pub fn breaks(text: &str, known: Option<&Known>) -> Vec<usize> {
    // (every one of these letters takes three bytes)
    runs(text).flat_map(|(at, c, cut)| { let mut e = ends(&c, cut, known); e.pop(); e.into_iter().map(move |e| at + e * 3) }).collect()
}

#[cfg(test)] mod tests {
    use super::*;
    use crate::text::{Look, Type};
    fn split(t: &str) -> String { let d = crate::lists::inside("thaidict").expect("inside"); let k = Known::new(d.get()); let mut o = t.to_string(); for b in breaks(t, k.as_ref()).into_iter().rev() { o.insert(b, '|'); } o }
    /// As somebody who reads Thai would end the lines. A | is where one may end; nowhere else inside of what is written together.
    const SAID: &str = "เลย|นั่ง|คุย|กัน|ยาว|จน|ลืม|เวลา 555
ถ่าย|ไป 40 รูป ได้|รูป|เดียว|ที่|ไม่มี|ใคร|หลับตา 😭 เดี๋ยว|ส่ง|ให้|ใน Warren นะ พรุ่งนี้|ไป|กิน|ชาบู|กัน|ไหม เพื่อนๆ ไป|กัน|หมด|แล้ว
หู|ฟัง|ก็|แบต|หมด เลย|ได้ยิน|เสียง|คุณ|ป้า|ข้างๆ คุย|โทรศัพท์
แวะ|มา|เม้น|ให้|แล้ว|น้า เม้น|กลับ|ด้วยยย เพลง|เพราะ|มากก ขอ|โหลด|ได้|ป่าว
มานะะะ จะ|ไม่|มา|ก็|บอกกก|กัน|ก่อน
คน|เยอะ|เกิน|ขอ|กลับ|บ้าน|ก่อน
แมว|ข้าง|บ้าน|มา|นอน|บน|รองเท้า|อีก|แล้ว
ยาย|ชง|มะนาว|ให้|ละ พรุ่งนี้|กลับ|มา|กรี๊ด|ได้
อย่า|เพิ่ง|นอน|ดิ|คุย|กัน|ก่อน
ลุง|ยาม|ให้|ลูกอม|มา|สอง|เม็ด
เรา|ว่า|มัน|ก็|โอเค|นะ|แต่|เขา|คง|ไม่|ชอบ
พรุ่งนี้|ไป|ร้าน|แผ่น|เสียง|กัน|มั้ย
ห้อง|คุย|หลาย|ห้อง อย่าง|น้อย|หนึ่ง|ชั้น
ดู|เพจ|เทอ|อยุ่ รูป|โปร|ใหม่|น่ารัก|อ่ะ
ใช้iPhoneแล้ว|มานะ5555ขำ
ระบบ|บอก|คุณ|ทันที
ส่วน|ที่|เหลือ|ออนไลน์|แล้ว
แก|รู้|ปะ กด|เล่น|ที่|เพลเยอร์
ถูก|ลบ|ไป|แล้ว
คำ|ที่|ยาว|ม...
คำ|ที่|ยาว|มาก";
    #[test] fn a_line_of_thai_ends_where_a_word_does() { for want in SAID.lines() { assert_eq!(split(&want.replace('|', "")), want); } }
    /// What is known is found beside a name nobody knows; and one with no word in it stays in one piece.
    #[test] fn a_name_does_not_take_the_words_beside_it_along() {
        for name in ["มิวน่า", "ซุนโฮ", "ฟุมิโกะ", "กรี๊ดดดด", "งุ้ยยย", "เจอร์รี่", "ปิ๊กกี้"] { let t = format!("เรา|กับ|{name}|ไป|ตลาด"); let got = split(&t.replace('|', "")); assert!(got.starts_with("เรา|กับ|") && got.ends_with("|ไป|ตลาด"), "{got}"); }
        assert_eq!(split("ฟุมิโกะ"), "ฟุมิโกะ"); assert_eq!(split("แบมมมม"), "แบมมมม"); for t in ["", " ", "ก", "ะ", "ๆๆๆ", "เเเเ", "์์", "กกกกกกก", "ฯลฯ", "าาา", "เ"] { let _ = split(t); assert!(list(t, None).is_none() || !t.trim().is_empty()); }
    }
    /// Against how Thai is spelled, whatever the words are: before what stands on or behind a letter, after what is written before one, in front of a
    /// letter that is not said, or with the end of a syllable cut off.
    fn wrong(t: &str, at: usize) -> bool {
        let (a, b): (Vec<char>, Vec<char>) = (t[..at].chars().collect(), t[at..].chars().collect()); let n = a.len(); let back = |k: usize| n.checked_sub(k).map_or(' ', |i| a[i]); let bare = if tone(back(1)) { back(2) } else { back(1) };
        mark(b[0]) || matches!(b[0], 'ๆ' | 'ฯ') || first(back(1)) || matches!(bare, '\u{e31}' | '\u{e37}') || b.get(1) == Some(&'์') || !b.get(1).is_some_and(|c| letter(*c)) && consonant(b[0])
    }
    #[test] fn nothing_the_app_says_or_shows_is_cut_in_a_syllable() {
        let mut texts: Vec<String> = include_str!("../../core/src/say.rs").split('"').map(String::from).collect(); let house: serde_json::Value = serde_json::from_str(include_str!("../../house.json")).expect("reads");
        fn all(v: &serde_json::Value, o: &mut Vec<String>) { match v { serde_json::Value::String(s) => o.push(s.clone()), serde_json::Value::Array(a) => a.iter().for_each(|v| all(v, o)), serde_json::Value::Object(m) => m.values().for_each(|v| all(v, o)), _ => {} } } all(&house, &mut texts);
        let d = crate::lists::inside("thaidict").expect("inside"); let k = Known::new(d.get()); let mut n = 0; for t in &texts { for b in breaks(t, k.as_ref()) { n += 1; assert!(!wrong(t, b), "{}|{}", &t[..b], &t[b..]); } } assert!(n > 4000, "{n}");
        // and as they are laid out: a line ends after a space or where a word does, at any width a word goes into
        let mut ty = Type::new(); for f in ["inter-400", "thai-400"] { ty.add(f, std::fs::read(format!("../fonts/{f}.ttf")).expect(f)); }
        for t in texts.iter().filter(|t| t.chars().any(letter) && !t.contains('\n') && t.chars().count() > 20).take(400) { let ok = breaks(t, k.as_ref()); for max in [200.0, 330.0] {
            let lines = ty.lines(t, None, Look { size: 15.0, max, ..Look::default() }); if lines.concat() != *t { continue; } let mut at = 0; for l in &lines[..lines.len() - 1] { at += l.len(); let (a, b) = (t[..at].chars().last().unwrap_or(' '), t[at..].chars().next().unwrap_or(' ')); assert!(!letter(a) || !letter(b) || ok.contains(&at), "{max}: {}|{}", &t[..at], &t[at..]); }
        } }
    }
}
