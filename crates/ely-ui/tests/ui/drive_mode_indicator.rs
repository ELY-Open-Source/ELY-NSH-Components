//! 1628 DriveModeIndicator: generated from compose; renders and answers its checks.

use ely_car::{drive_mode_indicator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(drive_mode_indicator().mode(1))))
}

#[test]
fn drive_mode_indicator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Drive mode/i").unwrap(), "missing {}; on screen: {:?}", "label:/Drive mode/i", app.screen().texts());
}
