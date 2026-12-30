//! The first minute: a look, a picture, a song, a line, and it is done (dress/quick.rs).
use super::{*, play_tests::again};
use warren_page::Page as Wear;
use super::super::{account::Do as Desk, dress::{Do, Tray, quick::EASY}, faces::Do as Face};

const SIZES: [[f32; 2]; 4] = [[1470.0, 849.0], [820.0, 1180.0], [390.0, 844.0], [320.0, 568.0]];
/// Somebody whose page is as it came.
fn new(size: [f32; 2]) -> App { let mut a = inside(); a.resize(size[0], size[1], 1.0, [0.0; 2]); a.house.rooms[0].era = None; a.web.rev += 1; a.quick_start(); shell(&mut a); rest(&mut a); a.asks(); a }
fn row(a: &App, n: usize) -> [f32; 2] { spot(a, Act::Dressing(Do::Row(n))).unwrap_or_else(|| panic!("row {n}")) }
fn mine(a: &App) -> Wear { a.house.rooms[0].era.clone().expect("a page") }

#[test] fn it_asks_for_a_picture_a_song_and_a_line_and_nothing_else() {
    for size in SIZES { for lang in ["th", "en"] {
        let mut a = new(size); a.manner(lang, false); rest(&mut a); assert!(a.quick() && a.place == Place::Page(0) && mine(&a).id == EASY[0].0, "{size:?}");
        for (id, _) in EASY {
            if mine(&a).id != id { press(&mut a, Act::Era(nth(id))); rest(&mut a); } assert!(a.quick() && mine(&a).id == id, "another look, and it still asks: {id} {size:?}");
            // what there is to press: the three and more, what it asks for, the end, the way to everything. No tool of the workshop, no handle
            for y in EASY.map(|e| e.0).into_iter().filter(|y| *y != id) { assert!(spot(&a, Act::Era(nth(y))).is_some(), "{y} beside {id} {size:?}"); }
            for n in 0..3 { row(&a, n); } for act in [Act::Done, Act::Dressing(Do::All), Act::Dressing(Do::Open(Tray::Years))] { assert!(spot(&a, act).is_some(), "{act:?} {id} {size:?}"); }
            for act in [Do::Undo, Do::Leave, Do::Words, Do::Open(Tray::Stickers), Do::Open(Tray::Ground)] { assert!(spot(&a, Act::Dressing(act)).is_none(), "{act:?} is for later"); }
            // everything in it is as large as a thumb, lies in the window, and says what it is
            for h in a.hits.iter().filter(|h| matches!(h.act, Act::Dressing(Do::Row(_) | Do::All) | Act::Done)) { assert!(h.half[1] * 2.0 >= 36.0 && h.c[1] + h.half[1] <= size[1] + 0.5 && h.c[0] - h.half[0] >= 0.0 && h.c[0] + h.half[0] <= size[0] + 0.5, "{:?} {:?} {:?} {size:?}", h.act, h.c, h.half); }
            // their name is seen over it, and a good part of the page
            let n = a.where_words("title").expect("a name").1; assert!(n.c[1] > 0.0 && n.c[1] + n.half[1].min(60.0) < a.foot_top() - a.view()[0] + 1.0, "{id} {size:?}: the name is under the card, {:?} {:?}", n.c, n.half);
            assert!(a.foot_top() - a.view()[0] > size[1] * 0.38, "{id} {size:?}: {} of the page is left", a.foot_top() - a.view()[0]);
        }
        again(a);
    } }
}
#[test] fn what_is_written_stands_on_the_page_and_in_the_row() {
    for size in SIZES { for (id, _) in EASY {
        let mut a = new(size); if mine(&a).id != id { press(&mut a, Act::Era(nth(id))); rest(&mut a); }
        let p = row(&a, 2); tap(&mut a, p[0], p[1]); let slot = a.web.edit.clone().unwrap_or_else(|| panic!("{id} {size:?}: it can be typed")); shell(&mut a); rest(&mut a); a.typed("ชานมไข่มุก", true); a.frame(); assert_eq!(mine(&a).words.get(&slot).map(String::as_str), Some("ชานมไข่มุก"), "{id} {size:?}");
        a.finish(); rest(&mut a); assert!(a.quick() && a.web.edit.is_none()); let row = a.dress_name(Do::Row(2)).expect("a name"); assert!(row.contains("ชานมไข่มุก"), "{id} {size:?}: the row says what is in it: {row}"); again(a);
    } }
}
#[test] fn the_end_is_one_press_and_it_does_not_come_back() {
    for size in SIZES {
        let mut a = new(size); press(&mut a, Act::Done); rest(&mut a); assert!(!a.dressing() && !a.quick() && a.place == Place::Page(0) && mine(&a).id == EASY[0].0 && !mine(&a).starter, "{size:?}");
        // whoever dresses again has all of it
        a.act(Act::Dress); rest(&mut a); assert!(a.dressing() && !a.quick(), "{size:?}"); a.act(Act::Done); rest(&mut a);
        // and a page with something on it is never asked again
        let mut e = mine(&a); e.words.insert("about".into(), "x".into()); a.house.rooms[0].era = Some(e); a.quick_start(); assert!(!a.quick(), "{size:?}"); again(a);
    }
}
#[test] fn everything_is_one_press_away() {
    let mut a = new(SIZES[2]); press(&mut a, Act::Dressing(Do::All)); rest(&mut a); assert!(a.dressing() && !a.quick()); assert!(spot(&a, Act::Dressing(Do::Open(Tray::Stickers))).is_some());
    let mut a = new(SIZES[2]); press(&mut a, Act::Dressing(Do::Open(Tray::Years))); rest(&mut a); assert!(a.quick()); a.act(Act::Era(nth("2007"))); rest(&mut a); assert_eq!(mine(&a).id, "2007"); press(&mut a, Act::Dressing(Do::Open(Tray::Years))); rest(&mut a); assert!(a.quick() && a.web.dress.tray == Tray::None, "and back"); row(&a, 0); row(&a, 2);
}
#[test] fn a_song_and_a_picture_are_asked_for_by_name() {
    let mut a = new(SIZES[2]); // every picture there is, a photo of one's own among them; and back to the first steps with the one that was chosen
    let p = row(&a, 0); let asks = tap(&mut a, p[0], p[1]); assert!(!asks.iter().any(|x| matches!(x, Ask::Pick { .. })), "nothing is asked of them: {asks:?}"); rest(&mut a); a.frame(); assert!(matches!(a.over, Some(over::Over::Desk(super::super::account::Desk::Faces)))); assert!(spot(&a, Act::Desk(Desk::Face)).is_some(), "their own photo");
    press(&mut a, Act::Faces(Face::One(2))); press(&mut a, Act::Faces(Face::Use)); rest(&mut a); a.frame(); assert!(a.over.is_none() && a.quick() && a.house.rooms[0].face.starts_with("/face/"), "{}", a.house.rooms[0].face);
    // where a photo hangs on the page already, that one is changed
    a.house.rooms[0].era.as_mut().expect("a page").photos.insert("me".into(), "/media/u/01a-me/a.jpg".into()); a.web.rev += 1; rest(&mut a); a.frame(); let p = row(&a, 0); let asks = tap(&mut a, p[0], p[1]); assert!(asks.iter().any(|x| matches!(x, Ask::Pick { most: 1, .. })), "{asks:?}"); assert_eq!(a.web.swap.as_deref(), Some("me"));
    let p = row(&a, 1); tap(&mut a, p[0], p[1]); rest(&mut a); assert!(a.web.dress.tray == Tray::Song && a.quick()); press(&mut a, Act::Dressing(Do::Open(Tray::Song))); rest(&mut a); assert_eq!(a.web.dress.tray, Tray::None); row(&a, 1);
}
/// From the website: the address says that somebody is new, and it waits until the server has said how their page is.
#[test] fn the_address_of_somebody_new_opens_it_once_their_page_is_known() {
    let mut a = inside(); a.house.rooms[0].era = Some(Wear { id: "2023".into(), ..Wear::default() }); a.go("/app/start"); rest(&mut a); assert_eq!(a.place, Place::Page(0)); assert!(!a.quick() && a.mine.start, "not before it is known"); a.net.homed = 1; rest(&mut a); assert!(a.quick(), "as soon as it is known"); a.go("/app/start"); rest(&mut a); assert!(a.quick() && a.house.trying.is_none(), "said twice, it is there once");
    let mut b = open(sample(), 390.0, 844.0); b.go("/app/start"); rest(&mut b); assert!(!b.quick() && !b.mine.start, "nobody is signed in"); let _ = Desk::Out;
}
/// Letters come faster than pictures on a slow phone: between two of them the field already says what was typed, or the shell puts the old text back over it.
#[test] fn letters_typed_between_two_pictures_are_not_taken_back() {
    let mut a = new([390.0, 844.0]); let p = row(&a, 1); tap(&mut a, p[0], p[1]); shell(&mut a); rest(&mut a); assert_eq!(a.field().map(|f| (f.id, f.text)), Some(("tune".into(), String::new())));
    for t in ["h", "ht", "https://youtu.be/abcdefghijk"] { a.typed(t, false); assert_eq!(a.field().expect("still there").text, t); } a.frame(); assert_eq!(a.field().expect("still there").text, "https://youtu.be/abcdefghijk");
}
/// A picture that was dropped or pasted, and not asked for, is the page's own too: there is nothing here to move or take off another one with.
#[test] fn a_picture_that_just_came_is_the_one_of_the_page() {
    for size in [SIZES[0], [390.0, 844.0]] { let mut a = new(size); a.web.swap = None; a.add_photo("my-1"); rest(&mut a); let p = mine(&a); assert!(p.things.is_empty(), "{size:?}: {:?}", p.things); assert!(a.quick()); }
}
