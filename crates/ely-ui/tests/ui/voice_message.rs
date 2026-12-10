//! 1848 VoiceMessage: generated from compose; renders and answers its checks.

use ely_social::{voice_message};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(voice_message().peaks(vec![0.2, 0.8, 0.5]).duration(14.0).on_speed(move |i: &u32| said.set(format!("speed {i}").into())))))
}

#[test]
fn voice_message_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:1X").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:speed 1").unwrap(), "missing {}; on screen: {:?}", "text:said:speed 1", app.screen().texts());
}
