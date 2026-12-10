//! 0909 MedAdherenceChart: generated from compose; renders and answers its checks.

use ely_medical::{med_adherence_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(med_adherence_chart().weeks(vec!["W1".into()]).taken(vec![vec![1.0, 1.0, 0.5, 1.0, 1.0, 1.0, 0.0]]).streak(3)))
}

#[test]
fn med_adherence_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:W1").unwrap(), "missing {}; on screen: {:?}", "text:W1", app.screen().texts());
}
