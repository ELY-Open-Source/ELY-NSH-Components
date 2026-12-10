//! 0885 StudyWorklist: generated from compose; renders and answers its checks.

use ely_medical::{study_worklist};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(study_worklist().rows(vec![vec!["08:10".into(), "Lie, I.".into(), "CT".into(), "Chest".into(), "Unread".into()], vec!["08:20".into(), "Berg, O.".into(), "MR".into(), "Knee".into(), "Unread".into()]]).modalities(vec!["CT".into(), "MR".into()])))
}

#[test]
fn study_worklist_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Knee").unwrap(), "missing {}; on screen: {:?}", "text:Knee", app.screen().texts());
    app.press("text:CT >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:Knee").unwrap(), "still shows {}; on screen: {:?}", "text:Knee", app.screen().texts());
}
