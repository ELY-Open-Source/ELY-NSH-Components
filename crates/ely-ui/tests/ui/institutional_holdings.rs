//! 0429 InstitutionalHoldings: generated from compose; renders and answers its checks.

use ely_finance::{institutional_holdings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(institutional_holdings().holders(vec!["VANGUARD".into()]).shares(vec![8.4]).rows(vec![vec!["VANGUARD".into(), "1.3B".into(), "$246B".into(), "+0.8%".into()]])))
}

#[test]
fn institutional_holdings_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$246B").unwrap(), "missing {}; on screen: {:?}", "text:$246B", app.screen().texts());
}
