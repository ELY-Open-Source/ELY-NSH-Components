//! 1033 CompletionFunnel: generated from compose; renders and answers its checks.

use ely_education::{completion_funnel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(completion_funnel().stages(vec!["Enrolled".into(), "Finished".into()]).counts(vec![400.0, 100.0])))
}

#[test]
fn completion_funnel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ENROLLED").unwrap(), "missing {}; on screen: {:?}", "text:ENROLLED", app.screen().texts());
}
