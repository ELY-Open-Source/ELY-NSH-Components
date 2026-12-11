//! 2343 ChargeDischargePlan: generated from compose; renders and answers its checks.

use ely_energy::{charge_discharge_plan};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charge_discharge_plan().hours(vec!["02:00".into()]).power(vec![-1200.0]))))
}

#[test]
fn charge_discharge_plan_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-1200").unwrap(), "missing {}; on screen: {:?}", "text:-1200", app.screen().texts());
}
