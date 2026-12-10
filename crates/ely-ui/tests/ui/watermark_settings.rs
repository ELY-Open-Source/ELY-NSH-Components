//! 1471 WatermarkSettings: generated from compose; renders and answers its checks.

use ely_video::{watermark_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(watermark_settings().text("CONFIDENTIAL").opacity(30.0).on_viewer(move |v: &bool| said.set(format!("viewer {v}").into())))))
}

#[test]
fn watermark_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BURN VIEWER EMAIL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:viewer true").unwrap(), "missing {}; on screen: {:?}", "text:said:viewer true", app.screen().texts());
}
