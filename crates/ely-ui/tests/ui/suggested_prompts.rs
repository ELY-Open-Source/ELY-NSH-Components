//! 2541 SuggestedPrompts: generated from compose; renders and answers its checks.

use ely_ai::{suggested_prompts};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(suggested_prompts().prompts(vec!["Plan a trip".into(), "Explain a bill".into()]).topics(vec!["Travel".into(), "Money".into()]).on_pick(move |i: &u32| said.set(format!("pick {i}").into())))))
}

#[test]
fn suggested_prompts_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Explain a bill$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 1", app.screen().texts());
}
