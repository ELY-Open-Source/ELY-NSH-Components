//! 1103 PlanComparison: generated from compose; renders and answers its checks.

use ely_nsh_saas::{plan_comparison};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(plan_comparison().plans(vec!["Free".into(), "Pro".into()]).areas(vec!["Security".into()]).features(vec!["SSO".into()]).members(vec![0]).values(vec![vec!["–".into(), "Yes".into()]]).on_select(move |i: &u32| said.set(format!("feature {i}").into())))))
}

#[test]
fn plan_comparison_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SECURITY").unwrap(), "missing {}; on screen: {:?}", "text:SECURITY", app.screen().texts());
    app.press("text:SSO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:feature 0").unwrap(), "missing {}; on screen: {:?}", "text:said:feature 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PC_ALL".into(), "QV0S0".into()), ("PC_AREAS".into(), "QV1S0".into()), ("PC_FEATURE".into(), "QV2S0".into()), ("PC_LABEL".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(plan_comparison().plans(vec!["Free".into(), "Pro".into()]).areas(vec!["Security".into()]).features(vec!["SSO".into()]).members(vec![0]).values(vec![vec!["–".into(), "Yes".into()]]).on_select(move |i: &u32| said.set(format!("feature {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(plan_comparison().plans(vec!["Free".into(), "Pro".into()]).areas(vec!["Security".into()]).features(vec!["SSO".into()]).members(vec![0]).values(vec![vec!["–".into(), "Yes".into()]]).on_select(move |i: &u32| said.set(format!("feature {i}").into())))))
}

#[test]
fn plan_comparison_overrides_copy() {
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
