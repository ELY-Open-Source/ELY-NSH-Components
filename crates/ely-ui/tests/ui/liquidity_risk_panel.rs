//! 0453 LiquidityRiskPanel: generated from compose; renders and answers its checks.

use ely_finance::{liquidity_risk_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(liquidity_risk_panel().buckets(vec!["<1D".into()]).values(vec![64.0])))
}

#[test]
fn liquidity_risk_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:1-day liquid").unwrap(), "missing {}; on screen: {:?}", "label:1-day liquid", app.screen().texts());
}
