//! 2531 ReasoningCollapse: generated from compose; renders and answers its checks.

use ely_ai::{reasoning_collapse};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reasoning_collapse().summary("Compared two fares").steps(vec!["Read the fare table".into()]).seconds(12.0).expanded(true))))
}

#[test]
fn reasoning_collapse_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Read the fare table$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Read the fare table$/i", app.screen().texts());
    assert!(app.screen().matches("text:Compared two fares").unwrap(), "missing {}; on screen: {:?}", "text:Compared two fares", app.screen().texts());
}
