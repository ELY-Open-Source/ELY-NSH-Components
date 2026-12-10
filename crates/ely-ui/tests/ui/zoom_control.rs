//! 1284 ZoomControl: generated from compose; renders and answers its checks.

use ely_audio::{zoom_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(zoom_control().value(100.0).min(25.0).max(800.0).on_change(move |v: &f64| said.set(format!("zoom {v}").into())))))
}

#[test]
fn zoom_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Zoom in").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:zoom 200").unwrap(), "missing {}; on screen: {:?}", "text:said:zoom 200", app.screen().texts());
}
