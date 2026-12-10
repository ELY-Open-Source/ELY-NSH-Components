//! 0417 GoalProgressCard: generated from compose; renders and answers its checks.

use ely_finance::{goal_progress_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(goal_progress_card().goal("HOUSE").saved(25.0).target(100.0).on_contribute(move || said.set("give".into()))))
}

#[test]
fn goal_progress_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HOUSE").unwrap(), "missing {}; on screen: {:?}", "text:HOUSE", app.screen().texts());
    app.press("text:CONTRIBUTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:give").unwrap(), "missing {}; on screen: {:?}", "text:said:give", app.screen().texts());
}
