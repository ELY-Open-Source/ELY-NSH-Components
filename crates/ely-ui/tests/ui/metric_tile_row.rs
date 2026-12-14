//! 1067 MetricTileRow: generated from compose; renders and answers its checks.

use ely_nsh_saas::{metric_tile_row};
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

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MR_DOWN".into(), "QV0S0 {delta}".into()), ("MR_PERIOD".into(), "QV1S0".into()), ("MR_PERIODS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("MR_UP".into(), "QV3S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(metric_tile_row().labels(vec!["MRR".into(), "Churn".into()]).values(vec!["48k".into(), "2.1%".into()]).on_period(move |i: &u32| said.set(format!("period {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(metric_tile_row().labels(vec!["MRR".into(), "Churn".into()]).values(vec!["48k".into(), "2.1%".into()]).on_period(move |i: &u32| said.set(format!("period {i}").into()))))
}

#[test]
fn metric_tile_row_overrides_copy() {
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
