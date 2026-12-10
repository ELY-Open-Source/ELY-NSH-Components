//! 1924 SpeakerToggle: generated from compose; renders and answers its checks.

use ely_social::{speaker_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(speaker_toggle().volume(0.5).on_route(move |i: &u32| said.set(format!("route {i}").into())))))
}

#[test]
fn speaker_toggle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SPEAKER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:route 1").unwrap(), "missing {}; on screen: {:?}", "text:said:route 1", app.screen().texts());
}
