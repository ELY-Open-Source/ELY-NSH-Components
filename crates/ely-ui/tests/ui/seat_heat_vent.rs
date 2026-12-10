//! 1673 SeatHeatVent: generated from compose; renders and answers its checks.

use ely_car::{seat_heat_vent};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(seat_heat_vent().values(vec![2, 0, 0, 1]))))
}

#[test]
fn seat_heat_vent_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Driver heat/i").unwrap(), "missing {}; on screen: {:?}", "label:/Driver heat/i", app.screen().texts());
}
