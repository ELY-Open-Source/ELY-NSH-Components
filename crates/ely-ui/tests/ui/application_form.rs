//! 2415 ApplicationForm: generated from compose; renders and answers its checks.

use ely_nsh_gov::{application_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(application_form().service("Business licence"))))
}

#[test]
fn application_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:FULL NAME").unwrap(), "missing {}; on screen: {:?}", "text:FULL NAME", app.screen().texts());
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:APPLICATION TYPE").unwrap(), "missing {}; on screen: {:?}", "text:APPLICATION TYPE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AF_BACK".into(), "QV0S0".into()), ("AF_DECLARE".into(), "QV1S0".into()), ("AF_DECLARE_HINT".into(), "QV2S0".into()), ("AF_DETAILS".into(), "QV3S0".into()), ("AF_DETAILS_HINT".into(), "QV4S0".into()), ("AF_ID".into(), "QV5S0".into()), ("AF_ID_HINT".into(), "QV6S0".into()), ("AF_KIND".into(), "QV7S0".into()), ("AF_KINDS".into(), "QV8S0 | QV8S1 | QV8S2".into()), ("AF_KIND_HINTS".into(), "QV9S0 | QV9S1 | QV9S2".into()), ("AF_NAME".into(), "QV10S0".into()), ("AF_NAME_HINT".into(), "QV11S0".into()), ("AF_NEXT".into(), "QV12S0".into()), ("AF_REVIEW".into(), "QV13S0 | QV13S1 | QV13S2".into()), ("AF_STEP".into(), "QV14S0 {n} {total} {name}".into()), ("AF_STEPS".into(), "QV15S0 | QV15S1 | QV15S2".into()), ("AF_SUBMIT".into(), "QV16S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(application_form().service("Business licence"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(application_form().service("Business licence"))))
}

#[test]
fn application_form_overrides_copy() {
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
