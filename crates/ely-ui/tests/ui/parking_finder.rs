//! 1645 ParkingFinder: generated from compose; renders and answers its checks.

use ely_car::{parking_finder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parking_finder().on_filter(move |i: &u32| said.set(format!("filter {i}").into())))))
}

#[test]
fn parking_finder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EV CHARGING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:filter 2").unwrap(), "missing {}; on screen: {:?}", "text:said:filter 2", app.screen().texts());
}
