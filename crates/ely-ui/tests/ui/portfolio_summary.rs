//! 0399 PortfolioSummary: generated from compose; renders and answers its checks.

use ely_finance::{portfolio_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(portfolio_summary().value("248,310.22").change("+1.4%").figures(vec!["12,400".into()])))
}

#[test]
fn portfolio_summary_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:248,310.22").unwrap(), "missing {}; on screen: {:?}", "text:248,310.22", app.screen().texts());
    assert!(app.screen().matches("text:12,400").unwrap(), "missing {}; on screen: {:?}", "text:12,400", app.screen().texts());
}
