//! 0425 PeerComparisonTable: generated from compose; renders and answers its checks.

use ely_finance::{peer_comparison_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(peer_comparison_table().peers(vec!["AAPL".into(), "MSFT".into()]).values(vec![vec!["29x".into(), "35x".into()]])))
}

#[test]
fn peer_comparison_table_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:MSFT").unwrap(), "missing {}; on screen: {:?}", "text:MSFT", app.screen().texts());
    assert!(app.screen().matches("text:35x").unwrap(), "missing {}; on screen: {:?}", "text:35x", app.screen().texts());
}
