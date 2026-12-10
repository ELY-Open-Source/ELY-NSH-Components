//! 1066 MetricTile: generated from compose; renders and answers its checks.

use ely_saas::{metric_tile};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(metric_tile().label("MRR").value("48.2k").delta("+4.2%").period("vs last month").trend(vec![1.0, 2.0]).note("Monthly recurring revenue")))
}

#[test]
fn metric_tile_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/48\\.2/i").unwrap(), "missing {}; on screen: {:?}", "text:/48\\.2/i", app.screen().texts());
    app.press("text:METRIC DEFINITION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Monthly recurring revenue").unwrap(), "missing {}; on screen: {:?}", "text:Monthly recurring revenue", app.screen().texts());
}
