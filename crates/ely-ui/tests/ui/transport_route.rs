//! 1024 TransportRoute: generated from compose; renders and answers its checks.

use ely_education::{transport_route};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transport_route().bus("12").stops(vec!["Depot".into(), "Elm St".into()]).times(vec!["07:10".into(), "07:22".into()]).current(0).on_alert(move |b: &bool| said.set(format!("alert {b}").into()))))
}

#[test]
fn transport_route_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ELM ST").unwrap(), "missing {}; on screen: {:?}", "text:ELM ST", app.screen().texts());
    app.press("label:Delay alerts").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:alert true").unwrap(), "missing {}; on screen: {:?}", "text:said:alert true", app.screen().texts());
}
