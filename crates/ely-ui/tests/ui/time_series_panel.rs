//! 1198 TimeSeriesPanel: generated from compose; renders and answers its checks.

use ely_devtools::{time_series_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(time_series_panel().title("Latency").series(vec!["p50".into(), "p95".into()]).ticks(vec!["1".into(), "2".into()]).values(vec![vec![10.0, 12.0], vec![30.0, 40.0]]).unit("ms"))))
}

#[test]
fn time_series_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:12.0 ms").unwrap(), "missing {}; on screen: {:?}", "text:12.0 ms", app.screen().texts());
    app.press("text:P50").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:40.0 ms").unwrap(), "missing {}; on screen: {:?}", "text:40.0 ms", app.screen().texts());
}
