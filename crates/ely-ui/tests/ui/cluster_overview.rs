//! 1238 ClusterOverview: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{cluster_overview};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(cluster_overview().version("1.31").nodes(vec!["node-a".into(), "node-b".into()]).cpu(vec![40.0, 60.0]).memory(vec![50.0, 70.0]).pods(vec![30.0, 90.0]))))
}

#[test]
fn cluster_overview_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1.31").unwrap(), "missing {}; on screen: {:?}", "text:1.31", app.screen().texts());
    assert!(app.screen().matches("text:/node-b/i").unwrap(), "missing {}; on screen: {:?}", "text:/node-b/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CL_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("CL_CPU".into(), "QV1S0".into()), ("CL_GRID".into(), "QV2S0".into()), ("CL_LEGEND".into(), "QV3S0 | QV3S1".into()), ("CL_MARKS".into(), "QV4S0 | QV4S1".into()), ("CL_MEMORY".into(), "QV5S0".into()), ("CL_STATS".into(), "QV6S0".into()), ("CL_STAT_NAMES".into(), "QV7S0 | QV7S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(cluster_overview().version("1.31").nodes(vec!["node-a".into(), "node-b".into()]).cpu(vec![40.0, 60.0]).memory(vec![50.0, 70.0]).pods(vec![30.0, 90.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(cluster_overview().version("1.31").nodes(vec!["node-a".into(), "node-b".into()]).cpu(vec![40.0, 60.0]).memory(vec![50.0, 70.0]).pods(vec![30.0, 90.0]))))
}

#[test]
fn cluster_overview_overrides_copy() {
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
