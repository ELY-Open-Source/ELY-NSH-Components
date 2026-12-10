//! 2114 StackCount: generated from compose; renders and answers its checks.

use ely_game::{stack_count};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(stack_count().count(12).max(20).on_split(move |n: &u32| said.set(format!("split {n}").into())))))
}

#[test]
fn stack_count_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SPLIT STACK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:split 1").unwrap(), "missing {}; on screen: {:?}", "text:said:split 1", app.screen().texts());
}
