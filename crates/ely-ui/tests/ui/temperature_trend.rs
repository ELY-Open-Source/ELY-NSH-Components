//! 0919 TemperatureTrend: generated from compose; renders and answers its checks.

use ely_medical::{temperature_trend};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(temperature_trend().values(vec![37.2, 38.4])))
}

#[test]
fn temperature_trend_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Fever Fever detected").unwrap(), "missing {}; on screen: {:?}", "label:Fever Fever detected", app.screen().texts());
}
