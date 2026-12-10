//! 0810 CarbonFootprintCard: generated from compose; renders and answers its checks.

use ely_logistics::{carbon_footprint_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(carbon_footprint_card().total(412.6).modes(vec![300.0, 40.0, 60.0, 12.6]).per_shipment("8.4 KG").change("-2.0%")))
}

#[test]
fn carbon_footprint_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Total CO2e 412.6 t").unwrap(), "missing {}; on screen: {:?}", "label:Total CO2e 412.6 t", app.screen().texts());
    assert!(app.screen().matches("text:8.4 KG").unwrap(), "missing {}; on screen: {:?}", "text:8.4 KG", app.screen().texts());
}
