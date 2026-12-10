//! 1464 FrameComment: generated from compose; renders and answers its checks.

use ely_video::{frame_comment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(frame_comment().timecode("01:02:03:04"))))
}

#[test]
fn frame_comment_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:01:02:03:04").unwrap(), "missing {}; on screen: {:?}", "text:01:02:03:04", app.screen().texts());
}
