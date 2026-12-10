//! 1201 TraceWaterfall: generated from compose; renders and answers its checks.

use ely_devtools::{trace_waterfall};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(trace_waterfall().spans(vec!["GET /".into(), "db".into()]).services(vec!["web".into(), "pg".into()]).starts(vec![0, 5]).durations(vec![40, 20]))))
}

#[test]
fn trace_waterfall_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:web").unwrap(), "missing {}; on screen: {:?}", "text:web", app.screen().texts());
}
