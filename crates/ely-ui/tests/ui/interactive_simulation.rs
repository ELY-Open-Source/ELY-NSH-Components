//! 0946 InteractiveSimulation: generated from compose; renders and answers its checks.

use ely_education::{interactive_simulation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(interactive_simulation().angle(45.0).speed(20.0)))
}

#[test]
fn interactive_simulation_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:40.8 M").unwrap(), "missing {}; on screen: {:?}", "text:40.8 M", app.screen().texts());
}
