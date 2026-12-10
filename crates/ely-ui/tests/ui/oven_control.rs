//! 1516 OvenControl: generated from compose; renders and answers its checks.

use ely_home::{oven_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(oven_control().mode(1).target(180.0).timer("00:45"))))
}

#[test]
fn oven_control_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Oven temperature/").unwrap(), "missing {}; on screen: {:?}", "label:/Oven temperature/", app.screen().texts());
}
