//! 0574 TaxResidencyForm: generated from compose; renders and answers its checks.

use ely_nsh_banking::{tax_residency_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tax_residency_form().countries(vec!["GERMANY".into()])))
}

#[test]
fn tax_residency_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:US TAX PERSON").unwrap(), "missing {}; on screen: {:?}", "text:US TAX PERSON", app.screen().texts());
    assert!(app.screen().matches("text:TAX COUNTRIES").unwrap(), "missing {}; on screen: {:?}", "text:TAX COUNTRIES", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TX_BASELINE".into(), "QV0S0".into()), ("TX_CLEAR".into(), "QV1S0".into()), ("TX_COUNTRIES".into(), "QV2S0".into()), ("TX_COUNTRIES_PICK".into(), "QV3S0".into()), ("TX_MISSING".into(), "QV4S0".into()), ("TX_REMOVE".into(), "QV5S0 {item}".into()), ("TX_SIGN".into(), "QV6S0".into()), ("TX_SIGNATURE".into(), "QV7S0".into()), ("TX_SIGNED".into(), "QV8S0".into()), ("TX_SIGN_CLEAR".into(), "QV9S0".into()), ("TX_SIGN_FIRST".into(), "QV10S0".into()), ("TX_SIGN_UNDO".into(), "QV11S0".into()), ("TX_SUBMIT".into(), "QV12S0".into()), ("TX_TIN".into(), "QV13S0".into()), ("TX_TIN_HINT".into(), "QV14S0".into()), ("TX_TITLE".into(), "QV15S0".into()), ("TX_US".into(), "QV16S0".into()), ("TX_YES_NO".into(), "QV17S0 | QV17S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tax_residency_form().countries(vec!["GERMANY".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tax_residency_form().countries(vec!["GERMANY".into()])))
}

#[test]
fn tax_residency_form_overrides_copy() {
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
