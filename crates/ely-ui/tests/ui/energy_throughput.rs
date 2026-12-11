//! 2350 EnergyThroughput: generated from compose; renders and answers its checks.

use ely_energy::{energy_throughput};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(energy_throughput().totals(vec!["412 MWh".into()]))))
}

#[test]
fn energy_throughput_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^412 MWh$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^412 MWh$/i", app.screen().texts());
}
