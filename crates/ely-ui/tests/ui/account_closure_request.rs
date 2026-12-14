//! 0588 AccountClosureRequest: generated from compose; renders and answers its checks.

use ely_nsh_banking::{account_closure_request};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_closure_request().accounts(vec!["SAVINGS".into()]).destinations(vec!["CHECKING".into()])))
}

#[test]
fn account_closure_request_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CHECKING").unwrap(), "missing {}; on screen: {:?}", "text:CHECKING", app.screen().texts());
    assert!(app.screen().matches("text:REASON FOR CLOSING").unwrap(), "missing {}; on screen: {:?}", "text:REASON FOR CLOSING", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("XR_ACCOUNT".into(), "QV0S0".into()), ("XR_ACCOUNT_PICK".into(), "QV1S0".into()), ("XR_BASELINE".into(), "QV2S0".into()), ("XR_DESTINATION".into(), "QV3S0".into()), ("XR_PICK".into(), "QV4S0".into()), ("XR_REASON".into(), "QV5S0".into()), ("XR_REASONS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("XR_SIGN".into(), "QV7S0".into()), ("XR_SIGNATURE".into(), "QV8S0".into()), ("XR_SIGNED".into(), "QV9S0".into()), ("XR_SIGN_CLEAR".into(), "QV10S0".into()), ("XR_SIGN_FIRST".into(), "QV11S0".into()), ("XR_SIGN_UNDO".into(), "QV12S0".into()), ("XR_SUBMIT".into(), "QV13S0".into()), ("XR_TITLE".into(), "QV14S0".into()), ("XR_WARN".into(), "QV15S0".into()), ("XR_WARN_BODY".into(), "QV16S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_closure_request().accounts(vec!["SAVINGS".into()]).destinations(vec!["CHECKING".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_closure_request().accounts(vec!["SAVINGS".into()]).destinations(vec!["CHECKING".into()])))
}

#[test]
fn account_closure_request_overrides_copy() {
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
