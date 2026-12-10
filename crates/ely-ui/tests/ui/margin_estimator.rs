//! 0393 MarginEstimator: generated from compose; renders and answers its checks.

use ely_finance::{margin_estimator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(margin_estimator().price(100.0).equity(100000.0).used(0.0)))
}

#[test]
fn margin_estimator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:2500.00").unwrap(), "missing {}; on screen: {:?}", "text:2500.00", app.screen().texts());
    assert!(app.screen().matches("label:Leverage ratio").unwrap(), "missing {}; on screen: {:?}", "label:Leverage ratio", app.screen().texts());
}
