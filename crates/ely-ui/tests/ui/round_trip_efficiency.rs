//! 2351 RoundTripEfficiency: generated from compose; renders and answers its checks.

use ely_energy::{round_trip_efficiency};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(round_trip_efficiency().efficiency(87.4))))
}

#[test]
fn round_trip_efficiency_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/87.4/").unwrap(), "missing {}; on screen: {:?}", "label:/87.4/", app.screen().texts());
}
