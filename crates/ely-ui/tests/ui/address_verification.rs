//! 0573 AddressVerification: generated from compose; renders and answers its checks.

use ely_nsh_banking::{address_verification};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(address_verification().value(vec!["12 HARBOR ST".into()]))))
}

#[test]
fn address_verification_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:VERIFY ADDRESS").unwrap(), "missing {}; on screen: {:?}", "text:VERIFY ADDRESS", app.screen().texts());
    assert!(app.screen().matches("text:PROOF OF ADDRESS").unwrap(), "missing {}; on screen: {:?}", "text:PROOF OF ADDRESS", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AV_ATTACH".into(), "QV0S0".into()), ("AV_FIELDS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4".into()), ("AV_POSTAL".into(), "QV2S0".into()), ("AV_PROOF".into(), "QV3S0".into()), ("AV_PROOF_BODY".into(), "QV4S0".into()), ("AV_TITLE".into(), "QV5S0".into()), ("AV_UPLOAD".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 {name} | QV6S4 {name} {limit} | QV6S5 {n} | QV6S6 | QV6S7 | QV6S8 | QV6S9".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(address_verification().value(vec!["12 HARBOR ST".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(address_verification().value(vec!["12 HARBOR ST".into()]))))
}

#[test]
fn address_verification_overrides_copy() {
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
