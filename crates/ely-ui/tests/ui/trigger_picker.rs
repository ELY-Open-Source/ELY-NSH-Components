//! 1578 TriggerPicker: generated from compose; renders and answers its checks.

use ely_home::{trigger_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trigger_picker().on_next(move || said.set("next".into())))))
}

#[test]
fn trigger_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONTINUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:next").unwrap(), "missing {}; on screen: {:?}", "text:said:next", app.screen().texts());
}
