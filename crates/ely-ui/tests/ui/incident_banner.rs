//! 1151 IncidentBanner: generated from compose; renders and answers its checks.

use ely_saas::{incident_banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(incident_banner().message("Logins are slow").since(0.0).on_dismiss(move || said.set("hide".into()))))
}

#[test]
fn incident_banner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Logins are slow").unwrap(), "missing {}; on screen: {:?}", "text:Logins are slow", app.screen().texts());
    app.press("label:Dismiss banner").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:Logins are slow").unwrap(), "still shows {}; on screen: {:?}", "text:Logins are slow", app.screen().texts());
    assert!(app.screen().matches("text:said:hide").unwrap(), "missing {}; on screen: {:?}", "text:said:hide", app.screen().texts());
}
