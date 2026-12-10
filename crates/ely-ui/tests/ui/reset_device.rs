//! 1611 ResetDevice: generated from compose; renders and answers its checks.

use ely_home::{reset_device};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reset_device())))
}

#[test]
fn reset_device_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Erases all settings, schedules and room assignments from this device.").unwrap(), "missing {}; on screen: {:?}", "text:Erases all settings, schedules and room assignments from this device.", app.screen().texts());
}
