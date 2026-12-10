//! 1448 ShutterSpeedDial: generated from compose; renders and answers its checks.

use ely_video::{shutter_speed_dial};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shutter_speed_dial().speeds(vec!["1/25".into(), "1/50".into(), "1/100".into()]).value(1).fps(25.0))))
}

#[test]
fn shutter_speed_dial_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/180/").unwrap(), "missing {}; on screen: {:?}", "label:/180/", app.screen().texts());
}
