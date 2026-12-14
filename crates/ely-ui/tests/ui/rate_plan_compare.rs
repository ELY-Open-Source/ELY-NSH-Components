//! 2378 RatePlanCompare: generated from compose; renders and answers its checks.

use ely_nsh_energy::{rate_plan_compare};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rate_plan_compare().plans(vec!["Flat".into(), "Time of use".into()]).values(vec![vec!["$0.21".into(), "$0.34".into()]]).best(1))))
}

#[test]
fn rate_plan_compare_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$0.34").unwrap(), "missing {}; on screen: {:?}", "text:$0.34", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RP_BEST".into(), "QV0S0".into()), ("RP_FEATURES".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("RP_PLANS".into(), "QV2S0".into()), ("RP_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rate_plan_compare().plans(vec!["Flat".into(), "Time of use".into()]).values(vec![vec!["$0.21".into(), "$0.34".into()]]).best(1))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rate_plan_compare().plans(vec!["Flat".into(), "Time of use".into()]).values(vec![vec!["$0.21".into(), "$0.34".into()]]).best(1))))
}

#[test]
fn rate_plan_compare_overrides_copy() {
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
