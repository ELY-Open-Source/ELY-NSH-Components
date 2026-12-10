//! 0563 DebtSummaryCard: generated from compose; renders and answers its checks.

use ely_banking::{debt_summary_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(debt_summary_card().total("$41,200").figures(vec!["$1,180".into()])))
}

#[test]
fn debt_summary_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$41,200").unwrap(), "missing {}; on screen: {:?}", "text:$41,200", app.screen().texts());
    assert!(app.screen().matches("text:$1,180").unwrap(), "missing {}; on screen: {:?}", "text:$1,180", app.screen().texts());
}
