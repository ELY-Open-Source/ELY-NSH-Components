//! 2403 CompressorStation: generated from compose; renders and answers its checks.

use ely_energy::{compressor_station};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(compressor_station().readings(vec!["48.2 bar".into()]).units(vec!["C-1".into()]).states(vec![0]))))
}

#[test]
fn compressor_station_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^48.2 bar$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^48.2 bar$/i", app.screen().texts());
    assert!(app.screen().matches("label:/C-1/i").unwrap(), "missing {}; on screen: {:?}", "label:/C-1/i", app.screen().texts());
}
