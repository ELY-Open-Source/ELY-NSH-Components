//! 1792 FlightStatus: generated from compose; renders and answers its checks.

use ely_travel::{flight_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(flight_status().flight("BA 117").status(1))))
}

#[test]
fn flight_status_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:DELAYED").unwrap(), "missing {}; on screen: {:?}", "text:DELAYED", app.screen().texts());
}
