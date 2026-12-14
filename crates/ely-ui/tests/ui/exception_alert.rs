//! 0709 ExceptionAlert: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{exception_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exception_alert().kind(1).reason("CARTON CRUSHED").on_resolve(move |i: &u32| said.set(format!("resolve {i}").into()))))
}

#[test]
fn exception_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CARTON CRUSHED").unwrap(), "missing {}; on screen: {:?}", "text:CARTON CRUSHED", app.screen().texts());
    app.press("text:APPLY ACTION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resolve 0").unwrap(), "missing {}; on screen: {:?}", "text:said:resolve 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EA_APPLY".into(), "QV0S0".into()), ("EA_DISMISS".into(), "QV1S0".into()), ("EA_FIX".into(), "QV2S0".into()), ("EA_FIXES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("EA_KINDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exception_alert().kind(1).reason("CARTON CRUSHED").on_resolve(move |i: &u32| said.set(format!("resolve {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exception_alert().kind(1).reason("CARTON CRUSHED").on_resolve(move |i: &u32| said.set(format!("resolve {i}").into()))))
}

#[test]
fn exception_alert_overrides_copy() {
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
