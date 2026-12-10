//! 0850 VisitReminder: generated from compose; renders and answers its checks.

use ely_medical::{visit_reminder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(visit_reminder().visit("Dr. Lund · Tue 14:30").bring("Bring your insurance card.").time("NOW").on_action(move |i: &u32| said.set(format!("action {i}").into()))))
}

#[test]
fn visit_reminder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Bring your insurance card.").unwrap(), "missing {}; on screen: {:?}", "text:Bring your insurance card.", app.screen().texts());
    app.press("text:CONFIRM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:action 0").unwrap(), "missing {}; on screen: {:?}", "text:said:action 0", app.screen().texts());
}
