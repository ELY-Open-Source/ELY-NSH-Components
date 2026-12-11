//! 2594 LatencyHistogram: generated from compose; renders and answers its checks.

use ely_ai::{latency_histogram};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(latency_histogram().samples(vec![100.0, 120.0, 140.0, 900.0]))))
}

#[test]
fn latency_histogram_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Latency percentiles/i").unwrap(), "missing {}; on screen: {:?}", "label:/Latency percentiles/i", app.screen().texts());
}
