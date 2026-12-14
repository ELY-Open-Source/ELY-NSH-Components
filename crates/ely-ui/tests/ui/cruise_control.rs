//! 1624 CruiseControl: generated from compose; renders and answers its checks.

use ely_nsh_car::{cruise_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cruise_control().speed(110.0).on_gap(move |i: &u32| said.set(format!("gap {i}").into())))))
}

#[test]
fn cruise_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FAR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:gap 2").unwrap(), "missing {}; on screen: {:?}", "text:said:gap 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CR_GAP".into(), "QV0S0".into()), ("CR_GAPS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("CR_LABEL".into(), "QV2S0".into()), ("CR_OFF".into(), "QV3S0".into()), ("CR_ON".into(), "QV4S0".into()), ("CR_SET".into(), "QV5S0".into()), ("CR_UNIT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cruise_control().speed(110.0).on_gap(move |i: &u32| said.set(format!("gap {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cruise_control().speed(110.0).on_gap(move |i: &u32| said.set(format!("gap {i}").into())))))
}

#[test]
fn cruise_control_overrides_copy() {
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
