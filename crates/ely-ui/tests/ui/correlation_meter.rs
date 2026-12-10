//! 1302 CorrelationMeter: generated from compose; renders and answers its checks.

use ely_audio::{correlation_meter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(correlation_meter().value(-0.4).level(0.6))))
}

#[test]
fn correlation_meter_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PHASE CORRELATION LOW").unwrap(), "missing {}; on screen: {:?}", "text:PHASE CORRELATION LOW", app.screen().texts());
}
