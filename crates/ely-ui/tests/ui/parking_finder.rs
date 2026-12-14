//! 1645 ParkingFinder: generated from compose; renders and answers its checks.

use ely_nsh_car::{parking_finder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parking_finder().on_filter(move |i: &u32| said.set(format!("filter {i}").into())))))
}

#[test]
fn parking_finder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EV CHARGING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:filter 2").unwrap(), "missing {}; on screen: {:?}", "text:said:filter 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PF_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("PF_EMPTY".into(), "QV1S0".into()), ("PF_FILTER".into(), "QV2S0".into()), ("PF_KINDS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("PF_LABEL".into(), "QV4S0".into()), ("PF_SORT".into(), "QV5S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parking_finder().on_filter(move |i: &u32| said.set(format!("filter {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parking_finder().on_filter(move |i: &u32| said.set(format!("filter {i}").into())))))
}

#[test]
fn parking_finder_overrides_copy() {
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
