//! 0828 HealthGoalCard: generated from compose; renders and answers its checks.

use ely_medical::{health_goal_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(health_goal_card().goal("Walk").value(6000.0).target(8000.0).unit("steps").streak(4).on_log(move || said.set("log".into()))))
}

#[test]
fn health_goal_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LOG PROGRESS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:log").unwrap(), "missing {}; on screen: {:?}", "text:said:log", app.screen().texts());
}
