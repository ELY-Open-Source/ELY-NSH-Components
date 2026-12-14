//! 2438 CaseLifecycle: generated from compose; renders and answers its checks.

use ely_nsh_gov::{case_lifecycle};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(case_lifecycle().case("Case 20412").times(vec!["Dec 2 09:10".into()]).current(2).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn case_lifecycle_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Case 20412$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Case 20412$/i", app.screen().texts());
    app.press("text:REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CL_DONE".into(), "QV0S0 {step}".into()), ("CL_FORMAT".into(), "QV1S0 {value}".into()), ("CL_LOOP".into(), "QV2S0".into()), ("CL_META".into(), "QV3S0".into()), ("CL_STAGES".into(), "QV4S0".into()), ("CL_STEP".into(), "QV5S0 {n} {total} {step}".into()), ("CL_STEPS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(case_lifecycle().case("Case 20412").times(vec!["Dec 2 09:10".into()]).current(2).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(case_lifecycle().case("Case 20412").times(vec!["Dec 2 09:10".into()]).current(2).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn case_lifecycle_overrides_copy() {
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
