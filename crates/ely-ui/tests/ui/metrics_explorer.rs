//! 1197 MetricsExplorer: generated from compose; renders and answers its checks.

use ely_devtools::{metrics_explorer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(metrics_explorer().metrics(vec!["cpu".into()]).ticks(vec!["1".into(), "2".into()]).values(vec![vec![10.0, 30.0]]).units(vec!["%".into()]))))
}

#[test]
fn metrics_explorer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:20.0 %").unwrap(), "missing {}; on screen: {:?}", "text:20.0 %", app.screen().texts());
    assert!(app.screen().matches("text:30.0 %").unwrap(), "missing {}; on screen: {:?}", "text:30.0 %", app.screen().texts());
}
