//! 2543 SystemPromptEditor: generated from compose; renders and answers its checks.

use ely_ai::{system_prompt_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(system_prompt_editor().value("You are a travel agent.").variables(vec!["city".into()]).max(4000).on_save(move |v: &String| said.set(format!("save {}", v.len()).into())))))
}

#[test]
fn system_prompt_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE PROMPT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 23").unwrap(), "missing {}; on screen: {:?}", "text:said:save 23", app.screen().texts());
    assert!(app.screen().matches("text:/city/i").unwrap(), "missing {}; on screen: {:?}", "text:/city/i", app.screen().texts());
}
