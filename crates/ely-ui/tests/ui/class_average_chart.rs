//! 1035 ClassAverageChart: generated from compose; renders and answers its checks.

use ely_education::{class_average_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(class_average_chart().classes(vec!["7A".into(), "7B".into()]).assessments(vec!["Q1".into(), "Q2".into()]).averages(vec![vec![70.0, 74.0], vec![66.0, 71.0]]).target(72.0)))
}

#[test]
fn class_average_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:7B").unwrap(), "missing {}; on screen: {:?}", "text:7B", app.screen().texts());
}
