//! 2547 ToolCallCard: generated from compose; renders and answers its checks.

use ely_ai::{tool_call_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tool_call_card().tool("search_web").args("{\"q\": \"fares\"}").state(1).duration("0.8 s").on_rerun(move || said.set("rerun".into())))))
}

#[test]
fn tool_call_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/search_web/i").unwrap(), "missing {}; on screen: {:?}", "text:/search_web/i", app.screen().texts());
    app.press("text:RERUN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:rerun").unwrap(), "missing {}; on screen: {:?}", "text:said:rerun", app.screen().texts());
}
