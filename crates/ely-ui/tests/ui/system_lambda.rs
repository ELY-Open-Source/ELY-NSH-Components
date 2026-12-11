//! 2316 SystemLambda: generated from compose; renders and answers its checks.

use ely_energy::{system_lambda};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(system_lambda().price("42.80").marginal("Gas CC 4"))))
}

#[test]
fn system_lambda_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Gas CC 4/").unwrap(), "missing {}; on screen: {:?}", "text:/Gas CC 4/", app.screen().texts());
}
