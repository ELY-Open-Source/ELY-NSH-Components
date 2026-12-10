//! 1423 BlurPanel: generated from compose; renders and answers its checks.

use ely_video::{blur_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(blur_panel().radius(12.0).angle(45.0).on_kind(move |i: &u32| said.set(format!("kind {i}").into())))))
}

#[test]
fn blur_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DIRECTIONAL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:kind 3").unwrap(), "missing {}; on screen: {:?}", "text:said:kind 3", app.screen().texts());
}
