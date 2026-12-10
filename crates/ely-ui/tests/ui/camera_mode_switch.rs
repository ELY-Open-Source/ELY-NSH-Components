//! 1459 CameraModeSwitch: generated from compose; renders and answers its checks.

use ely_video::{camera_mode_switch};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(camera_mode_switch().modes(vec!["Photo".into(), "Video".into()]).value(1))))
}

#[test]
fn camera_mode_switch_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^video$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^video$/i", app.screen().texts());
}
