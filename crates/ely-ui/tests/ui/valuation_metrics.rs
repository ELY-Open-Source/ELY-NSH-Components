//! 0424 ValuationMetrics: generated from compose; renders and answers its checks.

use ely_finance::{valuation_metrics};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(valuation_metrics().company(vec![0.5; 6]).sector(vec![0.4; 6]).figures(vec!["29.4x".into()])))
}

#[test]
fn valuation_metrics_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:29.4x").unwrap(), "missing {}; on screen: {:?}", "text:29.4x", app.screen().texts());
}
