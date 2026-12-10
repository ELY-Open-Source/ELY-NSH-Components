//! 0489 QuickActionsGrid: generated from compose; renders and answers its checks.

use ely_banking::{quick_actions_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(quick_actions_grid().on_use(move |i: &u32| said.set(format!("use {i}").into()))))
}

#[test]
fn quick_actions_grid_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DEPOSIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:use 2").unwrap(), "missing {}; on screen: {:?}", "text:said:use 2", app.screen().texts());
}
