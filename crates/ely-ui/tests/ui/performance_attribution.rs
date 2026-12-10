//! 0415 PerformanceAttribution: generated from compose; renders and answers its checks.

use ely_finance::{performance_attribution};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(performance_attribution().sectors(vec!["TECH".into()]).effects(vec![vec![12.0, 30.0, -2.0]]).total("+40 BP")))
}

#[test]
fn performance_attribution_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:+40 BP").unwrap(), "missing {}; on screen: {:?}", "text:+40 BP", app.screen().texts());
    assert!(app.screen().matches("text:TECH").unwrap(), "missing {}; on screen: {:?}", "text:TECH", app.screen().texts());
}
