//! 1048 SignUpCard: generated from compose; renders and answers its checks.

use ely_nsh_saas::{sign_up_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sign_up_card().brand("ACME").perks(vec!["SSO included".into()]).on_sign_in(move || said.set("sign in".into()))))
}

#[test]
fn sign_up_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SSO INCLUDED").unwrap(), "missing {}; on screen: {:?}", "text:SSO INCLUDED", app.screen().texts());
    app.press("text:Already have an account? Sign in").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:sign in").unwrap(), "missing {}; on screen: {:?}", "text:said:sign in", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SU_ERRORS".into(), "QV0S0 | QV0S1".into()), ("SU_FIELDS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4".into()), ("SU_NONE".into(), "QV2S0".into()), ("SU_PERKS".into(), "QV3S0".into()), ("SU_SIGN_IN".into(), "QV4S0".into()), ("SU_STRENGTH".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("SU_STRENGTH_LABEL".into(), "QV6S0 {name}".into()), ("SU_SUBMIT".into(), "QV7S0".into()), ("SU_TITLE".into(), "QV8S0".into()), ("SU_TRIAL".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sign_up_card().brand("ACME").perks(vec!["SSO included".into()]).on_sign_in(move || said.set("sign in".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sign_up_card().brand("ACME").perks(vec!["SSO included".into()]).on_sign_in(move || said.set("sign in".into()))))
}

#[test]
fn sign_up_card_overrides_copy() {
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
