//! 0502 IbanValidator: generated from compose; renders and answers its checks.

use ely_nsh_banking::{iban_validator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(iban_validator().value("GB82 WEST 1234 5698 7654 32")))
}

#[test]
fn iban_validator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Checksum Valid").unwrap(), "missing {}; on screen: {:?}", "label:Checksum Valid", app.screen().texts());
    assert!(app.screen().matches("text:WEST").unwrap(), "missing {}; on screen: {:?}", "text:WEST", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IV_CHECK".into(), "QV0S0".into()), ("IV_FAIL".into(), "QV1S0".into()), ("IV_HINT".into(), "QV2S0".into()), ("IV_LABEL".into(), "QV3S0".into()), ("IV_PARTS".into(), "QV4S0".into()), ("IV_PART_NAMES".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("IV_PASS".into(), "QV6S0".into()), ("IV_PLACEHOLDER".into(), "QV7S0".into()), ("IV_WRONG".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(iban_validator().value("GB82 WEST 1234 5698 7654 32")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(iban_validator().value("GB82 WEST 1234 5698 7654 32")))
}

#[test]
fn iban_validator_overrides_copy() {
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
