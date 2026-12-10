//! 1550 LeakAlert: generated from compose; renders and answers its checks.

use ely_home::{leak_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(leak_alert().room("Laundry").checked(true).on_valve(move |v: &bool| said.set(format!("valve {v}").into())))))
}

#[test]
fn leak_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHUT VALVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:valve false").unwrap(), "missing {}; on screen: {:?}", "text:said:valve false", app.screen().texts());
}
