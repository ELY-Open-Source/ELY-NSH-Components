//! 0895 DoseSchedule: generated from compose; renders and answers its checks.

use ely_medical::{dose_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dose_schedule().medicines(vec!["Metformin".into()]).doses(vec![vec![1.0, 0.0, 1.0, 0.0]])))
}

#[test]
fn dose_schedule_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:METFORMIN").unwrap(), "missing {}; on screen: {:?}", "text:METFORMIN", app.screen().texts());
}
