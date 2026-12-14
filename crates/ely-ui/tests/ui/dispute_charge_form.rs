//! 0530 DisputeChargeForm: generated from compose; renders and answers its checks.

use ely_nsh_banking::{dispute_charge_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dispute_charge_form().charge(vec!["APR 2".into(), "CAFE".into(), "$4.50".into()])))
}

#[test]
fn dispute_charge_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CAFE").unwrap(), "missing {}; on screen: {:?}", "text:CAFE", app.screen().texts());
    assert!(app.screen().matches("text:Select a reason").unwrap(), "missing {}; on screen: {:?}", "text:Select a reason", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DC_CHARGE".into(), "QV0S0".into()), ("DC_CHARGE_NAMES".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("DC_EVIDENCE".into(), "QV2S0".into()), ("DC_FILE".into(), "QV3S0".into()), ("DC_MISSING".into(), "QV4S0".into()), ("DC_REASON".into(), "QV5S0".into()), ("DC_REASONS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4".into()), ("DC_REASON_PICK".into(), "QV7S0".into()), ("DC_STORY".into(), "QV8S0".into()), ("DC_STORY_HINT".into(), "QV9S0".into()), ("DC_TITLE".into(), "QV10S0".into()), ("DC_UPLOAD".into(), "QV11S0 | QV11S1 | QV11S2 | QV11S3 {name} | QV11S4 {name} {limit} | QV11S5 {n} | QV11S6 | QV11S7 | QV11S8 | QV11S9".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dispute_charge_form().charge(vec!["APR 2".into(), "CAFE".into(), "$4.50".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(dispute_charge_form().charge(vec!["APR 2".into(), "CAFE".into(), "$4.50".into()])))
}

#[test]
fn dispute_charge_form_overrides_copy() {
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
