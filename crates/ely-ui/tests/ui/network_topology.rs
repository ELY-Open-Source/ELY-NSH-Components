//! 1250 NetworkTopology: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{network_topology};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(network_topology().names(vec!["vpc-main".into(), "subnet-a".into(), "web-1".into()]).depths(vec![0, 1, 2]).cidrs(vec!["10.0.0.0/16".into(), "10.0.1.0/24".into(), "10.0.1.4".into()]).zones(vec!["".into(), "eu-1a".into(), "eu-1a".into()]).on_select(move |i: &u32| said.set(format!("row {i}").into())))))
}

#[test]
fn network_topology_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:10.0.0.0/16").unwrap(), "missing {}; on screen: {:?}", "text:10.0.0.0/16", app.screen().texts());
    assert!(app.screen().matches("text:10.0.1.4").unwrap(), "missing {}; on screen: {:?}", "text:10.0.1.4", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("NT_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("NT_KINDS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("NT_LABEL".into(), "QV2S0".into()), ("NT_STATS".into(), "QV3S0".into()), ("NT_STAT_NAMES".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("NT_TERMS".into(), "QV5S0 | QV5S1 | QV5S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(network_topology().names(vec!["vpc-main".into(), "subnet-a".into(), "web-1".into()]).depths(vec![0, 1, 2]).cidrs(vec!["10.0.0.0/16".into(), "10.0.1.0/24".into(), "10.0.1.4".into()]).zones(vec!["".into(), "eu-1a".into(), "eu-1a".into()]).on_select(move |i: &u32| said.set(format!("row {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(network_topology().names(vec!["vpc-main".into(), "subnet-a".into(), "web-1".into()]).depths(vec![0, 1, 2]).cidrs(vec!["10.0.0.0/16".into(), "10.0.1.0/24".into(), "10.0.1.4".into()]).zones(vec!["".into(), "eu-1a".into(), "eu-1a".into()]).on_select(move |i: &u32| said.set(format!("row {i}").into())))))
}

#[test]
fn network_topology_overrides_copy() {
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
