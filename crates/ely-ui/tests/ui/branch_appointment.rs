//! 0587 BranchAppointment: generated from compose; renders and answers its checks.

use ely_banking::{branch_appointment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(branch_appointment().branches(vec!["HARBOR".into()]).hours(vec!["09:00".into(), "17:00".into()])))
}

#[test]
fn branch_appointment_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Select a branch").unwrap(), "missing {}; on screen: {:?}", "text:Select a branch", app.screen().texts());
    assert!(app.screen().matches("text:APPOINTMENT TOPIC").unwrap(), "missing {}; on screen: {:?}", "text:APPOINTMENT TOPIC", app.screen().texts());
}
