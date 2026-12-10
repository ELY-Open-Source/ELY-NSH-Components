//! 1275 TrackLane: generated from compose; renders and answers its checks.

use ely_audio::{track_lane};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(track_lane().name("Vocal").peaks(vec![0.2, 0.8, 0.5, 0.3]).duration(8.0))))
}

#[test]
fn track_lane_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Vocal").unwrap(), "missing {}; on screen: {:?}", "text:Vocal", app.screen().texts());
}
