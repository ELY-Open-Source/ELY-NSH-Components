//! 0707 LiveShipmentMap: generated from compose; renders and answers its checks.

use ely_logistics::{live_shipment_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(live_shipment_map().route(vec![vec![0.0, 0.0], vec![4.0, 3.0]]).at(1).speed(72.0).eta("14:20")))
}

#[test]
fn live_shipment_map_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:14:20").unwrap(), "missing {}; on screen: {:?}", "text:14:20", app.screen().texts());
}
