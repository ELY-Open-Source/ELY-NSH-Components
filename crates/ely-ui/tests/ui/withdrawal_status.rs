//! 0459 WithdrawalStatus: generated from compose; renders and answers its checks.

use ely_finance::{withdrawal_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    view().child(withdrawal_status().terms(vec!["$2,000".into()])).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn withdrawal_status_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$2,000").unwrap(), "missing {}; on screen: {:?}", "text:$2,000", app.screen().texts());
}
