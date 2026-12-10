//! 1705 TripPlannerEnergy: generated from compose; renders and answers its checks.

use ely_car::{trip_planner_energy};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trip_planner_energy().legs(vec!["Bristol to Exeter".into()]).ends(vec!["Arrive at 41%".into()]))))
}

#[test]
fn trip_planner_energy_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/bristol to exeter/i").unwrap(), "missing {}; on screen: {:?}", "text:/bristol to exeter/i", app.screen().texts());
}
