//! 1932 VoiceRoom: generated from compose; renders and answers its checks.

use ely_social::{voice_room};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(voice_room().topic("Synths").speakers(vec!["Ines".into()]).on_leave(move || said.set("leave".into())))))
}

#[test]
fn voice_room_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LEAVE ROOM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:leave").unwrap(), "missing {}; on screen: {:?}", "text:said:leave", app.screen().texts());
}
