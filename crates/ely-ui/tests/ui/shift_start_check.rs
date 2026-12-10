//! 0793 ShiftStartCheck: generated from compose; renders and answers its checks.

use ely_logistics::{shift_start_check};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shift_start_check().items(vec!["SCANNER CHARGED".into(), "LICENCE ON ME".into()])))
}

#[test]
fn shift_start_check_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SCANNER CHARGED").unwrap(), "missing {}; on screen: {:?}", "text:SCANNER CHARGED", app.screen().texts());
}
