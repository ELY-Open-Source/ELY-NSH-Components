//! 0866 ShiftHandoff: generated from compose; renders and answers its checks.

use ely_medical::{ShiftHandoffEvent, shift_handoff};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shift_handoff().patients(vec!["4A-01".into(), "4A-02".into()]).on_handoff(move |e: &ShiftHandoffEvent| { let ShiftHandoffEvent::Handoff(p, _) = e; said.set(format!("handoff {p}").into()) })))
}

#[test]
fn shift_handoff_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:4A-02").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:COMPLETE HANDOFF").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:handoff 1").unwrap(), "missing {}; on screen: {:?}", "text:said:handoff 1", app.screen().texts());
}
