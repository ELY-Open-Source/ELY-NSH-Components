//! 1926 CameraFlip: generated from compose; renders and answers its checks.

use ely_social::{camera_flip};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(camera_flip().on_flip(move |i: &u32| said.set(format!("flip {i}").into())))))
}

#[test]
fn camera_flip_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Switch camera").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:flip 1").unwrap(), "missing {}; on screen: {:?}", "text:said:flip 1", app.screen().texts());
}
