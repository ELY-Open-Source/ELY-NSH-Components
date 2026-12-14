//! 0577 BiometricLoginPrompt: generated from compose; renders and answers its checks.

use ely_nsh_banking::{biometric_login_prompt};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(biometric_login_prompt().open(true).failed(2).on_passcode(move || said.set("passcode".into()))))
}

#[test]
fn biometric_login_prompt_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:VERIFICATION FAILED").unwrap(), "missing {}; on screen: {:?}", "text:VERIFICATION FAILED", app.screen().texts());
    app.press("text:USE PASSCODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:passcode").unwrap(), "missing {}; on screen: {:?}", "text:said:passcode", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BL_CANCEL".into(), "QV0S0".into()), ("BL_FAILED".into(), "QV1S0".into()), ("BL_LOOK".into(), "QV2S0".into()), ("BL_LOOKING".into(), "QV3S0".into()), ("BL_PASSCODE".into(), "QV4S0".into()), ("BL_TITLE".into(), "QV5S0".into()), ("BL_TRIES".into(), "QV6S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(biometric_login_prompt().open(true).failed(2).on_passcode(move || said.set("passcode".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(biometric_login_prompt().open(true).failed(2).on_passcode(move || said.set("passcode".into()))))
}

#[test]
fn biometric_login_prompt_overrides_copy() {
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
