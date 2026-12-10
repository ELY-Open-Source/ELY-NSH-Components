//! 1547 SensorList: generated from compose; renders and answers its checks.

use ely_home::{sensor_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sensor_list())))
}

#[test]
fn sensor_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NO SENSORS PAIRED.").unwrap(), "missing {}; on screen: {:?}", "text:NO SENSORS PAIRED.", app.screen().texts());
}
