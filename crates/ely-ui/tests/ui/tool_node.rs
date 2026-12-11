//! 2606 ToolNode: generated from compose; renders and answers its checks.

use ely_ai::{tool_node};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tool_node().tool("send_email").params(vec!["to".into()]).values(vec!["{{lead.email}}".into()]).state(1).on_test(move || said.set("test".into())))))
}

#[test]
fn tool_node_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:{{lead.email}}").unwrap(), "missing {}; on screen: {:?}", "text:{{lead.email}}", app.screen().texts());
    app.press("text:TEST TOOL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:test").unwrap(), "missing {}; on screen: {:?}", "text:said:test", app.screen().texts());
}
