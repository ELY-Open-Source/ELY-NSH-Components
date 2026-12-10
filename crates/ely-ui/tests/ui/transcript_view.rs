//! 1014 TranscriptView: generated from compose; renders and answers its checks.

use ely_education::{transcript_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transcript_view().terms(vec!["Fall 25".into(), "Spring 26".into()]).courses(vec![vec![vec!["BIO 101".into(), "Biology".into(), "4".into(), "A".into()]], vec![vec!["CHEM 110".into(), "Chemistry".into(), "4".into(), "B+".into()]]])))
}

#[test]
fn transcript_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Biology").unwrap(), "missing {}; on screen: {:?}", "text:Biology", app.screen().texts());
    app.press("text:SPRING 26").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Chemistry").unwrap(), "missing {}; on screen: {:?}", "text:Chemistry", app.screen().texts());
}
