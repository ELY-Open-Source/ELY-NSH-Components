//! 1690 ParkingAssist: generated from compose; renders and answers its checks.

use ely_car::{parking_assist};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parking_assist().front(0.2).rear(0.9).nearest(25.0))))
}

#[test]
fn parking_assist_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Stop now").unwrap(), "missing {}; on screen: {:?}", "text:Stop now", app.screen().texts());
}
