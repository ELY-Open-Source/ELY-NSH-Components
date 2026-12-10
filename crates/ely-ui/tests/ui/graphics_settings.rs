//! 2096 GraphicsSettings: generated from compose; renders and answers its checks.

use ely_game::{graphics_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(graphics_settings().preset(2).scale(80.0).fov(90.0).on_apply(move || said.set("apply".into())))))
}

#[test]
fn graphics_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:APPLY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:apply").unwrap(), "missing {}; on screen: {:?}", "text:said:apply", app.screen().texts());
}
