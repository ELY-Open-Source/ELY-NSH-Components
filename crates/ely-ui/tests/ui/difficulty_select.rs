//! 2102 DifficultySelect: generated from compose; renders and answers its checks.

use ely_game::{difficulty_select};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(difficulty_select().value(1).on_confirm(move |i: &u32| said.set(format!("start {i}").into())))))
}

#[test]
fn difficulty_select_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BEGIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start 1").unwrap(), "missing {}; on screen: {:?}", "text:said:start 1", app.screen().texts());
}
