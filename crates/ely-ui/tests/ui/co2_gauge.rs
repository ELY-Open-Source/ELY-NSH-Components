//! 1566 Co2Gauge: generated from compose; renders and answers its checks.

use ely_home::{co2_gauge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(co2_gauge().room("Office").ppm(1240.0))))
}

#[test]
fn co2_gauge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Ventilation/i").unwrap(), "missing {}; on screen: {:?}", "label:/Ventilation/i", app.screen().texts());
}
