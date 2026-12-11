//! 2567 McpServerList: generated from compose; renders and answers its checks.

use ely_ai::{mcp_server_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mcp_server_list().servers(vec!["github".into()]).urls(vec!["stdio".into()]).states(vec![0]).enabled(vec![0]).on_add(move || said.set("add".into())))))
}

#[test]
fn mcp_server_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:stdio").unwrap(), "missing {}; on screen: {:?}", "text:stdio", app.screen().texts());
    app.press("text:ADD SERVER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add").unwrap(), "missing {}; on screen: {:?}", "text:said:add", app.screen().texts());
}
