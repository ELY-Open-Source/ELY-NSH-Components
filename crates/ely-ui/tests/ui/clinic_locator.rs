//! 0851 ClinicLocator: generated from compose; renders and answers its checks.

use ely_medical::{clinic_locator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(clinic_locator().clinics(vec!["Sentrum Clinic".into(), "Majorstuen Clinic".into()]).places(vec![vec![0.4, 0.2], vec![-1.2, 0.8]]).open(vec![0])))
}

#[test]
fn clinic_locator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SENTRUM CLINIC").unwrap(), "missing {}; on screen: {:?}", "text:SENTRUM CLINIC", app.screen().texts());
    app.press("text:ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:MAJORSTUEN CLINIC").unwrap(), "missing {}; on screen: {:?}", "text:MAJORSTUEN CLINIC", app.screen().texts());
}
