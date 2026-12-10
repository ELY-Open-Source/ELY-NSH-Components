//! 1565 AirQualityCard: generated from compose; renders and answers its checks.

use ely_home::{air_quality_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(air_quality_card().index("AQI 32").band("Good"))))
}

#[test]
fn air_quality_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/good/i").unwrap(), "missing {}; on screen: {:?}", "text:/good/i", app.screen().texts());
}
