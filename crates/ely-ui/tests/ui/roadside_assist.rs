//! 1724 RoadsideAssist: generated from compose; renders and answers its checks.

use ely_car::{roadside_assist};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(roadside_assist().location("M4 J17"))))
}

#[test]
fn roadside_assist_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HOLD TO CALL").unwrap(), "missing {}; on screen: {:?}", "text:HOLD TO CALL", app.screen().texts());
}
