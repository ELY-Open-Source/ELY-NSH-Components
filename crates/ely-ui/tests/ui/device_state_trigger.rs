//! 1584 DeviceStateTrigger: generated from compose; renders and answers its checks.

use ely_nsh_home::{device_state_trigger};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(device_state_trigger().on_state(move |i: &u32| said.set(format!("state {i}").into())))))
}

#[test]
fn device_state_trigger_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OPENS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:state 2").unwrap(), "missing {}; on screen: {:?}", "text:said:state 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DV_DEVICE".into(), "QV0S0".into()), ("DV_EMPTY".into(), "QV1S0".into()), ("DV_FOR".into(), "QV2S0".into()), ("DV_HINT".into(), "QV3S0".into()), ("DV_PLACEHOLDER".into(), "QV4S0".into()), ("DV_STATE".into(), "QV5S0".into()), ("DV_STATES".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("DV_UNITS".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(device_state_trigger().on_state(move |i: &u32| said.set(format!("state {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(device_state_trigger().on_state(move |i: &u32| said.set(format!("state {i}").into())))))
}

#[test]
fn device_state_trigger_overrides_copy() {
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
