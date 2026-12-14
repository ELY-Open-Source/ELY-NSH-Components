//! 0927 AlertThresholdEditor: generated from compose; renders and answers its checks.

use ely_nsh_medical::{AlertThresholdEditorEvent, alert_threshold_editor};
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

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AT_FORMAT".into(), "QV0S0 {value} {unit}".into()), ("AT_HIGH".into(), "QV1S0".into()), ("AT_LIMITS".into(), "QV2S0".into()), ("AT_LOW".into(), "QV3S0".into()), ("AT_METRIC".into(), "QV4S0".into()), ("AT_NOTIFY".into(), "QV5S0".into()), ("AT_NOTIFY_HINT".into(), "QV6S0".into()), ("AT_OFF".into(), "QV7S0".into()), ("AT_ON".into(), "QV8S0".into()), ("AT_SAVE".into(), "QV9S0".into()), ("AT_TITLE".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(alert_threshold_editor().metrics(vec!["HR".into()]).bounds(vec![vec![30.0, 200.0, 1.0]]).lows(vec![50.0]).highs(vec![120.0]).units(vec!["bpm".into()]).on_save(move |e: &AlertThresholdEditorEvent| { let AlertThresholdEditorEvent::Save(m, l, h, n) = e; said.set(format!("save {m} {l} {h} {n}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(alert_threshold_editor().metrics(vec!["HR".into()]).bounds(vec![vec![30.0, 200.0, 1.0]]).lows(vec![50.0]).highs(vec![120.0]).units(vec!["bpm".into()]).on_save(move |e: &AlertThresholdEditorEvent| { let AlertThresholdEditorEvent::Save(m, l, h, n) = e; said.set(format!("save {m} {l} {h} {n}").into()) })))
}

#[test]
fn alert_threshold_editor_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
