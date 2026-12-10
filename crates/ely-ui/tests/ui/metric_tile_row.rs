//! 1067 MetricTileRow: generated from compose; renders and answers its checks.

use ely_saas::{metric_tile_row};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(metric_tile_row().labels(vec!["MRR".into(), "Churn".into()]).values(vec!["48k".into(), "2.1%".into()]).on_period(move |i: &u32| said.set(format!("period {i}").into()))))
}

#[test]
fn metric_tile_row_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:30D").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:period 1").unwrap(), "missing {}; on screen: {:?}", "text:said:period 1", app.screen().texts());
}
