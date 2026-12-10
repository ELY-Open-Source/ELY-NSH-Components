//! 1324 VelocityCurve: generated from compose; renders and answers its checks.

use ely_audio::{velocity_curve};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(velocity_curve().points(vec![0.0, 0.0, 1.0, 1.0]))))
}

#[test]
fn velocity_curve_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:64").unwrap(), "missing {}; on screen: {:?}", "text:64", app.screen().texts());
}
