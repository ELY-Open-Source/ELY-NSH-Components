//! 2138 VoiceChatIndicator: generated from compose; renders and answers its checks.

use ely_game::{voice_chat_indicator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(voice_chat_indicator().talking(vec!["Ana".into()]).channel("Team").on_mute(move |v: &bool| said.set(format!("mute {v}").into())))))
}

#[test]
fn voice_chat_indicator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Mute voice").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mute true").unwrap(), "missing {}; on screen: {:?}", "text:said:mute true", app.screen().texts());
}
