//! 1761 ServiceAlert: generated from compose; renders and answers its checks.

use ely_nsh_travel::{service_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_alert().title("Signal fault").on_detours(move || said.set("detours".into())))))
}

#[test]
fn service_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:VIEW DETOURS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:detours").unwrap(), "missing {}; on screen: {:?}", "text:said:detours", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SA_DETOURS".into(), "QV0S0".into()), ("SA_DISMISS".into(), "QV1S0".into()), ("SA_SINCE".into(), "QV2S0".into()), ("SA_UNITS".into(), "QV3S0 | QV3S1 {n} | QV3S2 {n} | QV3S3 {n} | QV3S4 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_alert().title("Signal fault").on_detours(move || said.set("detours".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(service_alert().title("Signal fault").on_detours(move || said.set("detours".into())))))
}

#[test]
fn service_alert_overrides_copy() {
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
