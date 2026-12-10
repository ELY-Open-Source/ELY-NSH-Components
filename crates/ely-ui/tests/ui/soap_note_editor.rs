//! 0859 SoapNoteEditor: generated from compose; renders and answers its checks.

use ely_medical::{soap_note_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(soap_note_editor().patient("LIE, INGRID")))
}

#[test]
fn soap_note_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SUBJECTIVE >> nth=1").unwrap(), "missing {}; on screen: {:?}", "text:SUBJECTIVE >> nth=1", app.screen().texts());
    app.press("text:PLAN >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:PLAN >> nth=1").unwrap(), "missing {}; on screen: {:?}", "text:PLAN >> nth=1", app.screen().texts());
}
