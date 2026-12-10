//! 0758 InventoryValuation: generated from compose; renders and answers its checks.

use ely_logistics::{inventory_valuation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(inventory_valuation().categories(vec!["LIGHTING".into(), "RUGS".into()]).values(vec![vec![100.0, 110.0, 105.0], vec![50.0, 40.0, 60.0]]).currency("EUR")))
}

#[test]
fn inventory_valuation_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Total inventory value 150.00 EUR").unwrap(), "missing {}; on screen: {:?}", "label:Total inventory value 150.00 EUR", app.screen().texts());
    app.press("text:STANDARD COST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:Total inventory value 165.00 EUR").unwrap(), "missing {}; on screen: {:?}", "label:Total inventory value 165.00 EUR", app.screen().texts());
}
