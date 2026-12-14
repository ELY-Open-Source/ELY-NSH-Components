//! 2621 WorkflowAnalytics: generated from compose; renders and answers its checks.

use ely_nsh_ai::{workflow_analytics};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(workflow_analytics().figures(vec!["1,240".into(), "97%".into(), "4.1 s".into(), "$18".into()]).days(vec!["Mon".into()]).runs(vec![180.0]).nodes(vec!["Fetch".into()]).failures(vec![12.0]))))
}

#[test]
fn workflow_analytics_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:97%").unwrap(), "missing {}; on screen: {:?}", "text:97%", app.screen().texts());
    assert!(app.screen().matches("text:$18").unwrap(), "missing {}; on screen: {:?}", "text:$18", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WA_FAILS".into(), "QV0S0".into()), ("WA_FAIL_SERIES".into(), "QV1S0".into()), ("WA_FAIL_UNIT".into(), "QV2S0".into()), ("WA_RUNS".into(), "QV3S0".into()), ("WA_RUN_SERIES".into(), "QV4S0".into()), ("WA_RUN_UNIT".into(), "QV5S0".into()), ("WA_TERMS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("WA_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(workflow_analytics().figures(vec!["1,240".into(), "97%".into(), "4.1 s".into(), "$18".into()]).days(vec!["Mon".into()]).runs(vec![180.0]).nodes(vec!["Fetch".into()]).failures(vec![12.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(workflow_analytics().figures(vec!["1,240".into(), "97%".into(), "4.1 s".into(), "$18".into()]).days(vec!["Mon".into()]).runs(vec![180.0]).nodes(vec!["Fetch".into()]).failures(vec![12.0]))))
}

#[test]
fn workflow_analytics_overrides_copy() {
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
