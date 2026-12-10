//! 1811 PlaceDetailSheet: generated from compose; renders and answers its checks.

use ely_travel::{place_detail_sheet};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(place_detail_sheet().open(true).name("Fábrica Coffee").on_action(move |i: &u32| said.set(format!("key {i}").into())))))
}

#[test]
fn place_detail_sheet_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 2").unwrap(), "missing {}; on screen: {:?}", "text:said:key 2", app.screen().texts());
}
