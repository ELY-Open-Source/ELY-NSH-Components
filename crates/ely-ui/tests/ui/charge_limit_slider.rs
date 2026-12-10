//! 1692 ChargeLimitSlider: generated from compose; renders and answers its checks.

use ely_car::{charge_limit_slider};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charge_limit_slider().limit(80.0).charge(0.5))))
}

#[test]
fn charge_limit_slider_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Recommended for daily driving.").unwrap(), "missing {}; on screen: {:?}", "text:Recommended for daily driving.", app.screen().texts());
}
