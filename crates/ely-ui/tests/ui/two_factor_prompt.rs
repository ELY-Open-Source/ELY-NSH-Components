//! 0467 TwoFactorPrompt: generated from compose; renders and answers its checks.

use ely_nsh_finance::{two_factor_prompt};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(two_factor_prompt().open(true).destination("••• 21").on_resend(move || said.set("resend".into()))))
}

#[test]
fn two_factor_prompt_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RESEND CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resend").unwrap(), "missing {}; on screen: {:?}", "text:said:resend", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TF_BODY".into(), "QV0S0 {destination}".into()), ("TF_CODE".into(), "QV1S0".into()), ("TF_READY".into(), "QV2S0".into()), ("TF_RESEND".into(), "QV3S0".into()), ("TF_TITLE".into(), "QV4S0".into()), ("TF_UNITS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("TF_WAIT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(two_factor_prompt().open(true).destination("••• 21").on_resend(move || said.set("resend".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(two_factor_prompt().open(true).destination("••• 21").on_resend(move || said.set("resend".into()))))
}

#[test]
fn two_factor_prompt_overrides_copy() {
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
