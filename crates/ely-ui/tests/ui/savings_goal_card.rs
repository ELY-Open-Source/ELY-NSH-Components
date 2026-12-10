//! 0483 SavingsGoalCard: generated from compose; renders and answers its checks.

use ely_banking::{savings_goal_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(savings_goal_card().goal("TRIP").saved(250.0).target(1000.0).on_add(move || said.set("add".into()))))
}

#[test]
fn savings_goal_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:TRIP").unwrap(), "missing {}; on screen: {:?}", "text:TRIP", app.screen().texts());
    app.press("text:ADD FUNDS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add").unwrap(), "missing {}; on screen: {:?}", "text:said:add", app.screen().texts());
}
