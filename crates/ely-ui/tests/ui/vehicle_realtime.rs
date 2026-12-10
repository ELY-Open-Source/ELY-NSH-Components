//! 1753 VehicleRealtime: generated from compose; renders and answers its checks.

use ely_travel::{vehicle_realtime};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vehicle_realtime().next("Mill Lane").progress(40.0))))
}

#[test]
fn vehicle_realtime_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/mill lane/i").unwrap(), "missing {}; on screen: {:?}", "text:/mill lane/i", app.screen().texts());
}
