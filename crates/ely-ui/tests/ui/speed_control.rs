//! 2000 SpeedControl: generated from compose; renders and answers its checks.

use ely_media::{speed_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(speed_control().rate(1.0).on_trim(move |v: &bool| said.set(format!("trim {v}").into())))))
}

#[test]
fn speed_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Trim silence").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:trim true").unwrap(), "missing {}; on screen: {:?}", "text:said:trim true", app.screen().texts());
}
