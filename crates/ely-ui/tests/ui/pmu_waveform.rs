//! 2313 PmuWaveform: generated from compose; renders and answers its checks.

use ely_energy::{pmu_waveform};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pmu_waveform().samples(vec![0.0, 1.0, 0.0, -1.0]).readings(vec!["V 231.4 kV".into(), "A -12.6 DEG".into()]))))
}

#[test]
fn pmu_waveform_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/231.4/").unwrap(), "missing {}; on screen: {:?}", "label:/231.4/", app.screen().texts());
}
