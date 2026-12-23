//! 0030 MultiSelect: rows toggle into chips; a chip's key takes it out; the end keys share no touch area.

use ely_nsh_base::multi_select;
use ely_nsh_base::SelectItem;
use nsh_core::{MountItem, prelude::*};

use crate::{frame_of, start};

#[component]
fn Probe() -> impl IntoElement {
    let value = signal(String::from("none"));
    view()
        .child(
            multi_select()
                .label("channels")
                .items(vec![SelectItem::new("a", "alpha"), SelectItem::new("b", "beta")])
                .remove("remove {item}")
                .clear("clear channels")
                .on_change(move |v: &Vec<String>| value.set(v.join(","))),
        )
        .child(text(move || format!("value:{}", value.get())))
}

#[test]
fn rows_toggle_chips_and_a_chip_key_removes() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:channels", "a").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:alpha").unwrap();
    assert!(app.settle());
    app.press("label:beta").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:a,b"), "{:?}", app.screen().texts());
    app.press_key("escape").unwrap();
    assert!(app.settle());
    app.press("label:remove alpha").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:b"), "{:?}", app.screen().texts());
    app.press("label:clear channels").unwrap();
    assert!(app.settle());
    assert!(app.shows("value:"), "{:?}", app.screen().texts());
}

#[component]
fn Narrow() -> impl IntoElement {
    view().w(px(100.0)).child(
        multi_select()
            .label("inputs")
            .items(vec![SelectItem::new("a", "a"), SelectItem::new("b", "b")])
            .value(vec![SharedString::from("b")])
            .clear("clear inputs"),
    )
}

#[test]
fn the_end_keys_do_not_overlap_when_they_wrap() {
    let (app, seen) = start::<Narrow>();
    let clear = app.screen().press_target("label:clear inputs").unwrap().unwrap();
    let items = seen.lock().unwrap();
    let parent = |id| items.iter().rev().find_map(|item| match item {
        MountItem::Insert { parent, child, .. } if *child == id => Some(*parent),
        _ => None,
    });
    let key = frame_of(&items, clear).unwrap();
    assert!(key.size.width >= px(44.0) && key.size.height >= px(44.0), "{key:?}");
    let below: Vec<_> = items.iter().filter_map(|item| match item {
        MountItem::Insert { child, .. } if *child != clear && parent(*child) == parent(clear) => frame_of(&items, *child),
        _ => None,
    }).filter(|f| f.origin.y > key.origin.y).collect();
    assert!(!below.is_empty(), "the keys did not wrap");
    assert!(below.iter().all(|f| f.origin.y >= key.origin.y + key.size.height), "{key:?} under {below:?}");
}
