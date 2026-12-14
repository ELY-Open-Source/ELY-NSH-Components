//! 1232 IndexAdvisor: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{index_advisor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(index_advisor().targets(vec!["orders(user_id)".into(), "users(email)".into()]).reasons(vec!["Scan".into(), "Lookup".into()]).gains(vec![40.0, 12.0]).statements(vec!["CREATE INDEX a".into(), "CREATE INDEX b".into()]).on_create(move |i: &u32| said.set(format!("make {i}").into())))))
}

#[test]
fn index_advisor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CREATE INDEX >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:make 1").unwrap(), "missing {}; on screen: {:?}", "text:said:make 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IA_CREATE".into(), "QV0S0".into()), ("IA_GAIN".into(), "QV1S0 {n}".into()), ("IA_STATS".into(), "QV2S0".into()), ("IA_STAT_NAMES".into(), "QV3S0 | QV3S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(index_advisor().targets(vec!["orders(user_id)".into(), "users(email)".into()]).reasons(vec!["Scan".into(), "Lookup".into()]).gains(vec![40.0, 12.0]).statements(vec!["CREATE INDEX a".into(), "CREATE INDEX b".into()]).on_create(move |i: &u32| said.set(format!("make {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(index_advisor().targets(vec!["orders(user_id)".into(), "users(email)".into()]).reasons(vec!["Scan".into(), "Lookup".into()]).gains(vec![40.0, 12.0]).statements(vec!["CREATE INDEX a".into(), "CREATE INDEX b".into()]).on_create(move |i: &u32| said.set(format!("make {i}").into())))))
}

#[test]
fn index_advisor_overrides_copy() {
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
