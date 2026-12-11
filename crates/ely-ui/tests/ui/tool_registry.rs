//! 2565 ToolRegistry: generated from compose; renders and answers its checks.

use ely_ai::{tool_registry};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tool_registry().tools(vec!["search_web".into(), "read_file".into()]).sources(vec!["Built in".into(), "MCP".into()]).calls(vec!["1,204".into(), "88".into()]).states(vec!["On".into(), "Off".into()]).on_add(move || said.set("add".into())))))
}

#[test]
fn tool_registry_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1,204").unwrap(), "missing {}; on screen: {:?}", "text:1,204", app.screen().texts());
    app.press("text:REGISTER TOOL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add").unwrap(), "missing {}; on screen: {:?}", "text:said:add", app.screen().texts());
}
