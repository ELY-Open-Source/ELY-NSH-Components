//! 2635 TraceExplorer: generated from compose; renders and answers its checks.

use ely_ai::{trace_explorer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trace_explorer().spans(vec!["agent.run".into(), "llm.call".into()]).starts(vec![1, 2]).durations(vec![40, 12]).attributes(vec!["{}".into(), "{\"model\": \"Atlas\"}".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn trace_explorer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/llm\\.call/i").unwrap(), "missing {}; on screen: {:?}", "text:/llm\\.call/i", app.screen().texts());
}
