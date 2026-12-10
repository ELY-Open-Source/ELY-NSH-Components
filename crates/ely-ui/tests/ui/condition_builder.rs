//! 1579 ConditionBuilder: generated from compose; renders and answers its checks.

use ely_home::{condition_builder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(condition_builder().fields(vec!["Someone is home".into()]))))
}

#[test]
fn condition_builder_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:RULES").unwrap(), "missing {}; on screen: {:?}", "text:RULES", app.screen().texts());
}
