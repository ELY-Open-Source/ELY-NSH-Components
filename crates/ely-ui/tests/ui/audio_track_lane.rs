//! 1389 AudioTrackLane: generated from compose; renders and answers its checks.

use ely_video::{audio_track_lane};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audio_track_lane().name("A1").peaks(vec![0.2, 0.8, 0.4]).at(2.0).duration(12.0).level(-12.0).on_mute(move |v: &bool| said.set(format!("mute {v}").into())))))
}

#[test]
fn audio_track_lane_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:A1").unwrap(), "missing {}; on screen: {:?}", "text:A1", app.screen().texts());
    app.press("label:/Mute track/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mute true").unwrap(), "missing {}; on screen: {:?}", "text:said:mute true", app.screen().texts());
}
