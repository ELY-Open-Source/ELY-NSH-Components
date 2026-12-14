//! 1002 DifferentiationGroups: generated from compose; renders and answers its checks.

use ely_nsh_education::{differentiation_groups};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(differentiation_groups().students(vec!["Omar".into(), "Lina".into()]).groups(vec![0, 2]).on_regroup(move || said.set("regroup".into()))))
}

#[test]
fn differentiation_groups_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:AUTO-GROUP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:regroup").unwrap(), "missing {}; on screen: {:?}", "text:said:regroup", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DG_CHART".into(), "QV0S0".into()), ("DG_EMPTY".into(), "QV1S0".into()), ("DG_GROUPS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("DG_LABEL".into(), "QV3S0".into()), ("DG_REGROUP".into(), "QV4S0".into()), ("DG_SERIES".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("DG_SHIFT".into(), "QV6S0 {card} {column}".into()), ("DG_UNITS".into(), "QV7S0 | QV7S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(differentiation_groups().students(vec!["Omar".into(), "Lina".into()]).groups(vec![0, 2]).on_regroup(move || said.set("regroup".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(differentiation_groups().students(vec!["Omar".into(), "Lina".into()]).groups(vec![0, 2]).on_regroup(move || said.set("regroup".into()))))
}

#[test]
fn differentiation_groups_overrides_copy() {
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
