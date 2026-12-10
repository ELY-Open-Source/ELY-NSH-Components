//! 0966 GroupProjectBoard: generated from compose; renders and answers its checks.

use ely_education::{group_project_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(group_project_board().project("River study").members(vec!["Omar".into()]).tasks(vec!["Collect samples".into(), "Write intro".into()]).lanes(vec![2, 0])))
}

#[test]
fn group_project_board_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:COLLECT SAMPLES").unwrap(), "missing {}; on screen: {:?}", "text:COLLECT SAMPLES", app.screen().texts());
    assert!(app.screen().matches("text:WRITE INTRO").unwrap(), "missing {}; on screen: {:?}", "text:WRITE INTRO", app.screen().texts());
}
