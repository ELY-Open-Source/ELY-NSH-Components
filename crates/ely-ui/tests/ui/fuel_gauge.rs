//! 1619 FuelGauge: generated from compose; renders and answers its checks.

use ely_car::{fuel_gauge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fuel_gauge().fuel(0.1).range(64.0))))
}

#[test]
fn fuel_gauge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Reserve/i").unwrap(), "missing {}; on screen: {:?}", "label:/Reserve/i", app.screen().texts());
}
