//! 1539 CameraFeed: generated from compose; renders and answers its checks.

use ely_home::{camera_feed};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(camera_feed().name("Driveway").on_snapshot(move || said.set("snap".into())))))
}

#[test]
fn camera_feed_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SNAPSHOT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:snap").unwrap(), "missing {}; on screen: {:?}", "text:said:snap", app.screen().texts());
}
