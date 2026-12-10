//! 0421 EarningsSurpriseChart: generated from compose; renders and answers its checks.

use ely_finance::{earnings_surprise_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(earnings_surprise_chart().quarters(vec!["Q1".into(), "Q2".into()]).estimates(vec![1.0, 1.1]).actuals(vec![1.2, 1.0])))
}

#[test]
fn earnings_surprise_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Earnings surprises").unwrap(), "missing {}; on screen: {:?}", "label:Earnings surprises", app.screen().texts());
}
