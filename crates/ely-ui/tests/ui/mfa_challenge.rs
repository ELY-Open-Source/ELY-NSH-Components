//! 1052 MfaChallenge: generated from compose; renders and answers its checks.

use ely_nsh_saas::{mfa_challenge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(mfa_challenge().methods(vec!["App".into(), "SMS".into(), "Recovery".into()]).on_resend(move || said.set("resend".into())))))
}

#[test]
fn mfa_challenge_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RECOVERY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:RECOVERY CODE").unwrap(), "missing {}; on screen: {:?}", "text:RECOVERY CODE", app.screen().texts());
    app.press("text:RESEND CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resend").unwrap(), "missing {}; on screen: {:?}", "text:said:resend", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MC_CODE".into(), "QV0S0".into()), ("MC_METHOD".into(), "QV1S0".into()), ("MC_READY".into(), "QV2S0".into()), ("MC_RECOVERY".into(), "QV3S0".into()), ("MC_RESEND".into(), "QV4S0".into()), ("MC_TITLE".into(), "QV5S0".into()), ("MC_TRUST".into(), "QV6S0".into()), ("MC_UNITS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("MC_WAIT".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(mfa_challenge().methods(vec!["App".into(), "SMS".into(), "Recovery".into()]).on_resend(move || said.set("resend".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(mfa_challenge().methods(vec!["App".into(), "SMS".into(), "Recovery".into()]).on_resend(move || said.set("resend".into())))))
}

#[test]
fn mfa_challenge_overrides_copy() {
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
