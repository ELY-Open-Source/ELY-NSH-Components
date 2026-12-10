//! 2293 SoftSensor: generated from compose; renders and answers its checks.

use ely_industry::{soft_sensor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(soft_sensor().name("Melt index").value("12.4").unit("g/10 min").points(vec![vec![0.0, 12.1, 12.3]]).sampled("09:30"))))
}

#[test]
fn soft_sensor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/09:30/").unwrap(), "missing {}; on screen: {:?}", "text:/09:30/", app.screen().texts());
    assert!(app.screen().matches("label:/Melt index 12\\.4/").unwrap(), "missing {}; on screen: {:?}", "label:/Melt index 12\\.4/", app.screen().texts());
}
