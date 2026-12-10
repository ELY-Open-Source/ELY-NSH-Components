//! 1320 DrumMachine: generated from compose; renders and answers its checks.

use ely_audio::{drum_machine};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(drum_machine().drums(vec!["Kick".into(), "Hat".into()]).steps(vec![0x1111, 0xAAAA, 0]).patterns(vec!["A".into(), "B".into()]).tempo(120.0).on_play(move |v: &bool| said.set(format!("play {v}").into())))))
}

#[test]
fn drum_machine_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PLAY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:play true").unwrap(), "missing {}; on screen: {:?}", "text:said:play true", app.screen().texts());
}
