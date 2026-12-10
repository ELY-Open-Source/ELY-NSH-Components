//! 0913 StepRing: generated from compose; renders and answers its checks.

use ely_medical::{step_ring};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(step_ring().steps(5000).goal(10000).values(vec!["3.6 KM".into()])))
}

#[test]
fn step_ring_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:3.6 KM").unwrap(), "missing {}; on screen: {:?}", "text:3.6 KM", app.screen().texts());
}
