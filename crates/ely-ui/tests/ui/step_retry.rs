//! 2554 StepRetry: generated from compose; renders and answers its checks.

use ely_ai::{step_retry};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(step_retry().step("Fetch fares").error("Timed out after 30 s").attempt(2).max(3).on_skip(move || said.set("skip".into())))))
}

#[test]
fn step_retry_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Timed out after 30 s").unwrap(), "missing {}; on screen: {:?}", "text:Timed out after 30 s", app.screen().texts());
    app.press("text:SKIP STEP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:skip").unwrap(), "missing {}; on screen: {:?}", "text:said:skip", app.screen().texts());
}
