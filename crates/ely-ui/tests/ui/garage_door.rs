//! 1511 GarageDoor: generated from compose; renders and answers its checks.

use ely_home::{garage_door};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(garage_door().open(true).height(1.0))))
}

#[test]
fn garage_door_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HOLD TO CLOSE").unwrap(), "missing {}; on screen: {:?}", "text:HOLD TO CLOSE", app.screen().texts());
}
