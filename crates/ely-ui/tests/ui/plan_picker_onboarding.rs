//! 1062 PlanPickerOnboarding: generated from compose; renders and answers its checks.

use ely_nsh_saas::{plan_picker_onboarding};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(plan_picker_onboarding().plans(vec!["Free".into(), "Pro".into()]).features(vec!["Seats".into()]).values(vec![vec!["1".into(), "10".into()]]).on_free(move || said.set("free".into())))))
}

#[test]
fn plan_picker_onboarding_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:START ON FREE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:free").unwrap(), "missing {}; on screen: {:?}", "text:said:free", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PP_BEST".into(), "QV0S0".into()), ("PP_CYCLE".into(), "QV1S0".into()), ("PP_CYCLES".into(), "QV2S0 | QV2S1".into()), ("PP_FREE".into(), "QV3S0".into()), ("PP_LABEL".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(plan_picker_onboarding().plans(vec!["Free".into(), "Pro".into()]).features(vec!["Seats".into()]).values(vec![vec!["1".into(), "10".into()]]).on_free(move || said.set("free".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(plan_picker_onboarding().plans(vec!["Free".into(), "Pro".into()]).features(vec!["Seats".into()]).values(vec![vec!["1".into(), "10".into()]]).on_free(move || said.set("free".into())))))
}

#[test]
fn plan_picker_onboarding_overrides_copy() {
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
