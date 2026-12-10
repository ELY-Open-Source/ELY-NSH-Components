//! 1623 LaneKeepVisual: generated from compose; renders and answers its checks.

use ely_car::{lane_keep_visual};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lane_keep_visual().lanes(3).drift(vec![0.1, -0.2, 0.0]))))
}

#[test]
fn lane_keep_visual_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Steering assist active").unwrap(), "missing {}; on screen: {:?}", "text:Steering assist active", app.screen().texts());
}
