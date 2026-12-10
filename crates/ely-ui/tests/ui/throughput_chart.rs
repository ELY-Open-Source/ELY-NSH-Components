//! 0807 ThroughputChart: generated from compose; renders and answers its checks.

use ely_logistics::{throughput_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(throughput_chart().hours(vec!["08".into(), "09".into()]).shifts(vec!["EARLY".into()]).units(vec![vec![410.0, 520.0]])))
}

#[test]
fn throughput_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:520").unwrap(), "missing {}; on screen: {:?}", "text:520", app.screen().texts());
}
