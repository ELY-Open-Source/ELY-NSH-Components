//! 1548 DoorWindowSensor: generated from compose; renders and answers its checks.

use ely_home::{door_window_sensor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(door_window_sensor().name("Patio door").open(true).battery(0.6))))
}

#[test]
fn door_window_sensor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/patio door/i").unwrap(), "missing {}; on screen: {:?}", "label:/patio door/i", app.screen().texts());
}
