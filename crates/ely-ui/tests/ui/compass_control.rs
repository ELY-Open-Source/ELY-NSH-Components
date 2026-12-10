//! 1808 CompassControl: generated from compose; renders and answers its checks.

use ely_travel::{compass_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(compass_control().heading(90.0).on_north(move || said.set("north".into())))))
}

#[test]
fn compass_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FACE NORTH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:north").unwrap(), "missing {}; on screen: {:?}", "text:said:north", app.screen().texts());
}
