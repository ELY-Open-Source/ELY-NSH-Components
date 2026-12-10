//! 1668 VoiceCommandOverlay: generated from compose; renders and answers its checks.

use ely_car::{voice_command_overlay};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(voice_command_overlay().open(true).heard("Navigate to")))
}

#[test]
fn voice_command_overlay_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/navigate to/i").unwrap(), "missing {}; on screen: {:?}", "text:/navigate to/i", app.screen().texts());
}
