//! 0501 InternationalWireForm: generated from compose; renders and answers its checks.

use ely_nsh_banking::{international_wire_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(international_wire_form().currencies(vec!["EUR".into()]).rates(vec![0.9])))
}

#[test]
fn international_wire_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SWIFT / BIC CODE").unwrap(), "missing {}; on screen: {:?}", "text:SWIFT / BIC CODE", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:DESTINATION CURRENCY").unwrap(), "missing {}; on screen: {:?}", "text:DESTINATION CURRENCY", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IW_AGREE".into(), "QV0S0".into()), ("IW_AMOUNT".into(), "QV1S0".into()), ("IW_BACK".into(), "QV2S0".into()), ("IW_CHECK".into(), "QV3S0".into()), ("IW_CHECK_BODY".into(), "QV4S0".into()), ("IW_CURRENCY".into(), "QV5S0".into()), ("IW_CURRENCY_PICK".into(), "QV6S0".into()), ("IW_NAME".into(), "QV7S0".into()), ("IW_NEXT".into(), "QV8S0".into()), ("IW_QUOTE".into(), "QV9S0".into()), ("IW_QUOTE_NAMES".into(), "QV10S0 | QV10S1 | QV10S2".into()), ("IW_SEND".into(), "QV11S0".into()), ("IW_STEP".into(), "QV12S0 {n} {total} {name}".into()), ("IW_STEPS".into(), "QV13S0 | QV13S1 | QV13S2".into()), ("IW_SWIFT".into(), "QV14S0".into()), ("IW_SWIFT_HINT".into(), "QV15S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(international_wire_form().currencies(vec!["EUR".into()]).rates(vec![0.9])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(international_wire_form().currencies(vec!["EUR".into()]).rates(vec![0.9])))
}

#[test]
fn international_wire_form_overrides_copy() {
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
