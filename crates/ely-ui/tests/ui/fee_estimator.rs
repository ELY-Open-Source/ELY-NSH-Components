//! 0394 FeeEstimator: generated from compose; renders and answers its checks.

use ely_finance::{fee_estimator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fee_estimator().rates(vec![vec![5.0, 1.0, 10.0]]).notional(10000.0)))
}

#[test]
fn fee_estimator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:16.00").unwrap(), "missing {}; on screen: {:?}", "text:16.00", app.screen().texts());
}
