//! 1505 ThermostatDial: generated from compose; renders and answers its checks.

use ely_home::{thermostat_dial};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(thermostat_dial().target(21.0).current("19.5").mode(0))))
}

#[test]
fn thermostat_dial_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/19.5/").unwrap(), "missing {}; on screen: {:?}", "label:/19.5/", app.screen().texts());
}
