//! 2630 AccessPolicies: generated from compose; renders and answers its checks.

use ely_nsh_ai::{AccessPoliciesEvent, access_policies};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(access_policies().roles(vec!["Admin".into(), "Viewer".into()]).members(vec!["2".into(), "14".into()]).permissions(vec!["Deploy".into()]).granted(vec![vec!["Deploy".into()], vec![]]).on_save(move |e: &AccessPoliciesEvent| { let AccessPoliciesEvent::Save(r, p) = e; said.set(format!("save {r} {}", p.len()).into()) }))))
}

#[test]
fn access_policies_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE POLICY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:save 0 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AX_PERMISSIONS".into(), "QV0S0".into()), ("AX_ROLES".into(), "QV1S0".into()), ("AX_SAVE".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(access_policies().roles(vec!["Admin".into(), "Viewer".into()]).members(vec!["2".into(), "14".into()]).permissions(vec!["Deploy".into()]).granted(vec![vec!["Deploy".into()], vec![]]).on_save(move |e: &AccessPoliciesEvent| { let AccessPoliciesEvent::Save(r, p) = e; said.set(format!("save {r} {}", p.len()).into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(access_policies().roles(vec!["Admin".into(), "Viewer".into()]).members(vec!["2".into(), "14".into()]).permissions(vec!["Deploy".into()]).granted(vec![vec!["Deploy".into()], vec![]]).on_save(move |e: &AccessPoliciesEvent| { let AccessPoliciesEvent::Save(r, p) = e; said.set(format!("save {r} {}", p.len()).into()) }))))
}

#[test]
fn access_policies_overrides_copy() {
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
