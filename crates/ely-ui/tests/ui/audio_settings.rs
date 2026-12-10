//! 1658 AudioSettings: generated from compose; renders and answers its checks.

use ely_car::{audio_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(audio_settings().levels(vec![2.0, 0.0, -1.0, 0.0]).balance(vec![0.5, 0.5]))))
}

#[test]
fn audio_settings_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Balance and fade/i").unwrap(), "missing {}; on screen: {:?}", "label:/Balance and fade/i", app.screen().texts());
}
