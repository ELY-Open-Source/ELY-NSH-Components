//! 0651 ReturnRequestWizard: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{return_request_wizard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(return_request_wizard().items(vec!["LAMP".into(), "BULB".into()])))
}

#[test]
fn return_request_wizard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LAMP").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:WRONG SIZE").unwrap(), "missing {}; on screen: {:?}", "text:WRONG SIZE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RW_BACK".into(), "QV0S0".into()), ("RW_ITEMS".into(), "QV1S0".into()), ("RW_METHOD".into(), "QV2S0".into()), ("RW_METHODS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("RW_METHOD_HINTS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("RW_NEXT".into(), "QV5S0".into()), ("RW_NOTE".into(), "QV6S0".into()), ("RW_NOTE_HINT".into(), "QV7S0".into()), ("RW_REASON".into(), "QV8S0".into()), ("RW_REASONS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3".into()), ("RW_REVIEW".into(), "QV10S0".into()), ("RW_SEND".into(), "QV11S0".into()), ("RW_STEP".into(), "QV12S0 {n} {total} {name}".into()), ("RW_STEPS".into(), "QV13S0 | QV13S1 | QV13S2 | QV13S3".into()), ("RW_TERMS".into(), "QV14S0 | QV14S1 | QV14S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(return_request_wizard().items(vec!["LAMP".into(), "BULB".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(return_request_wizard().items(vec!["LAMP".into(), "BULB".into()])))
}

#[test]
fn return_request_wizard_overrides_copy() {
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
