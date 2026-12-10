//! 1836 EmergencyInfo: generated from compose; renders and answers its checks.

use ely_travel::{emergency_info};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(emergency_info().numbers(vec!["112".into(), "112".into(), "112".into()]).on_call(move |i: &u32| said.set(format!("call {i}").into())))))
}

#[test]
fn emergency_info_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Ambulance 112$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:call 1").unwrap(), "missing {}; on screen: {:?}", "text:said:call 1", app.screen().texts());
}
