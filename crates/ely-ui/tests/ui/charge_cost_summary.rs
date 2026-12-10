//! 1700 ChargeCostSummary: generated from compose; renders and answers its checks.

use ely_car::{charge_cost_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charge_cost_summary().total("£84").delta("-12%").costs(vec![30.0, 20.0, 34.0]))))
}

#[test]
fn charge_cost_summary_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/£84/").unwrap(), "missing {}; on screen: {:?}", "text:/£84/", app.screen().texts());
}
