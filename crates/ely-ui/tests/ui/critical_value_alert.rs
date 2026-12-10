//! 0879 CriticalValueAlert: generated from compose; renders and answers its checks.

use ely_medical::{critical_value_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(critical_value_alert().open(true).test("Potassium").value(6.8).unit("mmol/L").reported("09:42").on_call(move || said.set("call".into()))))
}

#[test]
fn critical_value_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Result is outside critical limits. Acknowledge receipt or call the lab.").unwrap(), "missing {}; on screen: {:?}", "text:Result is outside critical limits. Acknowledge receipt or call the lab.", app.screen().texts());
    app.press("text:CALL LAB").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:call").unwrap(), "missing {}; on screen: {:?}", "text:said:call", app.screen().texts());
}
