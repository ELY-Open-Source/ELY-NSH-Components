//! 0869 GrowthChart: generated from compose; renders and answers its checks.

use ely_nsh_medical::{growth_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(growth_chart().ages(vec!["0".into(), "6".into()]).curves(vec![vec![46.0, 63.0], vec![50.0, 67.0], vec![54.0, 71.0]]).child(vec![49.0, 66.0]).unit("cm").percentile(42.0)))
}

#[test]
fn growth_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Current percentile 42 th").unwrap(), "missing {}; on screen: {:?}", "label:Current percentile 42 th", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GC_CHART".into(), "QV0S0".into()), ("GC_PERCENTILE".into(), "QV1S0".into()), ("GC_SERIES".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("GC_TH".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(growth_chart().ages(vec!["0".into(), "6".into()]).curves(vec![vec![46.0, 63.0], vec![50.0, 67.0], vec![54.0, 71.0]]).child(vec![49.0, 66.0]).unit("cm").percentile(42.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(growth_chart().ages(vec!["0".into(), "6".into()]).curves(vec![vec![46.0, 63.0], vec![50.0, 67.0], vec![54.0, 71.0]]).child(vec![49.0, 66.0]).unit("cm").percentile(42.0)))
}

#[test]
fn growth_chart_overrides_copy() {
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
