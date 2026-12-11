//! 2317 GridAlarmPanel: generated from compose; renders and answers its checks.

use ely_energy::{grid_alarm_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(grid_alarm_panel().alarms(vec!["Bus 3 undervoltage".into()]).active(vec![0]).on_acknowledge(move || said.set("ack".into())))))
}

#[test]
fn grid_alarm_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Bus 3 undervoltage Active/i").unwrap(), "missing {}; on screen: {:?}", "label:/Bus 3 undervoltage Active/i", app.screen().texts());
    app.press("text:ACKNOWLEDGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ack").unwrap(), "missing {}; on screen: {:?}", "text:said:ack", app.screen().texts());
}
