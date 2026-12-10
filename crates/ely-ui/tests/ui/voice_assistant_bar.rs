//! 1536 VoiceAssistantBar: generated from compose; renders and answers its checks.

use ely_home::{voice_assistant_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(voice_assistant_bar().reply("The porch light is off.").on_listen(move |v: &bool| said.set(format!("listen {v}").into())))))
}

#[test]
fn voice_assistant_bar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LISTEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:listen true").unwrap(), "missing {}; on screen: {:?}", "text:said:listen true", app.screen().texts());
}
