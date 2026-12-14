//! 1196 DeployFrequencyChart: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{deploy_frequency_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(deploy_frequency_chart().weeks(vec!["W1".into()]).environments(vec!["Prod".into()]).counts(vec![vec![14.0]]).previous(1.0)))
}

#[test]
fn deploy_frequency_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:2.0/day").unwrap(), "missing {}; on screen: {:?}", "text:2.0/day", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DF_DAILY".into(), "QV0S0".into()), ("DF_DOWN".into(), "QV1S0 {delta}".into()), ("DF_LABEL".into(), "QV2S0".into()), ("DF_PERIOD".into(), "QV3S0".into()), ("DF_PER_DAY".into(), "QV4S0 {n}".into()), ("DF_UNIT".into(), "QV5S0".into()), ("DF_UP".into(), "QV6S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(deploy_frequency_chart().weeks(vec!["W1".into()]).environments(vec!["Prod".into()]).counts(vec![vec![14.0]]).previous(1.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(deploy_frequency_chart().weeks(vec!["W1".into()]).environments(vec!["Prod".into()]).counts(vec![vec![14.0]]).previous(1.0)))
}

#[test]
fn deploy_frequency_chart_overrides_copy() {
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
