//! 1195 WorkflowYamlEditor: generated from compose; renders and answers its checks.

use ely_devtools::{workflow_yaml_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(workflow_yaml_editor().path("ci.yml").value("on: push\njobs:\n  build: {}").on_save(move |t: &String| said.set(format!("saved {}", t.lines().count()).into())))))
}

#[test]
fn workflow_yaml_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE WORKFLOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:saved 3").unwrap(), "missing {}; on screen: {:?}", "text:said:saved 3", app.screen().texts());
}
