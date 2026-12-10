//! 1493 ReplayBuffer: generated from compose; renders and answers its checks.

use ely_video::{replay_buffer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(replay_buffer().checked(true).seconds(30.0).on_save(move || said.set("save".into())))))
}

#[test]
fn replay_buffer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE REPLAY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save").unwrap(), "missing {}; on screen: {:?}", "text:said:save", app.screen().texts());
}
