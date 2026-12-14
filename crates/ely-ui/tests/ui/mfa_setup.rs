//! 1051 MfaSetup: generated from compose; renders and answers its checks.

use ely_nsh_saas::{mfa_setup};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(mfa_setup().account("ana@nord.io").secret("JBSWY3DP").codes(vec!["a1b2-c3d4".into()]))))
}

#[test]
fn mfa_setup_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:JBSWY3DP").unwrap(), "missing {}; on screen: {:?}", "text:JBSWY3DP", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:6-DIGIT CODE").unwrap(), "missing {}; on screen: {:?}", "text:6-DIGIT CODE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MF_BACK".into(), "QV0S0".into()), ("MF_CODE".into(), "QV1S0".into()), ("MF_CODES".into(), "QV2S0".into()), ("MF_COPY".into(), "QV3S0".into()), ("MF_COPY_ALL".into(), "QV4S0".into()), ("MF_FINISH".into(), "QV5S0".into()), ("MF_MANUAL".into(), "QV6S0".into()), ("MF_NEXT".into(), "QV7S0".into()), ("MF_QR".into(), "QV8S0".into()), ("MF_SAVE".into(), "QV9S0".into()), ("MF_SAVE_BODY".into(), "QV10S0".into()), ("MF_SCAN".into(), "QV11S0".into()), ("MF_STEP".into(), "QV12S0 {n} {total} {name}".into()), ("MF_STEPS".into(), "QV13S0 | QV13S1 | QV13S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(mfa_setup().account("ana@nord.io").secret("JBSWY3DP").codes(vec!["a1b2-c3d4".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(mfa_setup().account("ana@nord.io").secret("JBSWY3DP").codes(vec!["a1b2-c3d4".into()]))))
}

#[test]
fn mfa_setup_overrides_copy() {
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
