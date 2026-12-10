//! 1581 ScheduleEditor: generated from compose; renders and answers its checks.

use ely_home::{schedule_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(schedule_editor().at("07:00"))))
}

#[test]
fn schedule_editor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Run at/i").unwrap(), "missing {}; on screen: {:?}", "label:/Run at/i", app.screen().texts());
}
