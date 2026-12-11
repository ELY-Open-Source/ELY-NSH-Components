//! 2553 PermissionPrompt: generated from compose; renders and answers its checks.

use ely_ai::{permission_prompt};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(permission_prompt().tool("Calendar").scope("Read your events").on_decide(move |i: &u32| said.set(format!("decide {i}").into())))))
}

#[test]
fn permission_prompt_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ALLOW ALWAYS").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CONFIRM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:decide 1").unwrap(), "missing {}; on screen: {:?}", "text:said:decide 1", app.screen().texts());
}
