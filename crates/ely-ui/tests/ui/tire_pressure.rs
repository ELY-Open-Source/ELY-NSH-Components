//! 1620 TirePressure: generated from compose; renders and answers its checks.

use ely_car::{tire_pressure};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tire_pressure().pressures(vec![2.4, 2.4, 1.8, 2.5]).low(2.0))))
}

#[test]
fn tire_pressure_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/1.8/").unwrap(), "missing {}; on screen: {:?}", "text:/1.8/", app.screen().texts());
}
