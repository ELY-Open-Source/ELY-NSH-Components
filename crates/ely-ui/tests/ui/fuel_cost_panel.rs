//! 0772 FuelCostPanel: generated from compose; renders and answers its checks.

use ely_logistics::{fuel_cost_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fuel_cost_panel().vehicles(vec!["TRK 12".into()]).spend(vec![vec![100.0], vec![420.0], vec![1300.0]]).currency("EUR")))
}

#[test]
fn fuel_cost_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Total fuel spend 100.00 EUR").unwrap(), "missing {}; on screen: {:?}", "label:Total fuel spend 100.00 EUR", app.screen().texts());
    app.press("text:MONTH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:Total fuel spend 420.00 EUR").unwrap(), "missing {}; on screen: {:?}", "label:Total fuel spend 420.00 EUR", app.screen().texts());
}
