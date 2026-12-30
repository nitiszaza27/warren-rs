//! What a look is called where one looks for it: the word people type into Pinterest or TikTok, one line of what it looks like, the other words
//! somebody might think of (in Thai, in English, misspelled), and whom it is for. One line for each; a look that is not in here is found by the name its year has.
use super::year::LOOKS;

/// Whom a look was made for.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(in crate::app) enum For { #[default] All, Two, Friends, Crew, Old }
/// The parts of the tray, in order. The old web is one of its own: those have a page as well.
pub(in crate::app) const PARTS: [(For, &str); 5] = [(For::All, "ทั้งหมด"), (For::Two, "คู่รัก"), (For::Friends, "เพื่อนสนิท"), (For::Crew, "แก๊ง"), (For::Old, "เว็บยุคเก่า")];

pub(in crate::app) struct Found { pub id: &'static str, /// as it is written where people look for it
    pub word: &'static str, /// what there is to see, in Thai (its English is in say.rs)
    pub line: &'static str, pub also: &'static str, pub whom: &'static [For] }
use For::{Crew, Friends, Old, Two};
#[rustfmt::skip]
static ALL: &[Found] = &[
    Found { id: "weirdcore", word: "weirdcore", line: "หน้าต่างเตือนกลางเนินเขียว", also: "weird core wierdcore แปลก หลอน ดวงตา ตา liminal oddcore windows error คอมเก่า", whom: &[Friends] },
    Found { id: "dreamcore", word: "dreamcore", line: "ทะเลสีชมพูกับพระจันทร์", also: "dream core ฝัน ความฝัน พาสเทล pastel liminal poolcore pool สระ เหงา", whom: &[Friends, Two] },
    Found { id: "coquette", word: "coquette", line: "ลูกไม้ โบว์ กุหลาบ", also: "coquete coquettecore โบว์ โบ ลูกไม้ กุหลาบ หวาน คุณหนู ชมพู balletcore bow lace pink girly", whom: &[Two, Friends] },
    Found { id: "sunmoon", word: "sun & moon", line: "คนนึงกลางวัน คนนึงกลางคืน", also: "sun and moon sunmoon พระอาทิตย์ พระจันทร์ อาทิตย์ จันทร์ คู่ แฟน คนรัก คู่รัก matching couple", whom: &[Two] },
    Found { id: "lovelock", word: "love lock", line: "แม่กุญแจที่มีชื่อสองคน", also: "lovelock กุญแจ แม่กุญแจ โซ่ คู่ แฟน คนรัก คู่รัก matching couple chrome heart", whom: &[Two] },
    Found { id: "bff", word: "bff", line: "มือถือฝาพับ พาร์เฟต์ ผีเสื้อ", also: "bestie besties best friend เพื่อน เพื่อนสนิท เพื่อนซี้ ตู้ถ่ายรูป สติกเกอร์ purikura flip phone", whom: &[Friends, Crew] },
    Found { id: "cabincore", word: "cabincore", line: "ล้อมกองไฟในป่าตอนดึก", also: "cabin core camping campfire camp แคมป์ แคมป์ปิ้ง กองไฟ ไฟ ป่า ตั้งแคมป์ แก๊ง cozy", whom: &[Crew, Friends] },
    Found { id: "lofi", word: "lofi", line: "ฝนเกาะกระจก ไฟเมืองเบลอๆ", also: "lo-fi rainy night rain ฝน ฝนตก หน้าต่าง เมือง กลางคืน เศร้า เหงา sad chill ชิล", whom: &[Two, Friends] },
    Found { id: "forestcore", word: "forestcore", line: "ป่าสนกลางหมอก", also: "forest core twilight vampire แวมไพร์ ป่า หมอก ต้นสน เขียว naturecore moss", whom: &[Crew] },
    Found { id: "wintercore", word: "wintercore", line: "หิมะหน้าบ้านใต้เสาไฟ", also: "winter core christmas xmas คริสต์มาส หิมะ หนาว ฤดูหนาว snow cozy", whom: &[Two, Crew] },
    Found { id: "cybercore", word: "cybercore", line: "คอลลาจสีน้ำเงินบนจอเก่า", also: "cyber core ไซเบอร์ น้ำเงิน ฟ้า จอ คอม แฮกเกอร์ hacker techno blue crt", whom: &[Friends, Crew] },
    Found { id: "webcore", word: "webcore", line: "หน้าต่างคอมเก่าบนเนินเขียว", also: "web core old internet windows xp วินโดวส์ หน้าต่าง คอมเก่า ร้านเกม เน็ตคาเฟ่ เดสก์ท็อป desktop", whom: &[Friends, Crew] },
    Found { id: "vaporwave", word: "vaporwave", line: "ถนนต้นปาล์มสีชมพูในเทปเก่า", also: "vapor wave vapourwave synthwave retrowave ปาล์ม ต้นปาล์ม ชมพู ม่วง วิดีโอ เทป vhs 80s", whom: &[Two, Friends] },
    Found { id: "2008", word: "frutiger aero", line: "ฟ้า น้ำ ฟองอากาศ ปี 2008", also: "aero vista ฟองสบู่ ทะเล น้ำ กระจก glass", whom: &[Old, Crew] },
    Found { id: "2007", word: "scene", line: "ม้าลายชมพู ปี 2007", also: "scenecore emo อีโม myspace ม้าลาย ชมพู rawr", whom: &[Old, Friends] },
    Found { id: "2004", word: "goth", line: "ม่านกำมะหยี่แดง ปี 2004", also: "โกธ gothic ดำ แดง แวมไพร์ vampire เทียน", whom: &[Old, Two] },
    Found { id: "2009", word: "gyaru", line: "ซาตินชมพู มือถือ ผีเสื้อ ปี 2009", also: "กยารุ แกล gal ญี่ปุ่น japan เสือดาว leopard deco", whom: &[Old, Friends] },
    Found { id: "2001", word: "Y2K", line: "โครเมียมกับฟองเจล ปี 2001", also: "y2k วายทูเค chrome โครเมียม blob อนาคต futuristic", whom: &[Old] },
    Found { id: "1998", word: "old web", line: "พระจันทร์บนฟ้าดำ ปี 1998", also: "geocities โฮมเพจ homepage 90s ดาว พระจันทร์", whom: &[Old] },
    Found { id: "2011", word: "frutiger metro", line: "ตัวหนังสือบางบนรูปเมือง ปี 2011", also: "metro windows phone เมือง minimal มินิมอล", whom: &[Old] },
    Found { id: "2014", word: "soft grunge", line: "ภาพขาวดำบนทัมเบลอร์ ปี 2014", also: "grunge กรันจ์ tumblr ทัมเบลอร์ ขาวดำ เศร้า indie", whom: &[Old, Two] },
    Found { id: "2016", word: "bedroom pop", line: "ฟ้าม่วงกับคลื่นเสียง ปี 2016", also: "lofi lo-fi เพลง soundcloud ม่วง ส้ม", whom: &[Old, Friends] },
    Found { id: "2020", word: "e-girl", line: "ไฟ LED ม่วงในห้องนอน ปี 2020", also: "egirl eboy e-boy alt tiktok led ไฟ ม่วง โซ่", whom: &[Old, Friends] },
    Found { id: "2022", word: "magazine cover", line: "รูปขาวดำกับชื่อตัวใหญ่ ปี 2022", also: "poster โปสเตอร์ ปก นิตยสาร about me ชมพู ดำ minimal", whom: &[Friends] },
    Found { id: "2023", word: "now playing", line: "หน้าเพลงที่กำลังเล่น ปี 2023", also: "music player spotify เพลง playlist เพลย์ลิสต์ ปกเพลง แดง", whom: &[Friends, Two] },
    Found { id: "2024", word: "hi, i'm", line: "ประโยคแนะนำตัวให้เติมคำ ปี 2024", also: "about me intro แนะนำตัว เติมคำ minimal มินิมอล clean ขาว ฟ้า", whom: &[Friends] },
];
pub(in crate::app) fn of(id: &str) -> Option<&'static Found> { ALL.iter().find(|f| f.id == id) }

/// Letters that count when two words are held beside each other: no spaces, no marks between them, all small.
fn plain(t: &str) -> String { t.chars().filter(|c| c.is_alphanumeric() || ('\u{e31}'..='\u{e4e}').contains(c)).flat_map(char::to_lowercase).collect() }
/// The looks (by their place in `LOOKS`) that whoever typed this means, the nearest first. Every word typed has to be somewhere in one.
pub(in crate::app) fn seek(q: &str, all: &[usize], called: impl Fn(usize) -> &'static str) -> Vec<usize> {
    let whole = plain(q); if whole.is_empty() { return all.to_vec(); } let bits: Vec<String> = q.split_whitespace().map(plain).filter(|b| !b.is_empty()).collect();
    let mut v: Vec<(u8, usize)> = all.iter().filter_map(|k| {
        let f = of(LOOKS[*k]); let name = plain(called(*k)); let word = f.map_or(name.clone(), |f| plain(f.word)); let also: Vec<String> = f.map_or(vec![], |f| f.also.split_whitespace().chain(f.line.split_whitespace()).map(plain).collect());
        let far = |b: &str| if word.starts_with(b) { Some(0) } else if word.contains(b) || name.contains(b) { Some(1) } else if also.iter().any(|a| a.starts_with(b)) { Some(2) } else if b.chars().count() > 2 && also.iter().any(|a| a.contains(b)) { Some(3) } else { None };
        far(&whole).or_else(|| bits.iter().map(|b| far(b)).collect::<Option<Vec<u8>>>().and_then(|v| v.into_iter().max())).map(|n| (n, *k)) }).collect();
    v.sort_by_key(|x| x.0); v.into_iter().map(|x| x.1).collect()
}
