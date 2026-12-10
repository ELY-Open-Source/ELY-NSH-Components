//! 1678 SunroofControl: generated from compose; renders and answers its checks.

use ely_car::{sunroof_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sunroof_control().shade(40.0).on_position(move |i: &u32| said.set(format!("roof {i}").into())))))
}

#[test]
fn sunroof_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TILT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:roof 1").unwrap(), "missing {}; on screen: {:?}", "text:said:roof 1", app.screen().texts());
}
