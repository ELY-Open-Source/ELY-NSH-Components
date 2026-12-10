//! 0493 ExportTransactions: generated from compose; renders and answers its checks.

use ely_banking::{export_transactions};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(export_transactions()))
}

#[test]
fn export_transactions_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Select a date range and export format.").unwrap(), "missing {}; on screen: {:?}", "text:Select a date range and export format.", app.screen().texts());
}
