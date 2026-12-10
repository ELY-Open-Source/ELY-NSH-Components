//! 1011 ScholarshipCard: generated from compose; renders and answers its checks.

use ely_education::{scholarship_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scholarship_card().name("STEM Futures").sponsor("Lund Trust").amount(5000.0).currency("USD").on_apply(move || said.set("apply".into()))))
}

#[test]
fn scholarship_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:APPLY NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:apply").unwrap(), "missing {}; on screen: {:?}", "text:said:apply", app.screen().texts());
}
