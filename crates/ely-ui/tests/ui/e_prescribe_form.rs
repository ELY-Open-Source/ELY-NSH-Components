//! 0899 EPrescribeForm: generated from compose; renders and answers its checks.

use ely_nsh_medical::{e_prescribe_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(e_prescribe_form().drugs(vec!["Amoxicillin 500 mg".into()])))
}

#[test]
fn e_prescribe_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TWICE DAILY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:/Directions/").unwrap(), "missing {}; on screen: {:?}", "label:/Directions/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EP_DAYS".into(), "QV0S0".into()), ("EP_DIRECTIONS".into(), "QV1S0".into()), ("EP_DRUG".into(), "QV2S0".into()), ("EP_DRUG_HINT".into(), "QV3S0".into()), ("EP_FREQUENCIES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("EP_FREQUENCY".into(), "QV5S0".into()), ("EP_GENERIC".into(), "QV6S0".into()), ("EP_NONE".into(), "QV7S0".into()), ("EP_PICK".into(), "QV8S0".into()), ("EP_QTY".into(), "QV9S0".into()), ("EP_SEND".into(), "QV10S0".into()), ("EP_SIG".into(), "QV11S0 {qty} {freq} {days}".into()), ("EP_TITLE".into(), "QV12S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(e_prescribe_form().drugs(vec!["Amoxicillin 500 mg".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(e_prescribe_form().drugs(vec!["Amoxicillin 500 mg".into()])))
}

#[test]
fn e_prescribe_form_overrides_copy() {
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
