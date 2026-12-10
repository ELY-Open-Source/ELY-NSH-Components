//! 0398 DcaPlanForm: generated from compose; renders and answers its checks.

use ely_finance::{dca_plan_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dca_plan_form().symbol("VOO").amount(100.0).on_submit(move |e: &ely_finance::DcaPlanFormEvent| { let ely_finance::DcaPlanFormEvent::Submit(a, f, _) = e; said.set(format!("plan {a} {f}").into()) })))
}

#[test]
fn dca_plan_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE PLAN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:plan 100 2").unwrap(), "missing {}; on screen: {:?}", "text:said:plan 100 2", app.screen().texts());
}
