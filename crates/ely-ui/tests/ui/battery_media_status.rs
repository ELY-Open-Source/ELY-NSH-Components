//! 1456 BatteryMediaStatus: generated from compose; renders and answers its checks.

use ely_video::{battery_media_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(battery_media_status().charge(0.6).used(40.0).left("52 min"))))
}

#[test]
fn battery_media_status_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/52 min/").unwrap(), "missing {}; on screen: {:?}", "text:/52 min/", app.screen().texts());
}
