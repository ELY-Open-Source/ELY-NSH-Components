//! 2577 PromptLibrary: generated from compose; renders and answers its checks.

use ely_ai::{prompt_library};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(prompt_library().names(vec!["Summarize".into(), "Translate".into()]).versions(vec!["v2".into(), "v5".into()]).texts(vec!["Sum up {text}".into(), "Translate {text}".into()]).on_use(move |i: &u32| said.set(format!("use {i}").into())))))
}

#[test]
fn prompt_library_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Translate$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:USE PROMPT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:use 1").unwrap(), "missing {}; on screen: {:?}", "text:said:use 1", app.screen().texts());
}
