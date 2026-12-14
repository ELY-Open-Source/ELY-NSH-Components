//! 2484 SnowPlowTracker: generated from compose; renders and answers its checks.

use ely_nsh_gov::{snow_plow_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(snow_plow_tracker().points(vec![vec![0.0, 1.0, 2.0]]).rows(vec![vec!["Plough 3".into(), "Hill loop".into()]]).updated(0.0).on_select(move |i: &u32| said.set(format!("plough {i}").into())))))
}

#[test]
fn snow_plow_tracker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Plough 3$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:plough 0").unwrap(), "missing {}; on screen: {:?}", "text:said:plough 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SP_AXES".into(), "QV0S0 | QV0S1".into()), ("SP_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("SP_MAP".into(), "QV2S0".into()), ("SP_NONE".into(), "QV3S0".into()), ("SP_SORT".into(), "QV4S0 {column}".into()), ("SP_STATES".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("SP_TABLE".into(), "QV6S0".into()), ("SP_UNITS".into(), "QV7S0 | QV7S1 {n} | QV7S2 {n} | QV7S3 {n} | QV7S4 {n}".into()), ("SP_UPDATED".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(snow_plow_tracker().points(vec![vec![0.0, 1.0, 2.0]]).rows(vec![vec!["Plough 3".into(), "Hill loop".into()]]).updated(0.0).on_select(move |i: &u32| said.set(format!("plough {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(snow_plow_tracker().points(vec![vec![0.0, 1.0, 2.0]]).rows(vec![vec!["Plough 3".into(), "Hill loop".into()]]).updated(0.0).on_select(move |i: &u32| said.set(format!("plough {i}").into())))))
}

#[test]
fn snow_plow_tracker_overrides_copy() {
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
