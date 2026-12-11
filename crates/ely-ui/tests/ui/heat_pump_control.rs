//! 2383 HeatPumpControl: generated from compose; renders and answers its checks.

use ely_energy::{heat_pump_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(heat_pump_control().setpoint(21.0).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn heat_pump_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Off").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mode 3").unwrap(), "missing {}; on screen: {:?}", "text:said:mode 3", app.screen().texts());
}
