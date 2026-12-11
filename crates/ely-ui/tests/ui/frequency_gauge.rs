//! 2303 FrequencyGauge: generated from compose; renders and answers its checks.

use ely_energy::{frequency_gauge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(frequency_gauge().hz(49.8).nominal(50.0))))
}

#[test]
fn frequency_gauge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Nominal band Out of band/i").unwrap(), "missing {}; on screen: {:?}", "label:/Nominal band Out of band/i", app.screen().texts());
}
