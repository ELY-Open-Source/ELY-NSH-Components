//! 1955 TwoStepVerify: generated from compose; renders and answers its checks.

use ely_nsh_social::{two_step_verify};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(two_step_verify().secret("JBSWY3DPEHPK3PXP").on_method(move |i: &u32| said.set(format!("method {i}").into())))))
}

#[test]
fn two_step_verify_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TEXT MESSAGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:method 1").unwrap(), "missing {}; on screen: {:?}", "text:said:method 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TS_BACK".into(), "QV0S0".into()), ("TS_BACKUP".into(), "QV1S0".into()), ("TS_COPY".into(), "QV2S0".into()), ("TS_DONE".into(), "QV3S0".into()), ("TS_ENTER".into(), "QV4S0".into()), ("TS_METHOD".into(), "QV5S0".into()), ("TS_METHODS".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("TS_METHOD_HINTS".into(), "QV7S0 | QV7S1 | QV7S2".into()), ("TS_NEXT".into(), "QV8S0".into()), ("TS_QR".into(), "QV9S0".into()), ("TS_QR_HINT".into(), "QV10S0".into()), ("TS_STEP".into(), "QV11S0 {n} {total} {name}".into()), ("TS_STEPS".into(), "QV12S0 | QV12S1 | QV12S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(two_step_verify().secret("JBSWY3DPEHPK3PXP").on_method(move |i: &u32| said.set(format!("method {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(two_step_verify().secret("JBSWY3DPEHPK3PXP").on_method(move |i: &u32| said.set(format!("method {i}").into())))))
}

#[test]
fn two_step_verify_overrides_copy() {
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
