//! 2186 TankLevel: generated from compose; renders and answers its checks.

use ely_industry::{tank_level};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tank_level().name("T-101").level(92.0).capacity(100.0).high(0.9).low(0.1).unit("m³"))))
}

#[test]
fn tank_level_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:T-101").unwrap(), "missing {}; on screen: {:?}", "text:T-101", app.screen().texts());
    assert!(app.screen().matches("label:/High level Alarm/").unwrap(), "missing {}; on screen: {:?}", "label:/High level Alarm/", app.screen().texts());
}
