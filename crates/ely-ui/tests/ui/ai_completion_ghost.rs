//! 1269 AiCompletionGhost: generated from compose; renders and answers its checks.

use ely_devtools::{ai_completion_ghost};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(ai_completion_ghost().before("fn add(a: i32, b: i32) -> i32 {").suggestions(vec!["a + b }".into(), "b + a }".into()]).on_accept(move |i: &u32| said.set(format!("take {i}").into())))))
}

#[test]
fn ai_completion_ghost_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:a + b }").unwrap(), "missing {}; on screen: {:?}", "text:a + b }", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:b + a }").unwrap(), "missing {}; on screen: {:?}", "text:b + a }", app.screen().texts());
    app.press("text:ACCEPT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:take 1").unwrap(), "missing {}; on screen: {:?}", "text:said:take 1", app.screen().texts());
}
