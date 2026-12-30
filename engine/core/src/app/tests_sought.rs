//! To somebody, or to some talk, by typing.
use super::*;
use super::with_somebody::{BOTH, with_vex};
use super::super::sought::Found;

/// The keys are pressed, and this is typed.
fn seek(a: &mut App, q: &str) { a.key("find"); shell(a); a.is_typing(true); rest(a); a.is_typing(true); a.typed(q, false); a.tick(0.02); a.frame(); }
fn found(a: &App) -> Vec<Found> { a.sought().concat() }

#[test] fn the_keys_go_to_the_field_and_escape_back_to_where_one_was() {
    for size in BOTH {
        let (mut a, to) = with_vex(size); seek(&mut a, "zzz"); assert_eq!((a.place, a.live), (Place::People, "find"), "{size:?}"); assert!(!a.names_open(), "nothing to choose among"); a.key("escape"); rest(&mut a); assert_eq!((a.place, a.chat, a.text("find").as_str()), (Place::Chats, Some(to), ""), "{size:?}");
        // whoever went there by themselves stays there
        a.act(Act::Tab(Place::People)); a.act(Act::Seek); shell(&mut a); a.is_typing(true); a.typed("vex", false); a.key("escape"); assert_eq!(a.place, Place::People); // and so does whoever went on from there and came back
        a.act(Act::Open(to)); rest(&mut a); seek(&mut a, "v"); a.act(Act::Tab(Place::Feed)); a.act(Act::Tab(Place::People)); a.act(Act::Seek); a.key("escape"); assert_eq!(a.place, Place::People);
    }
}
#[test] fn up_and_down_choose_and_return_goes_there() {
    for size in BOTH {
        let (mut a, to) = with_vex(size); let To::One(i) = to else { panic!() }; a.act(Act::Tab(Place::Feed)); seek(&mut a, "VEX"); assert_eq!(found(&a), [Found::Who(i), Found::Talk(to)], "{size:?}: who, then where one talks with them"); assert!(a.names_open());
        assert!(spot(&a, Act::Open(to)).is_some(), "{size:?}: it lies there"); a.typed("VEX", true); shell(&mut a); rest(&mut a); assert_eq!((a.place, a.text("find").as_str()), (Place::Page(i), ""));
        seek(&mut a, "vex"); a.key("down"); a.tick(0.02); a.frame(); a.key("down"); a.key("down"); a.typed("vex", true); assert_eq!((a.place, a.chat), (Place::Chats, Some(to)), "{size:?}: the last one is the last"); rest(&mut a);
        seek(&mut a, "vex"); a.key("down"); a.key("up"); a.typed("vex", true); assert_eq!(a.place, Place::Page(i)); seek(&mut a, "ve"); a.key("down"); a.typed("vex", false); a.typed("vex", true); assert_eq!(a.place, Place::Page(i), "{size:?}: another letter begins at the first again");
    }
}
#[test] fn groups_and_crews_are_found_by_name_and_by_who_is_in_them() {
    for (w, h) in BOTH {
        let mut a = open(sample(), w, h); let g = a.talks().into_iter().find(|t| matches!(t, To::Many(_))).expect("a group"); let To::Many(k) = g else { panic!() }; a.house.groups[k].name = "ชมรมคนนอนดึก".into(); let who = a.house.groups[k].who.clone(); seek(&mut a, "นอนดึก"); assert_eq!(found(&a), [Found::Talk(g)], "{w}"); a.typed("นอนดึก", true); assert_eq!(a.chat, Some(g));
        let i = a.house.find(&who[0]).expect("in it"); let name = a.house.rooms[i].handle.clone(); seek(&mut a, &name); assert!(found(&a).contains(&Found::Talk(g)), "{w}: {name}");
        let mut a = super::crews_by_hand::with(json!([]), false); a.resize(w, h, 2.0, [0.0; 2]); let n = a.crew_name(0); seek(&mut a, &n); assert!(found(&a).contains(&Found::Crew(0)), "{w}: {n}"); let at = found(&a).iter().position(|f| *f == Found::Crew(0)).unwrap(); for _ in 0..at { a.key("down"); } a.typed(&n, true); rest(&mut a); assert_eq!(a.place, Place::Crew(0));
        let t = a.house.crews[0].talks[0].id.clone(); let t = a.where_is(&t).expect("known"); let n = a.title(t); seek(&mut a, &n); assert!(found(&a).contains(&Found::Talk(t)), "{w}: {n}"); rest(&mut a);
    }
}
#[test] fn what_is_chosen_far_down_comes_into_sight() {
    for size in BOTH {
        let mut a = inside(); a.resize(size.0, size.1, 2.0, [0.0; 2]); for n in 0..40 { a.house.rooms.push(Room { id: format!("01a-n{n}"), name: format!("Nina {n}"), handle: format!("nina{n}"), bond: Bond::Friend, ..Room::default() }); a.stale.push(true); }
        seek(&mut a, "nina"); assert_eq!(found(&a).len(), 40); for _ in 0..39 { a.key("down"); } for _ in 0..3 { a.tick(1.0 / 60.0); a.frame(); } let Found::Who(last) = *found(&a).last().unwrap() else { panic!() }; let p = spot(&a, Act::Card(last)).expect("in sight"); assert!(p[1] > a.top && p[1] < a.top + a.h, "{size:?} {p:?}");
    }
}
/// The keys stand where one looks for somebody, called what this machine calls them; on one without keys nothing does.
#[test] fn the_keys_are_said_where_there_are_any() {
    let said = |a: &mut App| { rest(a); a.kit().heard = Some(vec![]); a.frame(); a.kit().heard.take().unwrap_or_default().iter().any(|h| h.1 == "Ctrl K") };
    let mut a = open(sample(), 1470.0, 849.0); assert!(!said(&mut a)); a.keyed("Ctrl K"); assert!(said(&mut a)); seek(&mut a, "vex"); assert!(!said(&mut a), "one is there already"); let mut a = open(sample(), 402.0, 874.0); a.keyed("Ctrl K"); assert!(!said(&mut a));
}
