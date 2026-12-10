//! 0940 HighlightAnnotator: generated from compose; renders and answers its checks.

use ely_education::{highlight_annotator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(highlight_annotator().passage("Mean is the sum over the count.").marked("sum").authors(vec!["Ada".into()]).notes(vec!["Add an example.".into()]).times(vec!["09:10".into()])))
}

#[test]
fn highlight_annotator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Add an example.").unwrap(), "missing {}; on screen: {:?}", "text:Add an example.", app.screen().texts());
}
