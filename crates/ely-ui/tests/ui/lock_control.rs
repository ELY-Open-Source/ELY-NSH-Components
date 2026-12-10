//! 1510 LockControl: generated from compose; renders and answers its checks.

use ely_home::{lock_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lock_control().name("Front door").checked(true).battery(0.8))))
}

#[test]
fn lock_control_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HOLD TO UNLOCK").unwrap(), "missing {}; on screen: {:?}", "text:HOLD TO UNLOCK", app.screen().texts());
    assert!(app.screen().matches("label:/front door/i").unwrap(), "missing {}; on screen: {:?}", "label:/front door/i", app.screen().texts());
}
