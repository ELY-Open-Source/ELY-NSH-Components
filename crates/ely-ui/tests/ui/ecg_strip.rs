//! 0887 EcgStrip: generated from compose; renders and answers its checks.

use ely_medical::{ecg_strip};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ecg_strip().beat(vec![0.0, 0.1, -0.2, 1.0, -0.4, 0.0, 0.3, 0.0]).rate(72.0).intervals(vec!["160 ms".into()]).leads(vec!["I".into(), "II".into()])))
}

#[test]
fn ecg_strip_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:160 MS").unwrap(), "missing {}; on screen: {:?}", "text:160 MS", app.screen().texts());
}
