//! 1040 CohortCompare: generated from compose; renders and answers its checks.

use ely_education::{cohort_compare};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cohort_compare().cohorts(vec!["2025".into(), "2026".into()]).skills(vec!["Reading".into()]).scores(vec![vec![70.0], vec![64.0]])))
}

#[test]
fn cohort_compare_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:+6").unwrap(), "missing {}; on screen: {:?}", "text:+6", app.screen().texts());
}
