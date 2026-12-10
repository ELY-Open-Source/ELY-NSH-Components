//! 1558 EnergyFlow: generated from compose; renders and answers its checks.

use ely_home::{energy_flow};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(energy_flow().links(vec![vec![0.0, 3.0, 2.4]]).values(vec!["0.0 kW".into(), "1.2 kW".into()]))))
}

#[test]
fn energy_flow_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/1.2 kW/i").unwrap(), "missing {}; on screen: {:?}", "text:/1.2 kW/i", app.screen().texts());
}
