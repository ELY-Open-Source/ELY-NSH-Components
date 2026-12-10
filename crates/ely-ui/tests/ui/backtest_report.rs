//! 0431 BacktestReport: generated from compose; renders and answers its checks.

use ely_finance::{backtest_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    view().child(backtest_report().stats(vec!["14.2%".into(), "1.31".into()])).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn backtest_report_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:14.2%").unwrap(), "missing {}; on screen: {:?}", "text:14.2%", app.screen().texts());
    assert!(app.screen().matches("label:Monthly returns").unwrap(), "missing {}; on screen: {:?}", "label:Monthly returns", app.screen().texts());
}
