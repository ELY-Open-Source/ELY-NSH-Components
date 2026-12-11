//! 2481 SpeedCamera: generated from compose; renders and answers its checks.

use ely_gov::{speed_camera};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(speed_camera().camera("Ring Rd km 7").limit(60.0).speed(74.0).hours(vec!["08".into()]).speeds(vec![vec![48.0, 55.0, 62.0]]).captures(vec!["B·82K19 74 km/h".into()]))))
}

#[test]
fn speed_camera_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Ring Rd km 7$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Ring Rd km 7$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^B·82K19 74 km/h$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^B·82K19 74 km/h$/i", app.screen().texts());
}
