//! 1928 ActiveSpeakerHighlight: generated from compose; renders and answers its checks.

use ely_social::{active_speaker_highlight};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(active_speaker_highlight().name("Ines").live(true).level(0.6))))
}

#[test]
fn active_speaker_highlight_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SPEAKING").unwrap(), "missing {}; on screen: {:?}", "text:SPEAKING", app.screen().texts());
}
