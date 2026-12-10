//! 0773 HosCompliance: generated from compose; renders and answers its checks.

use ely_logistics::{hos_compliance};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(hos_compliance().driver("ANA LUND").left(vec![3.5, 6.0, 41.0]).limits(vec![9.0, 13.0, 56.0]).violation("DAILY DRIVING LIMIT")))
}

#[test]
fn hos_compliance_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:DAILY DRIVING LIMIT").unwrap(), "missing {}; on screen: {:?}", "text:DAILY DRIVING LIMIT", app.screen().texts());
}
