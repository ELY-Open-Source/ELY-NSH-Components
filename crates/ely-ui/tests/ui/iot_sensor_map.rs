//! 2440 IotSensorMap: generated from compose; renders and answers its checks.

use ely_gov::{iot_sensor_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(iot_sensor_map().kinds(vec!["Water".into(), "Air".into()]).points(vec![vec![0.0, 1.0, 1.0, 2.0]]).counts(vec!["412".into(), "9".into(), "3".into()]).on_show(move |v: &Vec<String>| said.set(format!("show {}", v.len()).into())))))
}

#[test]
fn iot_sensor_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^412$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^412$/i", app.screen().texts());
    app.press("text:/^Air$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:show 1").unwrap(), "missing {}; on screen: {:?}", "text:said:show 1", app.screen().texts());
}
