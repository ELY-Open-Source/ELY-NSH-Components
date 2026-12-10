//! 1329 VoiceCounter: generated from compose; renders and answers its checks.

use ely_audio::{voice_counter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(voice_counter().used(12).limits(vec!["8".into(), "16".into(), "32".into()]).limit(1))))
}

#[test]
fn voice_counter_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/12/").unwrap(), "missing {}; on screen: {:?}", "label:/12/", app.screen().texts());
}
