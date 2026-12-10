//! 1754 TransferSteps: generated from compose; renders and answers its checks.

use ely_travel::{transfer_steps};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(transfer_steps().steps(vec!["Walk to Mill Lane".into()]))))
}

#[test]
fn transfer_steps_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/walk to mill lane/i").unwrap(), "missing {}; on screen: {:?}", "text:/walk to mill lane/i", app.screen().texts());
}
