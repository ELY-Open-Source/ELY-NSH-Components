//! 1491 OutputSettings: generated from compose; renders and answers its checks.

use ely_video::{output_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(output_settings().encoders(vec!["x264".into(), "NVENC".into()]).bitrate(6000.0).expanded(true).on_keyframes(move |i: &u32| said.set(format!("keyframes {i}").into())))))
}

#[test]
fn output_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:4 S").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:keyframes 2").unwrap(), "missing {}; on screen: {:?}", "text:said:keyframes 2", app.screen().texts());
}
