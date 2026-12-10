//! 0894 MedicationCard: generated from compose; renders and answers its checks.

use ely_medical::{medication_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(medication_card().name("METFORMIN").strength("500 MG").how("With food").values(vec!["1 tab".into()]).on_skip(move || said.set("skip".into()))))
}

#[test]
fn medication_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:With food").unwrap(), "missing {}; on screen: {:?}", "text:With food", app.screen().texts());
    app.press("text:SKIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:skip").unwrap(), "missing {}; on screen: {:?}", "text:said:skip", app.screen().texts());
}
