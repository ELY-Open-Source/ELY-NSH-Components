//! 2607 ConditionNode: generated from compose; renders and answers its checks.

use ely_nsh_ai::{condition_node};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(condition_node().fields(vec!["score".into()]).result(1))))
}

#[test]
fn condition_node_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/True branch Taken/i").unwrap(), "missing {}; on screen: {:?}", "label:/True branch Taken/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CO_ADD".into(), "QV0S0".into()), ("CO_FALSE".into(), "QV1S0".into()), ("CO_HINT".into(), "QV2S0".into()), ("CO_IDLE".into(), "QV3S0".into()), ("CO_JOINS".into(), "QV4S0 | QV4S1".into()), ("CO_OPERATORS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("CO_PREVIEW".into(), "QV6S0".into()), ("CO_REMOVE".into(), "QV7S0 {n}".into()), ("CO_TAKEN".into(), "QV8S0".into()), ("CO_TITLE".into(), "QV9S0".into()), ("CO_TRUE".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(condition_node().fields(vec!["score".into()]).result(1))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(condition_node().fields(vec!["score".into()]).result(1))))
}

#[test]
fn condition_node_overrides_copy() {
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
