//! 1655 PresetStations: generated from compose; renders and answers its checks.

use ely_car::{preset_stations};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(preset_stations().stations(vec!["Jazz FM".into()]))))
}

#[test]
fn preset_stations_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Preset stations/i").unwrap(), "missing {}; on screen: {:?}", "label:/Preset stations/i", app.screen().texts());
}
