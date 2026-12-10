//! 0649 ShipmentTracker: generated from compose; renders and answers its checks.

use ely_commerce::{shipment_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipment_tracker().stage(2).carrier("POSTNORD").number("PN0042").eta("APR 14")))
}

#[test]
fn shipment_tracker_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PN0042").unwrap(), "missing {}; on screen: {:?}", "text:PN0042", app.screen().texts());
}
