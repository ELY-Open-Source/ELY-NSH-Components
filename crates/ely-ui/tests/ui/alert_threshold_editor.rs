//! 0927 AlertThresholdEditor: generated from compose; renders and answers its checks.

use ely_medical::{AlertThresholdEditorEvent, alert_threshold_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(alert_threshold_editor().metrics(vec!["HR".into()]).bounds(vec![vec![30.0, 200.0, 1.0]]).lows(vec![50.0]).highs(vec![120.0]).units(vec!["bpm".into()]).on_save(move |e: &AlertThresholdEditorEvent| { let AlertThresholdEditorEvent::Save(m, l, h, n) = e; said.set(format!("save {m} {l} {h} {n}").into()) })))
}

#[test]
fn alert_threshold_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE LIMITS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 0 50 120 true").unwrap(), "missing {}; on screen: {:?}", "text:said:save 0 50 120 true", app.screen().texts());
}
