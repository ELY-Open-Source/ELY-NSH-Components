//! 1771 RideCostMeter: generated from compose; renders and answers its checks.

use ely_travel::{ride_cost_meter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ride_cost_meter().minutes(10.0).unlock(1.0).per_minute(0.25).cap(12.0))))
}

#[test]
fn ride_cost_meter_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/0\\.25/").unwrap(), "missing {}; on screen: {:?}", "text:/0\\.25/", app.screen().texts());
}
