//! 0869 GrowthChart: generated from compose; renders and answers its checks.

use ely_medical::{growth_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(growth_chart().ages(vec!["0".into(), "6".into()]).curves(vec![vec![46.0, 63.0], vec![50.0, 67.0], vec![54.0, 71.0]]).child(vec![49.0, 66.0]).unit("cm").percentile(42.0)))
}

#[test]
fn growth_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Current percentile 42 th").unwrap(), "missing {}; on screen: {:?}", "label:Current percentile 42 th", app.screen().texts());
}
