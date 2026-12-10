//! 1026 MasteryHeatmap: generated from compose; renders and answers its checks.

use ely_education::{mastery_heatmap};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mastery_heatmap().students(vec!["Omar".into(), "Lina".into()]).skills(vec!["Ratios".into(), "Area".into()]).mastery(vec![vec![80.0, 40.0], vec![90.0, 50.0]])))
}

#[test]
fn mastery_heatmap_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:RECOMMENDED FOCUS").unwrap(), "missing {}; on screen: {:?}", "text:RECOMMENDED FOCUS", app.screen().texts());
}
