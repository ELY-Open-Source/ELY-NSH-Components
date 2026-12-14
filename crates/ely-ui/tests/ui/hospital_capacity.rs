//! 2468 HospitalCapacity: generated from compose; renders and answers its checks.

use ely_nsh_gov::{hospital_capacity};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hospital_capacity().hospitals(vec!["General".into()]).beds(vec![88.0]).icu(vec![97.0]).waits(vec!["45 min".into()]).on_select(move |i: &u32| said.set(format!("hospital {i}").into())))))
}

#[test]
fn hospital_capacity_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^45 min$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^45 min$/i", app.screen().texts());
    app.press("text:/^45 min$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:hospital 0").unwrap(), "missing {}; on screen: {:?}", "text:said:hospital 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HC_FULL".into(), "QV0S0".into()), ("HC_FULL_SAY".into(), "QV1S0 {n}".into()), ("HC_NONE".into(), "QV2S0".into()), ("HC_SERIES".into(), "QV3S0 | QV3S1".into()), ("HC_UNIT".into(), "QV4S0".into()), ("HC_USE".into(), "QV5S0".into()), ("HC_WAITS".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hospital_capacity().hospitals(vec!["General".into()]).beds(vec![88.0]).icu(vec![97.0]).waits(vec!["45 min".into()]).on_select(move |i: &u32| said.set(format!("hospital {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hospital_capacity().hospitals(vec!["General".into()]).beds(vec![88.0]).icu(vec![97.0]).waits(vec!["45 min".into()]).on_select(move |i: &u32| said.set(format!("hospital {i}").into())))))
}

#[test]
fn hospital_capacity_overrides_copy() {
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
