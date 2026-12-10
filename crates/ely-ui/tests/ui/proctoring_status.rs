//! 0980 ProctoringStatus: generated from compose; renders and answers its checks.

use ely_education::{proctoring_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(proctoring_status().checks(vec![0, 1]).signal(3).on_help(move || said.set("help".into()))))
}

#[test]
fn proctoring_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REQUEST HELP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:help").unwrap(), "missing {}; on screen: {:?}", "text:said:help", app.screen().texts());
}
