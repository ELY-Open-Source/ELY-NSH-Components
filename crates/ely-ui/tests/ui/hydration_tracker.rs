//! 0920 HydrationTracker: generated from compose; renders and answers its checks.

use ely_medical::{hydration_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(hydration_tracker().drunk(500.0).goal(2000.0).sizes(vec![250.0])))
}

#[test]
fn hydration_tracker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Intake today 500 mL").unwrap(), "missing {}; on screen: {:?}", "label:Intake today 500 mL", app.screen().texts());
    app.press("text:/250/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:Intake today 750 mL").unwrap(), "missing {}; on screen: {:?}", "label:Intake today 750 mL", app.screen().texts());
}
