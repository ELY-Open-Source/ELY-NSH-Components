//! 0464 BeneficiaryForm: generated from compose; renders and answers its checks.

use ely_finance::{beneficiary_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(beneficiary_form().left(40.0)))
}

#[test]
fn beneficiary_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Full legal name").unwrap(), "missing {}; on screen: {:?}", "label:Full legal name", app.screen().texts());
}
