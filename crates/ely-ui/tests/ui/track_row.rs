//! 1374 TrackRow: generated from compose; renders and answers its checks.

use ely_audio::{track_row};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(track_row().index(3).title("Night Drive").artist("Halden").duration("3:32").on_play(move || said.set("play".into())))))
}

#[test]
fn track_row_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NIGHT DRIVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:play").unwrap(), "missing {}; on screen: {:?}", "text:said:play", app.screen().texts());
}
