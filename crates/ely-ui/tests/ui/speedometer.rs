//! 1615 Speedometer: generated from compose; renders and answers its checks.

use ely_car::{speedometer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(speedometer().speed(88.0).max(200.0))))
}

#[test]
fn speedometer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Digital speed/i").unwrap(), "missing {}; on screen: {:?}", "label:/Digital speed/i", app.screen().texts());
}
