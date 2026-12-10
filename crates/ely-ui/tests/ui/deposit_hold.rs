//! 1781 DepositHold: generated from compose; renders and answers its checks.

use ely_travel::{deposit_hold};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(deposit_hold().amount("£150.00").card("Visa ending 4417"))))
}

#[test]
fn deposit_hold_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/150\\.00/").unwrap(), "missing {}; on screen: {:?}", "text:/150\\.00/", app.screen().texts());
}
