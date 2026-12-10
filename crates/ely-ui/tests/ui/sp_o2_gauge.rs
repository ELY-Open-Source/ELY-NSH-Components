//! 0918 SpO2Gauge: generated from compose; renders and answers its checks.

use ely_medical::{sp_o2_gauge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sp_o2_gauge().value(88.0).pulse(96.0).alarm(90.0)))
}

#[test]
fn sp_o2_gauge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Rest, recheck sensor placement, and seek medical advice if below 92%.").unwrap(), "missing {}; on screen: {:?}", "text:Rest, recheck sensor placement, and seek medical advice if below 92%.", app.screen().texts());
}
