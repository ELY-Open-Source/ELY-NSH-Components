//! 0839 SlotPicker: generated from compose; renders and answers its checks.

use ely_medical::{SlotPickerEvent, slot_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(slot_picker().day("2026-12-09").slots(vec!["09:30".into(), "10:15".into()]).on_hold(move |e: &SlotPickerEvent| { if let SlotPickerEvent::Hold(d, t) = e { said.set(format!("hold {d} {t}").into()) } })))
}

#[test]
fn slot_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:10:15").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:HOLD SLOT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:hold 2026-12-09 10:15").unwrap(), "missing {}; on screen: {:?}", "text:said:hold 2026-12-09 10:15", app.screen().texts());
}
