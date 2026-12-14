//! 1112 UsageBreakdown: generated from compose; renders and answers its checks.

use ely_nsh_saas::{usage_breakdown};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(usage_breakdown().items(vec!["Seats".into(), "Storage".into()]).values(vec![300.0, 100.0]).currency("USD").on_select(move |i: &u32| said.set(format!("line {i}").into()))))
}

#[test]
fn usage_breakdown_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:25%").unwrap(), "missing {}; on screen: {:?}", "text:25%", app.screen().texts());
    app.press("text:Storage").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:line 1").unwrap(), "missing {}; on screen: {:?}", "text:said:line 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("UB_CHART".into(), "QV0S0".into()), ("UB_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("UB_EMPTY".into(), "QV2S0".into()), ("UB_LABEL".into(), "QV3S0".into()), ("UB_SORT".into(), "QV4S0 {column}".into()), ("UB_TOTAL".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(usage_breakdown().items(vec!["Seats".into(), "Storage".into()]).values(vec![300.0, 100.0]).currency("USD").on_select(move |i: &u32| said.set(format!("line {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(usage_breakdown().items(vec!["Seats".into(), "Storage".into()]).values(vec![300.0, 100.0]).currency("USD").on_select(move |i: &u32| said.set(format!("line {i}").into()))))
}

#[test]
fn usage_breakdown_overrides_copy() {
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
