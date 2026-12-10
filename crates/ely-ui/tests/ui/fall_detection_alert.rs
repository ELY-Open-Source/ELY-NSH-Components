//! 0930 FallDetectionAlert: generated from compose; renders and answers its checks.

use ely_medical::{fall_detection_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fall_detection_alert().place("Storgata 14, Oslo").time("09:41").on_call(move || said.set("call".into()))))
}

#[test]
fn fall_detection_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Storgata 14, Oslo").unwrap(), "missing {}; on screen: {:?}", "text:Storgata 14, Oslo", app.screen().texts());
    app.press("text:CALL 113 NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:call").unwrap(), "missing {}; on screen: {:?}", "text:said:call", app.screen().texts());
}
