//! 1242 ScaleControl: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{scale_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(scale_control().current(3).min(1).max(10).on_apply(move |n: &u32| said.set(format!("apply {n}").into())))))
}

#[test]
fn scale_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:+1").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SCALE SERVICE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:apply 4").unwrap(), "missing {}; on screen: {:?}", "text:said:apply 4", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SC_APPLY".into(), "QV0S0".into()), ("SC_FORMAT".into(), "QV1S0 {value}".into()), ("SC_RUNNING".into(), "QV2S0".into()), ("SC_STEP".into(), "QV3S0".into()), ("SC_STEPS".into(), "QV4S0 | QV4S1".into()), ("SC_TARGET".into(), "QV5S0".into()), ("SC_UNIT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(scale_control().current(3).min(1).max(10).on_apply(move |n: &u32| said.set(format!("apply {n}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(scale_control().current(3).min(1).max(10).on_apply(move |n: &u32| said.set(format!("apply {n}").into())))))
}

#[test]
fn scale_control_overrides_copy() {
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
