//! 1197 MetricsExplorer: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{metrics_explorer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(metrics_explorer().metrics(vec!["cpu".into()]).ticks(vec!["1".into(), "2".into()]).values(vec![vec![10.0, 30.0]]).units(vec!["%".into()]))))
}

#[test]
fn metrics_explorer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:20.0 %").unwrap(), "missing {}; on screen: {:?}", "text:20.0 %", app.screen().texts());
    assert!(app.screen().matches("text:30.0 %").unwrap(), "missing {}; on screen: {:?}", "text:30.0 %", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ME_METRIC".into(), "QV0S0".into()), ("ME_PICK".into(), "QV1S0".into()), ("ME_RANGE".into(), "QV2S0".into()), ("ME_RANGES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("ME_STATS".into(), "QV4S0".into()), ("ME_STAT_NAMES".into(), "QV5S0 | QV5S1 | QV5S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(metrics_explorer().metrics(vec!["cpu".into()]).ticks(vec!["1".into(), "2".into()]).values(vec![vec![10.0, 30.0]]).units(vec!["%".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(metrics_explorer().metrics(vec!["cpu".into()]).ticks(vec!["1".into(), "2".into()]).values(vec![vec![10.0, 30.0]]).units(vec!["%".into()]))))
}

#[test]
fn metrics_explorer_overrides_copy() {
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
