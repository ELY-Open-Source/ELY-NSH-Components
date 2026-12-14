//! 0864 WardRoundList: generated from compose; renders and answers its checks.

use ely_nsh_medical::{ward_round_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ward_round_list().patients(vec!["4A-01 Lie".into(), "4A-02 Berg".into()]).issues(vec!["Fever".into(), "Pain".into()]).acuity(vec![1, 3])))
}

#[test]
fn ward_round_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:4A-02 BERG").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:4A-01 LIE").unwrap(), "missing {}; on screen: {:?}", "text:4A-01 LIE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WL_LEFT".into(), "QV0S0 {n}".into()), ("WL_ORDER".into(), "QV1S0".into()), ("WL_ORDERS".into(), "QV2S0 | QV2S1".into()), ("WL_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ward_round_list().patients(vec!["4A-01 Lie".into(), "4A-02 Berg".into()]).issues(vec!["Fever".into(), "Pain".into()]).acuity(vec![1, 3])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ward_round_list().patients(vec!["4A-01 Lie".into(), "4A-02 Berg".into()]).issues(vec!["Fever".into(), "Pain".into()]).acuity(vec![1, 3])))
}

#[test]
fn ward_round_list_overrides_copy() {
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
