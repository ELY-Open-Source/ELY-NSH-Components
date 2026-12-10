//! 1574 CostEstimate: generated from compose; renders and answers its checks.

use ely_home::{cost_estimate};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cost_estimate().value("£142").delta("+8%"))))
}

#[test]
fn cost_estimate_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/£142/").unwrap(), "missing {}; on screen: {:?}", "text:/£142/", app.screen().texts());
}
