//! 1710 VehicleOverview: generated from compose; renders and answers its checks.

use ely_car::{vehicle_overview};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vehicle_overview().name("Model E").figures(vec!["72%".into()]).updated("Updated 2 min ago"))))
}

#[test]
fn vehicle_overview_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/updated 2 min ago/i").unwrap(), "missing {}; on screen: {:?}", "text:/updated 2 min ago/i", app.screen().texts());
}
