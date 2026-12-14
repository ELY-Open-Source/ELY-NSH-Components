//! 1187 DeploymentTimeline: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{deployment_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(deployment_timeline().environments(vec!["Staging".into(), "Prod".into()]).versions(vec!["v1".into(), "v2".into()]).targets(vec![0, 1]).times(vec!["1d".into(), "2h".into()]).authors(vec!["Ada".into(), "Lin".into()]).minutes(vec![3.0, 4.0]))))
}

#[test]
fn deployment_timeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PROD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Lin").unwrap(), "missing {}; on screen: {:?}", "text:Lin", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DT_CHOSEN".into(), "QV0S0".into()), ("DT_ENV".into(), "QV1S0".into()), ("DT_LABEL".into(), "QV2S0".into()), ("DT_LIVE".into(), "QV3S0".into()), ("DT_MINUTES".into(), "QV4S0 {n}".into()), ("DT_TERMS".into(), "QV5S0 | QV5S1 | QV5S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(deployment_timeline().environments(vec!["Staging".into(), "Prod".into()]).versions(vec!["v1".into(), "v2".into()]).targets(vec![0, 1]).times(vec!["1d".into(), "2h".into()]).authors(vec!["Ada".into(), "Lin".into()]).minutes(vec![3.0, 4.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(deployment_timeline().environments(vec!["Staging".into(), "Prod".into()]).versions(vec!["v1".into(), "v2".into()]).targets(vec![0, 1]).times(vec!["1d".into(), "2h".into()]).authors(vec!["Ada".into(), "Lin".into()]).minutes(vec![3.0, 4.0]))))
}

#[test]
fn deployment_timeline_overrides_copy() {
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
