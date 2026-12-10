//! 0427 FilingsList: generated from compose; renders and answers its checks.

use ely_finance::{filings_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(filings_list().filings(vec!["10-K ANNUAL REPORT".into()]).sizes(vec![2.0e6]).dates(vec!["2025-11-01".into()])))
}

#[test]
fn filings_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:10-K ANNUAL REPORT").unwrap(), "missing {}; on screen: {:?}", "text:10-K ANNUAL REPORT", app.screen().texts());
}
