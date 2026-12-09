//! 0005 SplitButton: the main part presses; the chevron opens a menu whose items report their index.

use ely_base::split_button;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let last = signal(String::from("none"));
    view()
        .child(
            split_button()
                .label("save")
                .more("save options")
                .items(vec!["save as".into(), "export".into()])
                .on_press(move || last.set("press".into()))
                .on_select(move |i: &u32| last.set(format!("select {i}"))),
        )
        .child(text(move || format!("last:{}", last.get())))
}

#[test]
fn the_main_part_presses_and_the_menu_selects() {
    let (mut app, _) = start::<Probe>();
    app.press("SAVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("last:press"));
    app.press("label:save options").unwrap();
    assert!(app.settle());
    app.press("label:export").unwrap();
    assert!(app.settle());
    assert!(app.shows("last:select 1"), "{:?}", app.screen().texts());
}
