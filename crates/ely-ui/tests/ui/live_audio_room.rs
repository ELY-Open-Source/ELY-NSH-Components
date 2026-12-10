//! 2008 LiveAudioRoom: generated from compose; renders and answers its checks.

use ely_media::{live_audio_room};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(live_audio_room().topic("Reefs").speakers(vec!["Ana".into()]).statuses(vec![0]).on_leave(move || said.set("leave".into())))))
}

#[test]
fn live_audio_room_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LEAVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:leave").unwrap(), "missing {}; on screen: {:?}", "text:said:leave", app.screen().texts());
}
