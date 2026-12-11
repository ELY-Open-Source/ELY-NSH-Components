//! 2605 LlmNode: generated from compose; renders and answers its checks.

use ely_ai::{llm_node};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(llm_node().name("Summarize").model("Atlas").prompt("Sum up {{text}}").figures(vec!["1.2K".into(), "180".into(), "1.4 s".into()]).on_edit(move || said.set("edit".into())))))
}

#[test]
fn llm_node_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Sum up {{text}}").unwrap(), "missing {}; on screen: {:?}", "text:Sum up {{text}}", app.screen().texts());
    app.press("text:EDIT NODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:edit").unwrap(), "missing {}; on screen: {:?}", "text:said:edit", app.screen().texts());
}
