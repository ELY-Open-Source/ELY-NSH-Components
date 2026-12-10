//! 1104 CurrentPlanCard: generated from compose; renders and answers its checks.

use ely_saas::{current_plan_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(current_plan_card().plan("Team").price("USD 120 / mo").renews("1 Jan").items(vec!["Seats".into()]).values(vec!["8 / 10".into()]).on_cancel(move || said.set("cancel".into()))))
}

#[test]
fn current_plan_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:8 / 10").unwrap(), "missing {}; on screen: {:?}", "text:8 / 10", app.screen().texts());
    app.press("text:CANCEL PLAN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:cancel").unwrap(), "missing {}; on screen: {:?}", "text:said:cancel", app.screen().texts());
}
