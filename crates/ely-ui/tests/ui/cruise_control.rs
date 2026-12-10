//! 1624 CruiseControl: generated from compose; renders and answers its checks.

use ely_car::{cruise_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cruise_control().speed(110.0).on_gap(move |i: &u32| said.set(format!("gap {i}").into())))))
}

#[test]
fn cruise_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FAR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:gap 2").unwrap(), "missing {}; on screen: {:?}", "text:said:gap 2", app.screen().texts());
}
