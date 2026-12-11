//! 2507 PublicCameraRequest: generated from compose; renders and answers its checks.

use ely_gov::{public_camera_request};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(public_camera_request().cameras(vec!["Square cam 2".into()]))))
}

#[test]
fn public_camera_request_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBMIT REQUEST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Select a camera").unwrap(), "missing {}; on screen: {:?}", "text:Select a camera", app.screen().texts());
}
