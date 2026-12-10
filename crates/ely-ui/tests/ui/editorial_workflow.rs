//! 2054 EditorialWorkflow: generated from compose; renders and answers its checks.

use ely_media::{editorial_workflow};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(editorial_workflow().stage(1).on_advance(move |s: &u32| said.set(format!("next {s}").into())))))
}

#[test]
fn editorial_workflow_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ADVANCE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:next 1").unwrap(), "missing {}; on screen: {:?}", "text:said:next 1", app.screen().texts());
}
