//! 1030 Leaderboard: generated from compose; renders and answers its checks.

use ely_education::{leaderboard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(leaderboard().names(vec![vec!["Lina".into()], vec!["Omar".into()]]).points(vec![vec!["820".into()], vec!["3,100".into()]]).mine(vec!["#4 · 610".into(), "#9 · 2,050".into()])))
}

#[test]
fn leaderboard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LINA").unwrap(), "missing {}; on screen: {:?}", "text:LINA", app.screen().texts());
    app.press("text:MONTH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:OMAR").unwrap(), "missing {}; on screen: {:?}", "text:OMAR", app.screen().texts());
}
