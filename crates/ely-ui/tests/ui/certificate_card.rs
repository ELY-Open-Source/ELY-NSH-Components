//! 0948 CertificateCard: generated from compose; renders and answers its checks.

use ely_education::{certificate_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(certificate_card().school("Fjord Academy").name("Mia Holm").course("Data Basics").link("https://example.org/c/1").on_action(move |i: &u32| said.set(format!("key {i}").into()))))
}

#[test]
fn certificate_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:MIA HOLM").unwrap(), "missing {}; on screen: {:?}", "text:MIA HOLM", app.screen().texts());
    app.press("text:COPY LINK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 1").unwrap(), "missing {}; on screen: {:?}", "text:said:key 1", app.screen().texts());
}
