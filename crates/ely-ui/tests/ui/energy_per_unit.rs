//! 2287 EnergyPerUnit: generated from compose; renders and answers its checks.

use ely_industry::{energy_per_unit};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(energy_per_unit().value("1.84 kWh").delta("-3.1%").trend(vec![1.9, 1.84]).lines(vec!["L-1".into()]).values(vec![vec![1.9], vec![1.84]]))))
}

#[test]
fn energy_per_unit_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1.84 kWh").unwrap(), "missing {}; on screen: {:?}", "text:1.84 kWh", app.screen().texts());
    assert!(app.screen().matches("text:/-3\\.1%/").unwrap(), "missing {}; on screen: {:?}", "text:/-3\\.1%/", app.screen().texts());
}
