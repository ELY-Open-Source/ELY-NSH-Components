//! 0833 ConsentFormSign: generated from compose; renders and answers its checks.

use ely_nsh_medical::{consent_form_sign};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(consent_form_sign().title("COLONOSCOPY").terms(vec!["The procedure takes about 30 minutes.".into()])))
}

#[test]
fn consent_form_sign_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:The procedure takes about 30 minutes.").unwrap(), "missing {}; on screen: {:?}", "text:The procedure takes about 30 minutes.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CF_ACCEPT".into(), "QV0S0".into()), ("CF_BASELINE".into(), "QV1S0".into()), ("CF_CLEAR".into(), "QV2S0".into()), ("CF_DECLINE".into(), "QV3S0".into()), ("CF_HINT".into(), "QV4S0".into()), ("CF_OPTIONAL".into(), "QV5S0".into()), ("CF_PAD".into(), "QV6S0".into()), ("CF_PROMPT".into(), "QV7S0".into()), ("CF_REQUIRED".into(), "QV8S0".into()), ("CF_SIGN".into(), "QV9S0".into()), ("CF_SIGNED".into(), "QV10S0".into()), ("CF_UNDO".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(consent_form_sign().title("COLONOSCOPY").terms(vec!["The procedure takes about 30 minutes.".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(consent_form_sign().title("COLONOSCOPY").terms(vec!["The procedure takes about 30 minutes.".into()])))
}

#[test]
fn consent_form_sign_overrides_copy() {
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
