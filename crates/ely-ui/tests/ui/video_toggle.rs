//! 1925 VideoToggle: generated from compose; renders and answers its checks.

use ely_social::{video_toggle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(video_toggle().checked(true).on_change(move |v: &bool| said.set(format!("camera {v}").into())))))
}

#[test]
fn video_toggle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Turn camera off").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:camera false").unwrap(), "missing {}; on screen: {:?}", "text:said:camera false", app.screen().texts());
}
