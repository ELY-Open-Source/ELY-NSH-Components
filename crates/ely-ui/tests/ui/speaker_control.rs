//! 1512 SpeakerControl: generated from compose; renders and answers its checks.

use ely_home::{speaker_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(speaker_control().title("Morning Radio").duration(180.0).volume(40.0))))
}

#[test]
fn speaker_control_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/morning radio/i").unwrap(), "missing {}; on screen: {:?}", "text:/morning radio/i", app.screen().texts());
}
