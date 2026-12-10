//! 0799 CostPerShipment: generated from compose; renders and answers its checks.

use ely_logistics::{cost_per_shipment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cost_per_shipment().months(vec!["OCT".into()]).parts(vec![vec![8.0], vec![2.0], vec![1.5], vec![0.5]]).average("12.00 EUR").change("-3.1%").currency("EUR")))
}

#[test]
fn cost_per_shipment_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:12.00 EUR").unwrap(), "missing {}; on screen: {:?}", "text:12.00 EUR", app.screen().texts());
}
