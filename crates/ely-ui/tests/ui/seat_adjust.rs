//! 1120 SeatAdjust: generated from compose; renders and answers its checks.

use ely_saas::{seat_adjust};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(seat_adjust().seats(10).used(8).price(12.0).currency("USD")))
}

#[test]
fn seat_adjust_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:120.00 USD").unwrap(), "missing {}; on screen: {:?}", "text:120.00 USD", app.screen().texts());
    assert!(app.screen().matches("text:12.00 USD").unwrap(), "missing {}; on screen: {:?}", "text:12.00 USD", app.screen().texts());
}
