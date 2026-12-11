//! 2639 IncidentReview: generated from compose; renders and answers its checks.

use ely_ai::{incident_review};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(incident_review().title("Wrong refunds").severity("SEV-2").events(vec!["Alert fired".into()]).times(vec!["09:12".into()]).actions(vec!["Add refund eval".into()]))))
}

#[test]
fn incident_review_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/SEV-2/i").unwrap(), "missing {}; on screen: {:?}", "text:/SEV-2/i", app.screen().texts());
    assert!(app.screen().matches("text:/Add refund eval/i").unwrap(), "missing {}; on screen: {:?}", "text:/Add refund eval/i", app.screen().texts());
}
