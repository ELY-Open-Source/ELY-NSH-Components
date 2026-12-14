//! 1050 ResetPassword: generated from compose; renders and answers its checks.

use ely_nsh_saas::{reset_password};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reset_password().min(8)))
}

#[test]
fn reset_password_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Missing").unwrap(), "missing {}; on screen: {:?}", "text:Missing", app.screen().texts());
    assert!(app.screen().matches("text:SAVE PASSWORD").unwrap(), "missing {}; on screen: {:?}", "text:SAVE PASSWORD", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RP_AGAIN".into(), "QV0S0".into()), ("RP_DIFFER".into(), "QV1S0".into()), ("RP_HINT".into(), "QV2S0".into()), ("RP_MET".into(), "QV3S0".into()), ("RP_MISSING".into(), "QV4S0".into()), ("RP_NEW".into(), "QV5S0".into()), ("RP_REVEAL".into(), "QV6S0".into()), ("RP_RULES".into(), "QV7S0".into()), ("RP_RULE_NAMES".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3".into()), ("RP_SAVE".into(), "QV9S0".into()), ("RP_TITLE".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reset_password().min(8)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reset_password().min(8)))
}

#[test]
fn reset_password_overrides_copy() {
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
