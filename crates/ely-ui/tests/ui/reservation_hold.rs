//! 1776 ReservationHold: generated from compose; renders and answers its checks.

use ely_travel::{reservation_hold};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reservation_hold().vehicle("Bike 4471").on_extend(move || said.set("extend".into())))))
}

#[test]
fn reservation_hold_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EXTEND").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:extend").unwrap(), "missing {}; on screen: {:?}", "text:said:extend", app.screen().texts());
}
