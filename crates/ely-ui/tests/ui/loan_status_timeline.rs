//! 0561 LoanStatusTimeline: generated from compose; renders and answers its checks.

use ely_banking::{loan_status_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(loan_status_timeline().value(2).officer("MAYA ROSS").times(vec!["APR 1".into()]))))
}

#[test]
fn loan_status_timeline_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:APR 1").unwrap(), "missing {}; on screen: {:?}", "text:APR 1", app.screen().texts());
    assert!(app.screen().matches("text:MAYA ROSS").unwrap(), "missing {}; on screen: {:?}", "text:MAYA ROSS", app.screen().texts());
}
