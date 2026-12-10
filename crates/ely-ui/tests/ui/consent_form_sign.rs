//! 0833 ConsentFormSign: generated from compose; renders and answers its checks.

use ely_medical::{consent_form_sign};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(consent_form_sign().title("COLONOSCOPY").terms(vec!["The procedure takes about 30 minutes.".into()])))
}

#[test]
fn consent_form_sign_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:The procedure takes about 30 minutes.").unwrap(), "missing {}; on screen: {:?}", "text:The procedure takes about 30 minutes.", app.screen().texts());
}
