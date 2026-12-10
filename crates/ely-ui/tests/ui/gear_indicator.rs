//! 1617 GearIndicator: generated from compose; renders and answers its checks.

use ely_car::{gear_indicator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gear_indicator().gear(3).step(4))))
}

#[test]
fn gear_indicator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Gear selector/i").unwrap(), "missing {}; on screen: {:?}", "label:/Gear selector/i", app.screen().texts());
}
