//! 1368 NowPlayingBar: generated from compose; renders and answers its checks.

use ely_audio::{now_playing_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(now_playing_bar().title("Night Drive").artist("Halden").at(30.0).duration(200.0).volume(0.6))))
}

#[test]
fn now_playing_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Night Drive").unwrap(), "missing {}; on screen: {:?}", "text:Night Drive", app.screen().texts());
    assert!(app.screen().matches("text:Halden").unwrap(), "missing {}; on screen: {:?}", "text:Halden", app.screen().texts());
}
