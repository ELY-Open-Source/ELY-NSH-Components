//! 0093 Thumbnail: a press reports; screen readers hear the chosen template once selected.

use ely_base::thumbnail;
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let selected = signal(false);
    view().child(thumbnail().label("take 01").duration("3:12").selected(selected).announce("selected: {label}").on_press(move || selected.set(true)))
}

#[test]
fn press_selects() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("3:12"), "{:?}", app.screen().texts());
    app.press("label:take 01").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:selected: take 01").unwrap());
}
