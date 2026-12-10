//! 1775 BatteryRangeCard: generated from compose; renders and answers its checks.

use ely_travel::{battery_range_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(battery_range_card().charge(0.1))))
}

#[test]
fn battery_range_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LOW BATTERY").unwrap(), "missing {}; on screen: {:?}", "text:LOW BATTERY", app.screen().texts());
}
