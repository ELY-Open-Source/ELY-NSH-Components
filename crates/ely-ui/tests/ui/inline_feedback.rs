//! 0996 InlineFeedback: generated from compose; renders and answers its checks.

use ely_education::{inline_feedback};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(inline_feedback().before(vec!["Their going home.".into()]).after(vec!["They are going home.".into()]).authors(vec!["Ms Lund".into()]).notes(vec!["Check their / they are.".into()]).times(vec!["10:04".into()])))
}

#[test]
fn inline_feedback_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Check their / they are.").unwrap(), "missing {}; on screen: {:?}", "text:Check their / they are.", app.screen().texts());
}
