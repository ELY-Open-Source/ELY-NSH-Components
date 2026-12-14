//! 1181 StepDurationBar: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{step_duration_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(step_duration_bar().steps(vec!["Build".into(), "Test".into()]).seconds(vec![40, 20])))
}

#[test]
fn step_duration_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:60s").unwrap(), "missing {}; on screen: {:?}", "text:60s", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SD_BAR".into(), "QV0S0 {task} {start} {end}".into()), ("SD_LABEL".into(), "QV1S0".into()), ("SD_MARKS".into(), "QV2S0 | QV2S1 {n}".into()), ("SD_SECONDS".into(), "QV3S0 {n}".into()), ("SD_TOTAL".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(step_duration_bar().steps(vec!["Build".into(), "Test".into()]).seconds(vec![40, 20])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(step_duration_bar().steps(vec!["Build".into(), "Test".into()]).seconds(vec![40, 20])))
}

#[test]
fn step_duration_bar_overrides_copy() {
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
