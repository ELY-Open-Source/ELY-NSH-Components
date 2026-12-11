//! 2384 DemandChargeAlert: generated from compose; renders and answers its checks.

use ely_energy::{demand_charge_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(demand_charge_alert().time("14:05").demand(92.0).peak(96.0).on_shed(move || said.set("shed".into())))))
}

#[test]
fn demand_charge_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHED LOAD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:shed").unwrap(), "missing {}; on screen: {:?}", "text:said:shed", app.screen().texts());
}
