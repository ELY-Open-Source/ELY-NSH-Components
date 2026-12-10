//! 0982 ScoreReport: generated from compose; renders and answers its checks.

use ely_education::{score_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(score_report().score(42.0).max(50.0).values(vec!["21/25".into(), "38 min".into(), "Top 10%".into()]).on_review(move || said.set("review".into()))))
}

#[test]
fn score_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:38 MIN").unwrap(), "missing {}; on screen: {:?}", "text:38 MIN", app.screen().texts());
    app.press("text:REVIEW ANSWERS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:review").unwrap(), "missing {}; on screen: {:?}", "text:said:review", app.screen().texts());
}
