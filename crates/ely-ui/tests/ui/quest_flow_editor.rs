//! 2174 QuestFlowEditor: generated from compose; renders and answers its checks.

use ely_game::{quest_flow_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(quest_flow_editor().stages(vec!["Find".into(), "Return".into()]).on_test(move || said.set("test".into())))))
}

#[test]
fn quest_flow_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TEST QUEST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:test").unwrap(), "missing {}; on screen: {:?}", "text:said:test", app.screen().texts());
}
