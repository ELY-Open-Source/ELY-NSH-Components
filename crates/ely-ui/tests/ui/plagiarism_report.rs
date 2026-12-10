//! 0985 PlagiarismReport: generated from compose; renders and answers its checks.

use ely_education::{plagiarism_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(plagiarism_report().overall(12.0).sources(vec!["wiki/River".into(), "essay-bank".into()]).shares(vec![8.0, 4.0]).text("A river is a natural stream of water.").passages(vec!["natural stream".into(), "river".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn plagiarism_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ESSAY-BANK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
