//! 2375 SmartMeterCard: generated from compose; renders and answers its checks.

use ely_energy::{smart_meter_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(smart_meter_card().meter("SM-0048211").reading("12840.6").connected(false))))
}

#[test]
fn smart_meter_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Telemetry link Offline/i").unwrap(), "missing {}; on screen: {:?}", "label:/Telemetry link Offline/i", app.screen().texts());
}
