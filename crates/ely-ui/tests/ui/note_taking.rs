//! 0939 NoteTaking: generated from compose; renders and answers its checks.

use ely_education::{note_taking};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(note_taking().lesson("Pivot tables").value("Rows become groups.").on_save(move |v: &String| said.set(format!("save {v}").into()))))
}

#[test]
fn note_taking_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE NOTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save Rows become groups.").unwrap(), "missing {}; on screen: {:?}", "text:said:save Rows become groups.", app.screen().texts());
}
