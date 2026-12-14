//! 1086 PermissionMatrix: generated from compose; renders and answers its checks.

use ely_nsh_saas::{permission_matrix};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(permission_matrix().roles(vec!["Admin".into(), "Member".into()]).permissions(vec!["Billing".into()]).grants(vec![vec![0]]).on_toggle(move |e: &ely_nsh_saas::PermissionMatrixEvent| { let ely_nsh_saas::PermissionMatrixEvent::Toggle(p, r, on) = e; said.set(format!("{p} {r} {on}").into()) })))
}

#[test]
fn permission_matrix_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Billing").unwrap(), "missing {}; on screen: {:?}", "text:Billing", app.screen().texts());
    app.press("text:BILLING FOR MEMBER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:0 1 true").unwrap(), "missing {}; on screen: {:?}", "text:said:0 1 true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PM_CELL".into(), "QV0S0 {permission} {role}".into()), ("PM_CORNER".into(), "QV1S0".into()), ("PM_TITLE".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(permission_matrix().roles(vec!["Admin".into(), "Member".into()]).permissions(vec!["Billing".into()]).grants(vec![vec![0]]).on_toggle(move |e: &ely_nsh_saas::PermissionMatrixEvent| { let ely_nsh_saas::PermissionMatrixEvent::Toggle(p, r, on) = e; said.set(format!("{p} {r} {on}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(permission_matrix().roles(vec!["Admin".into(), "Member".into()]).permissions(vec!["Billing".into()]).grants(vec![vec![0]]).on_toggle(move |e: &ely_nsh_saas::PermissionMatrixEvent| { let ely_nsh_saas::PermissionMatrixEvent::Toggle(p, r, on) = e; said.set(format!("{p} {r} {on}").into()) })))
}

#[test]
fn permission_matrix_overrides_copy() {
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
