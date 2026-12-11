//! 2338 CellVoltageMap: generated from compose; renders and answers its checks.

use ely_energy::{cell_voltage_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cell_voltage_map().modules(vec!["M1".into()]).cells(vec!["1".into(), "2".into()]).volts(vec![vec![3.312, 3.296]]))))
}

#[test]
fn cell_voltage_map_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:3.312").unwrap(), "missing {}; on screen: {:?}", "text:3.312", app.screen().texts());
    assert!(app.screen().matches("text:3.296").unwrap(), "missing {}; on screen: {:?}", "text:3.296", app.screen().texts());
    assert!(app.screen().matches("text:16").unwrap(), "missing {}; on screen: {:?}", "text:16", app.screen().texts());
}
