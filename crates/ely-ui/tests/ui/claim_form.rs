//! 0804 ClaimForm: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{claim_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(claim_form().on_file(move |v: &Vec<String>| said.set(format!("file {}", v[1]).into()))))
}

#[test]
fn claim_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DAMAGED").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT CLAIM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/said:file /").unwrap(), "missing {}; on screen: {:?}", "text:/said:file /", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CF_AMOUNT".into(), "QV0S0".into()), ("CF_FILE".into(), "QV1S0".into()), ("CF_FILES".into(), "QV2S0".into()), ("CF_FILE_WORDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 {name} | QV3S4 {name} {limit} | QV3S5 {n} | QV3S6 | QV3S7".into()), ("CF_KIND".into(), "QV4S0".into()), ("CF_KINDS".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("CF_TITLE".into(), "QV6S0".into()), ("CF_WAYBILL".into(), "QV7S0".into()), ("CF_WAYBILL_HINT".into(), "QV8S0".into()), ("CF_WHAT".into(), "QV9S0".into()), ("CF_WHAT_HINT".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(claim_form().on_file(move |v: &Vec<String>| said.set(format!("file {}", v[1]).into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(claim_form().on_file(move |v: &Vec<String>| said.set(format!("file {}", v[1]).into()))))
}

#[test]
fn claim_form_overrides_copy() {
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
