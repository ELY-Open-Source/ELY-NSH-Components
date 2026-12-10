//! 1761 ServiceAlert: generated from compose; renders and answers its checks.

use ely_travel::{service_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_alert().title("Signal fault").on_detours(move || said.set("detours".into())))))
}

#[test]
fn service_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:VIEW DETOURS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:detours").unwrap(), "missing {}; on screen: {:?}", "text:said:detours", app.screen().texts());
}
