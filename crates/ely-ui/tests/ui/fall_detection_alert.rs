//! 0930 FallDetectionAlert: generated from compose; renders and answers its checks.

use ely_nsh_medical::{fall_detection_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fall_detection_alert().place("Storgata 14, Oslo").time("09:41").on_call(move || said.set("call".into()))))
}

#[test]
fn fall_detection_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Storgata 14, Oslo").unwrap(), "missing {}; on screen: {:?}", "text:Storgata 14, Oslo", app.screen().texts());
    app.press("text:CALL 113 NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:call").unwrap(), "missing {}; on screen: {:?}", "text:said:call", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FD_AUTO".into(), "QV0S0".into()), ("FD_CALL".into(), "QV1S0".into()), ("FD_CALLING".into(), "QV2S0".into()), ("FD_OK".into(), "QV3S0".into()), ("FD_TITLE".into(), "QV4S0".into()), ("FD_UNITS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("FD_UNREAD".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fall_detection_alert().place("Storgata 14, Oslo").time("09:41").on_call(move || said.set("call".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fall_detection_alert().place("Storgata 14, Oslo").time("09:41").on_call(move || said.set("call".into()))))
}

#[test]
fn fall_detection_alert_overrides_copy() {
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
