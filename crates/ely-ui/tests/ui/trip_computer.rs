//! 1625 TripComputer: generated from compose; renders and answers its checks.

use ely_car::{trip_computer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trip_computer().distance(42.5).minutes(65).on_reset(move || said.set("reset".into())))))
}

#[test]
fn trip_computer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RESET TRIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reset").unwrap(), "missing {}; on screen: {:?}", "text:said:reset", app.screen().texts());
}
