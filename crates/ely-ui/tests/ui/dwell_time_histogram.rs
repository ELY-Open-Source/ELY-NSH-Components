//! 0815 DwellTimeHistogram: generated from compose; renders and answers its checks.

use ely_logistics::{dwell_time_histogram};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dwell_time_histogram().buckets(vec!["0-2".into()]).counts(vec![14.0]).values(vec!["3.4 H".into(), "12%".into()])))
}

#[test]
fn dwell_time_histogram_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:3.4 H").unwrap(), "missing {}; on screen: {:?}", "text:3.4 H", app.screen().texts());
}
