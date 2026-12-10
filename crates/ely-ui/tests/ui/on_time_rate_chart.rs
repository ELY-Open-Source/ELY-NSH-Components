//! 0798 OnTimeRateChart: generated from compose; renders and answers its checks.

use ely_logistics::{on_time_rate_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(on_time_rate_chart().weeks(vec!["W1".into(), "W2".into()]).carriers(vec!["NORDPOST".into()]).rates(vec![vec![94.0, 96.0]]).overall(95.0)))
}

#[test]
fn on_time_rate_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NORDPOST").unwrap(), "missing {}; on screen: {:?}", "text:NORDPOST", app.screen().texts());
}
