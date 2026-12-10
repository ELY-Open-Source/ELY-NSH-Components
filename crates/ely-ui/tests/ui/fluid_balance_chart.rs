//! 0867 FluidBalanceChart: generated from compose; renders and answers its checks.

use ely_medical::{fluid_balance_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fluid_balance_chart().hours(vec!["08".into(), "09".into()]).intake(vec![200.0, 150.0]).output(vec![100.0, 50.0])))
}

#[test]
fn fluid_balance_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Intake 350 mL").unwrap(), "missing {}; on screen: {:?}", "label:Intake 350 mL", app.screen().texts());
}
