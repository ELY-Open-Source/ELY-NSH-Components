//! 0451 LimitBreachLog: generated from compose; renders and answers its checks.

use ely_finance::{limit_breach_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(limit_breach_log().lines(vec!["WARN Gross limit at 91%".into()])))
}

#[test]
fn limit_breach_log_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Limit breach log").unwrap(), "missing {}; on screen: {:?}", "label:Limit breach log", app.screen().texts());
}
