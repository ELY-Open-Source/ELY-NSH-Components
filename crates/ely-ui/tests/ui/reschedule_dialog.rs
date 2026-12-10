//! 0848 RescheduleDialog: generated from compose; renders and answers its checks.

use ely_medical::{reschedule_dialog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reschedule_dialog().open(true).current("TUE 14:30").date("2026-12-09").on_move(move |a: &String| said.set(format!("move {a}").into()))))
}

#[test]
fn reschedule_dialog_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MOVE VISIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:move 2026-12-09T09:00").unwrap(), "missing {}; on screen: {:?}", "text:said:move 2026-12-09T09:00", app.screen().texts());
}
