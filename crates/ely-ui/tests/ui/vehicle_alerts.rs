//! 1728 VehicleAlerts: generated from compose; renders and answers its checks.

use ely_car::{vehicle_alerts};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vehicle_alerts().variant(ely_car::VehicleAlertsVariant::Inline).items(vec![vec!["Tyre low".into(), "Rear left".into(), "08:10".into()]]))))
}

#[test]
fn vehicle_alerts_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/tyre low/i").unwrap(), "missing {}; on screen: {:?}", "text:/tyre low/i", app.screen().texts());
}
