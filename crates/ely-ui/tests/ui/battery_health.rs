//! 1701 BatteryHealth: generated from compose; renders and answers its checks.

use ely_car::{battery_health};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(battery_health().health(94.0).details(vec!["312".into()]))))
}

#[test]
fn battery_health_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/312/").unwrap(), "missing {}; on screen: {:?}", "text:/312/", app.screen().texts());
}
