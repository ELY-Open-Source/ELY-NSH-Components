//! 0198 Overlay: it covers the region while open; its cancel key reports.

use ely_base::{overlay};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(String::new());
    view().child(overlay().open(true).message("calibrating").detail("keep cables in").dismiss("stop").on_dismiss(move || said.set("dismiss".into())).child(text("region"))).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn it_works() {
    let (mut app, _) = start::<Probe>();
    assert!(app.shows("CALIBRATING") && app.shows("region"), "{:?}", app.screen().texts());
    app.press("STOP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("said:dismiss"), "{:?}", app.screen().texts());
}
