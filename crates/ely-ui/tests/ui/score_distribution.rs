//! 1036 ScoreDistribution: generated from compose; renders and answers its checks.

use ely_education::{score_distribution};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(score_distribution().classes(vec!["7A".into()]).scores(vec![vec![60.0, 70.0, 80.0]])))
}

#[test]
fn score_distribution_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:70.0").unwrap(), "missing {}; on screen: {:?}", "text:70.0", app.screen().texts());
    assert!(app.screen().matches("text:8.2").unwrap(), "missing {}; on screen: {:?}", "text:8.2", app.screen().texts());
}
