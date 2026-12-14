//! 2595 TokenUsageChart: generated from compose; renders and answers its checks.

use ely_nsh_ai::{token_usage_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(token_usage_chart().days(vec!["Mon".into()]).input(vec![120.0]).output(vec![30.0]).on_range(move |i: &u32| said.set(format!("range {i}").into())))))
}

#[test]
fn token_usage_chart_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:150").unwrap(), "missing {}; on screen: {:?}", "text:150", app.screen().texts());
    app.press("text:30 DAYS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:range 1").unwrap(), "missing {}; on screen: {:?}", "text:said:range 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TU_CHART".into(), "QV0S0".into()), ("TU_K".into(), "QV1S0".into()), ("TU_RANGE".into(), "QV2S0".into()), ("TU_RANGES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("TU_SERIES".into(), "QV4S0 | QV4S1".into()), ("TU_TOTAL".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(token_usage_chart().days(vec!["Mon".into()]).input(vec![120.0]).output(vec![30.0]).on_range(move |i: &u32| said.set(format!("range {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(token_usage_chart().days(vec!["Mon".into()]).input(vec![120.0]).output(vec![30.0]).on_range(move |i: &u32| said.set(format!("range {i}").into())))))
}

#[test]
fn token_usage_chart_overrides_copy() {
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
