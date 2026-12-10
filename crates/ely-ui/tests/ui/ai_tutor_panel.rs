//! 1044 AiTutorPanel: generated from compose; renders and answers its checks.

use ely_education::{AiTutorPanelEvent, ai_tutor_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ai_tutor_panel().topic("Fractions").me("Lina").on_ask(move |e: &AiTutorPanelEvent| { if let AiTutorPanelEvent::Ask(_, h) = e { said.set(format!("ask {h}").into()) } })))
}

#[test]
fn ai_tutor_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EXPLAIN STEP 2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ask true").unwrap(), "missing {}; on screen: {:?}", "text:said:ask true", app.screen().texts());
}
