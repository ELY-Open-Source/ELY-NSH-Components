//! 0832 EmergencyContactCard: generated from compose; renders and answers its checks.

use ely_medical::{emergency_contact_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(emergency_contact_card().name("Ola Lie").relation("Husband").phone("+47 912 34 567").on_edit(move || said.set("edit".into()))))
}

#[test]
fn emergency_contact_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EDIT CONTACT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:edit").unwrap(), "missing {}; on screen: {:?}", "text:said:edit", app.screen().texts());
}
