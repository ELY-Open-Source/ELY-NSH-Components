//! 2566 ToolSchemaEditor: generated from compose; renders and answers its checks.

use ely_ai::{tool_schema_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tool_schema_editor().value("{\"type\": \"object\"}").on_save(move || said.set("save".into())))))
}

#[test]
fn tool_schema_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE SCHEMA").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save").unwrap(), "missing {}; on screen: {:?}", "text:said:save", app.screen().texts());
}
