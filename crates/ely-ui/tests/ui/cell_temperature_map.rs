//! 2339 CellTemperatureMap: generated from compose; renders and answers its checks.

use ely_energy::{cell_temperature_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cell_temperature_map().modules(vec!["M1".into()]).sensors(vec!["T1".into()]).temperatures(vec![vec![47.5]]).limit(45.0))))
}

#[test]
fn cell_temperature_map_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Over-temperature Limit exceeded/i").unwrap(), "missing {}; on screen: {:?}", "label:/Over-temperature Limit exceeded/i", app.screen().texts());
}
