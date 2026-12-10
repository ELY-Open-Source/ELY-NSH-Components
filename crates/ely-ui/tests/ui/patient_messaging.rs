//! 0834 PatientMessaging: generated from compose; renders and answers its checks.

use ely_medical::{patient_messaging};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(patient_messaging().team("Dr. Lund").authors(vec!["Dr. Lund".into()]).messages(vec!["Your results look good.".into()]).times(vec!["09:12".into()]).me("Ingrid")))
}

#[test]
fn patient_messaging_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Your results look good.").unwrap(), "missing {}; on screen: {:?}", "text:Your results look good.", app.screen().texts());
    assert!(app.screen().matches("text:Typical clinic reply within one working day.").unwrap(), "missing {}; on screen: {:?}", "text:Typical clinic reply within one working day.", app.screen().texts());
}
