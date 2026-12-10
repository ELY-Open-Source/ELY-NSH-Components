//! 1507 FanSpeed: generated from compose; renders and answers its checks.

use ely_home::{fan_speed};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fan_speed().speed(2).on_swing(move |v: &bool| said.set(format!("swing {v}").into())))))
}

#[test]
fn fan_speed_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OSCILLATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:swing true").unwrap(), "missing {}; on screen: {:?}", "text:said:swing true", app.screen().texts());
}
