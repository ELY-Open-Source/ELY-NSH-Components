//! 1054 WorkspaceCreate: generated from compose; renders and answers its checks.

use ely_nsh_saas::{workspace_create};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(workspace_create().domain(".acme.app").sizes(vec!["Just me".into(), "2–10".into()]).on_create(move |e: &ely_nsh_saas::WorkspaceCreateEvent| { let ely_nsh_saas::WorkspaceCreateEvent::Create(_, _, t) = e; said.set(format!("team {t}").into()) }))))
}

#[test]
fn workspace_create_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:2–10").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CREATE WORKSPACE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:team 1").unwrap(), "missing {}; on screen: {:?}", "text:said:team 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WC_CREATE".into(), "QV0S0".into()), ("WC_NAME".into(), "QV1S0".into()), ("WC_NAME_HINT".into(), "QV2S0".into()), ("WC_NOTE".into(), "QV3S0".into()), ("WC_TEAM".into(), "QV4S0".into()), ("WC_TITLE".into(), "QV5S0".into()), ("WC_URL".into(), "QV6S0".into()), ("WC_URL_HINT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(workspace_create().domain(".acme.app").sizes(vec!["Just me".into(), "2–10".into()]).on_create(move |e: &ely_nsh_saas::WorkspaceCreateEvent| { let ely_nsh_saas::WorkspaceCreateEvent::Create(_, _, t) = e; said.set(format!("team {t}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(workspace_create().domain(".acme.app").sizes(vec!["Just me".into(), "2–10".into()]).on_create(move |e: &ely_nsh_saas::WorkspaceCreateEvent| { let ely_nsh_saas::WorkspaceCreateEvent::Create(_, _, t) = e; said.set(format!("team {t}").into()) }))))
}

#[test]
fn workspace_create_overrides_copy() {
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
