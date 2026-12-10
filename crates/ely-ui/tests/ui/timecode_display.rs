//! 1402 TimecodeDisplay: generated from compose; renders and answers its checks.

use ely_video::{timecode_display};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(timecode_display().frames(1500).rate(2))))
}

#[test]
fn timecode_display_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/00:01:00:00/").unwrap(), "missing {}; on screen: {:?}", "label:/00:01:00:00/", app.screen().texts());
}
