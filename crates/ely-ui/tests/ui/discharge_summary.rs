//! 0871 DischargeSummary: generated from compose; renders and answers its checks.

use ely_medical::{discharge_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(discharge_summary().medicines(vec!["Metoprolol".into()]).instructions(vec!["No driving for 48 h".into()]).on_print(move || said.set("print".into()))))
}

#[test]
fn discharge_summary_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NO DRIVING FOR 48 H").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:PRINT SUMMARY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:print").unwrap(), "missing {}; on screen: {:?}", "text:said:print", app.screen().texts());
}
