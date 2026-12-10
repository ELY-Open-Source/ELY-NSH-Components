//! 2097 GameAudioSettings: generated from compose; renders and answers its checks.

use ely_game::{game_audio_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(game_audio_settings().levels(vec![-6.0, -3.0, 0.0, -12.0, 0.0]).on_test(move || said.set("test".into())))))
}

#[test]
fn game_audio_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TEST SOUND").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:test").unwrap(), "missing {}; on screen: {:?}", "text:said:test", app.screen().texts());
}
