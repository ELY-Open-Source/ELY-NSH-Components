//! 1694 ChargingCurve: generated from compose; renders and answers its checks.

use ely_car::{charging_curve};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charging_curve().power(vec![150.0, 120.0]).ticks(vec!["10%".into(), "50%".into()]).details(vec!["150 kW".into()]))))
}

#[test]
fn charging_curve_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/150 kW/").unwrap(), "missing {}; on screen: {:?}", "text:/150 kW/", app.screen().texts());
}
