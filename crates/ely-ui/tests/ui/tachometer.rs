//! 1616 Tachometer: generated from compose; renders and answers its checks.

use ely_car::{tachometer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tachometer().rpm(3200.0).redline(6500.0))))
}

#[test]
fn tachometer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Shift light/i").unwrap(), "missing {}; on screen: {:?}", "label:/Shift light/i", app.screen().texts());
}
