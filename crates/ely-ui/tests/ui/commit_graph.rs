//! 1164 CommitGraph: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{commit_graph};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(commit_graph().branches(vec!["main".into(), "dev".into()]).lanes(vec![0, 1, 0]).messages(vec!["Init".into(), "Try".into(), "Merge".into()]).on_select(move |i: &u32| said.set(format!("pick {i}").into())))))
}

#[test]
fn commit_graph_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MERGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 2").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CG_COMMITS".into(), "QV0S0".into()), ("CG_LABEL".into(), "QV1S0".into()), ("CG_NONE".into(), "QV2S0".into()), ("CG_UNITS".into(), "QV3S0 | QV3S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(commit_graph().branches(vec!["main".into(), "dev".into()]).lanes(vec![0, 1, 0]).messages(vec!["Init".into(), "Try".into(), "Merge".into()]).on_select(move |i: &u32| said.set(format!("pick {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(commit_graph().branches(vec!["main".into(), "dev".into()]).lanes(vec![0, 1, 0]).messages(vec!["Init".into(), "Try".into(), "Merge".into()]).on_select(move |i: &u32| said.set(format!("pick {i}").into())))))
}

#[test]
fn commit_graph_overrides_copy() {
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
