//! 2548 ToolResultView: generated from compose; renders and answers its checks.

use ely_ai::{tool_result_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tool_result_view().tool("search_web").status("200").source("{\"hits\": 3}").facts(vec!["200".into(), "1.2 KB".into(), "640 ms".into()]))))
}

#[test]
fn tool_result_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/640 ms/i").unwrap(), "missing {}; on screen: {:?}", "text:/640 ms/i", app.screen().texts());
    app.press("text:RAW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/search_web/i").unwrap(), "missing {}; on screen: {:?}", "text:/search_web/i", app.screen().texts());
}
