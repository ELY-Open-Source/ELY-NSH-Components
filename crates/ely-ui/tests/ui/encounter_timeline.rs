//! 0856 EncounterTimeline: generated from compose; renders and answers its checks.

use ely_medical::{encounter_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(encounter_timeline().events(vec!["ED visit".into(), "Admission".into()]).times(vec!["MAR 1".into(), "MAR 2".into()]).kinds(vec![0, 1])))
}

#[test]
fn encounter_timeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ADMISSION").unwrap(), "missing {}; on screen: {:?}", "text:ADMISSION", app.screen().texts());
    app.press("text:VISITS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:ADMISSION").unwrap(), "still shows {}; on screen: {:?}", "text:ADMISSION", app.screen().texts());
}
