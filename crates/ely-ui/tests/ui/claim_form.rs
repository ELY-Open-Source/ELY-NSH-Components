//! 0804 ClaimForm: generated from compose; renders and answers its checks.

use ely_logistics::{claim_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(claim_form().on_file(move |v: &Vec<String>| said.set(format!("file {}", v[1]).into()))))
}

#[test]
fn claim_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DAMAGED").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT CLAIM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/said:file /").unwrap(), "missing {}; on screen: {:?}", "text:/said:file /", app.screen().texts());
}
