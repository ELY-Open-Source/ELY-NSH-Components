//! 1639 LaneGuidance: generated from compose; renders and answers its checks.

use ely_car::{lane_guidance};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lane_guidance().lanes(vec!["Left".into(), "Ahead".into(), "Right".into()]).take(vec![1]))))
}

#[test]
fn lane_guidance_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:AHEAD").unwrap(), "missing {}; on screen: {:?}", "text:AHEAD", app.screen().texts());
}
