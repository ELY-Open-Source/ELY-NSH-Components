//! 0428 InsiderTradesTable: generated from compose; renders and answers its checks.

use ely_finance::{insider_trades_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    view().child(insider_trades_table().trades(vec![vec!["05-02".into(), "J. DOE".into(), "CFO".into(), "SELL".into(), "10,000".into(), "1.9M".into()]])).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn insider_trades_table_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:J. DOE").unwrap(), "missing {}; on screen: {:?}", "text:J. DOE", app.screen().texts());
}
