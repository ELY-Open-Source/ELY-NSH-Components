//! 1286 RecordArmButton: generated from compose; renders and answers its checks.

use ely_audio::{record_arm_button};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(record_arm_button().track("Vocal").input("In 1").on_arm(move |v: &bool| said.set(format!("arm {v}").into())))))
}

#[test]
fn record_arm_button_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Vocal/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:arm true").unwrap(), "missing {}; on screen: {:?}", "text:said:arm true", app.screen().texts());
}
