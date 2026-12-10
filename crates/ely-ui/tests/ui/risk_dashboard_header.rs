//! 0437 RiskDashboardHeader: generated from compose; renders and answers its checks.

use ely_finance::{risk_dashboard_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(risk_dashboard_header().figures(vec!["$1.2M".into()]).level(2).breached(true)))
}

#[test]
fn risk_dashboard_header_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$1.2M").unwrap(), "missing {}; on screen: {:?}", "text:$1.2M", app.screen().texts());
    assert!(app.screen().matches("label:Limits Breached").unwrap(), "missing {}; on screen: {:?}", "label:Limits Breached", app.screen().texts());
}
