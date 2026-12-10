//! 2108 PhotoMode: generated from compose; renders and answers its checks.

use ely_game::{photo_mode};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(photo_mode().fov(60.0).on_capture(move || said.set("snap".into())))))
}

#[test]
fn photo_mode_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Take screenshot").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:snap").unwrap(), "missing {}; on screen: {:?}", "text:said:snap", app.screen().texts());
}
