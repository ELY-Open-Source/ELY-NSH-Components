//! 0436 ResearchNoteCard: generated from compose; renders and answers its checks.

use ely_finance::{research_note_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(research_note_card().title("Services carry margins").rating("OVERWEIGHT").target("240").on_read(move || said.set("read".into()))))
}

#[test]
fn research_note_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:OVERWEIGHT").unwrap(), "missing {}; on screen: {:?}", "text:OVERWEIGHT", app.screen().texts());
    app.press("text:READ NOTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:read").unwrap(), "missing {}; on screen: {:?}", "text:said:read", app.screen().texts());
}
