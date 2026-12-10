//! 1653 MediaSourceSwitch: generated from compose; renders and answers its checks.

use ely_car::{media_source_switch};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(media_source_switch().current(1))))
}

#[test]
fn media_source_switch_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Media source/i").unwrap(), "missing {}; on screen: {:?}", "label:/Media source/i", app.screen().texts());
}
