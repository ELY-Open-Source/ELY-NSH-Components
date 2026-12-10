//! 0430 StockScreener: generated from compose; renders and answers its checks.

use ely_finance::{stock_screener};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_screener().results(vec![vec!["NVDA".into(), "NVIDIA".into(), "912".into(), "2.2T".into(), "68".into()]])))
}

#[test]
fn stock_screener_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NVIDIA").unwrap(), "missing {}; on screen: {:?}", "text:NVIDIA", app.screen().texts());
}
