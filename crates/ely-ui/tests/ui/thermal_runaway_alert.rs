//! 2345 ThermalRunawayAlert: generated from compose; renders and answers its checks.

use ely_energy::{thermal_runaway_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(thermal_runaway_alert().rack("Rack 4").breached(true).details(vec!["71.2 °C".into()]))))
}

#[test]
fn thermal_runaway_alert_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Rack 4/").unwrap(), "missing {}; on screen: {:?}", "text:/Rack 4/", app.screen().texts());
    assert!(app.screen().matches("text:71.2 °C").unwrap(), "missing {}; on screen: {:?}", "text:71.2 °C", app.screen().texts());
    assert!(app.screen().matches("label:/Thermal threshold Breached/i").unwrap(), "missing {}; on screen: {:?}", "label:/Thermal threshold Breached/i", app.screen().texts());
}
