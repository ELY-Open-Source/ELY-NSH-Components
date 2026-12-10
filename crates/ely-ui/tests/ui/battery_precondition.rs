//! 1702 BatteryPrecondition: generated from compose; renders and answers its checks.

use ely_car::{battery_precondition};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(battery_precondition().celsius(18.0).ready(40.0).until(1.0))))
}

#[test]
fn battery_precondition_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:READY").unwrap(), "missing {}; on screen: {:?}", "text:READY", app.screen().texts());
}
