//! 0439 ExposureLimitBar: generated from compose; renders and answers its checks.

use ely_finance::{exposure_limit_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exposure_limit_bar().limits(vec!["GROSS".into()]).usage(vec![0.9]).warning(0.8)))
}

#[test]
fn exposure_limit_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:GROSS").unwrap(), "missing {}; on screen: {:?}", "label:GROSS", app.screen().texts());
    assert!(app.screen().matches("label:GROSS Near limit").unwrap(), "missing {}; on screen: {:?}", "label:GROSS Near limit", app.screen().texts());
}
