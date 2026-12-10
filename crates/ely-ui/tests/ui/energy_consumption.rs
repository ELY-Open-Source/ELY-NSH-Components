//! 1633 EnergyConsumption: generated from compose; renders and answers its checks.

use ely_car::{energy_consumption};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(energy_consumption().values(vec![15.0, 18.0]).ticks(vec!["0".into(), "5".into()]))))
}

#[test]
fn energy_consumption_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:AVERAGE").unwrap(), "missing {}; on screen: {:?}", "text:AVERAGE", app.screen().texts());
}
