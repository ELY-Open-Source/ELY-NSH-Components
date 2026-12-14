//! 0815 DwellTimeHistogram: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{dwell_time_histogram};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dwell_time_histogram().buckets(vec!["0-2".into()]).counts(vec![14.0]).values(vec!["3.4 H".into(), "12%".into()])))
}

#[test]
fn dwell_time_histogram_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:3.4 H").unwrap(), "missing {}; on screen: {:?}", "text:3.4 H", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DH_CHART".into(), "QV0S0".into()), ("DH_NAMES".into(), "QV1S0 | QV1S1".into()), ("DH_READINGS".into(), "QV2S0".into()), ("DH_SERIES".into(), "QV3S0".into()), ("DH_UNIT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dwell_time_histogram().buckets(vec!["0-2".into()]).counts(vec![14.0]).values(vec!["3.4 H".into(), "12%".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dwell_time_histogram().buckets(vec!["0-2".into()]).counts(vec![14.0]).values(vec!["3.4 H".into(), "12%".into()])))
}

#[test]
fn dwell_time_histogram_overrides_copy() {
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
