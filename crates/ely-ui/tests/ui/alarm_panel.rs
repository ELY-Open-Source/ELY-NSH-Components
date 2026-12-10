//! 1545 AlarmPanel: generated from compose; renders and answers its checks.

use ely_home::{alarm_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_panel().mode(2))))
}

#[test]
fn alarm_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Alarm/i").unwrap(), "missing {}; on screen: {:?}", "label:/Alarm/i", app.screen().texts());
}
