//! 1053 EmailVerify: generated from compose; renders and answers its checks.

use ely_nsh_saas::{email_verify};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(email_verify().email("ana@nord.io").on_resend(move || said.set("resend".into()))))
}

#[test]
fn email_verify_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Check your spam folder if the code does not arrive.").unwrap(), "missing {}; on screen: {:?}", "text:Check your spam folder if the code does not arrive.", app.screen().texts());
    app.press("text:RESEND CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resend").unwrap(), "missing {}; on screen: {:?}", "text:said:resend", app.screen().texts());
    assert!(app.screen().matches("text:A new verification code was sent.").unwrap(), "missing {}; on screen: {:?}", "text:A new verification code was sent.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EV_AGAIN".into(), "QV0S0".into()), ("EV_BODY".into(), "QV1S0 {email}".into()), ("EV_CODE".into(), "QV2S0".into()), ("EV_EDIT".into(), "QV3S0".into()), ("EV_RESEND".into(), "QV4S0".into()), ("EV_SPAM".into(), "QV5S0".into()), ("EV_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(email_verify().email("ana@nord.io").on_resend(move || said.set("resend".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(email_verify().email("ana@nord.io").on_resend(move || said.set("resend".into()))))
}

#[test]
fn email_verify_overrides_copy() {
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
