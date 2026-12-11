//! 2603 WorkflowCanvas: generated from compose; renders and answers its checks.

use ely_ai::{workflow_canvas};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(workflow_canvas().kinds(vec!["Trigger".into(), "LLM".into()]).status(vec!["2".into(), "09:40".into(), "OK".into()]).on_run(move || said.set("run".into())))))
}

#[test]
fn workflow_canvas_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RUN WORKFLOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run").unwrap(), "missing {}; on screen: {:?}", "text:said:run", app.screen().texts());
}
