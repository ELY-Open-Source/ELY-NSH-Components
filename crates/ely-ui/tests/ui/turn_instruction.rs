//! 1638 TurnInstruction: generated from compose; renders and answers its checks.

use ely_car::{turn_instruction};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(turn_instruction().turn(2).action("Turn right").street("Mill Lane").distance("300 m"))))
}

#[test]
fn turn_instruction_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/mill lane/i").unwrap(), "missing {}; on screen: {:?}", "text:/mill lane/i", app.screen().texts());
}
