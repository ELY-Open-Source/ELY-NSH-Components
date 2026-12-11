//! 2622 CostDashboard: generated from compose; renders and answers its checks.

use ely_ai::{cost_dashboard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cost_dashboard().spend("$4,210").delta("+12%").trend(vec![120.0, 140.0]).models(vec!["Atlas".into()]).costs(vec![3100.0]))))
}

#[test]
fn cost_dashboard_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$4,210").unwrap(), "missing {}; on screen: {:?}", "text:$4,210", app.screen().texts());
}
