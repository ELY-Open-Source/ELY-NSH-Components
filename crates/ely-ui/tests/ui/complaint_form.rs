//! 2425 ComplaintForm: generated from compose; renders and answers its checks.

use ely_nsh_gov::{complaint_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(complaint_form().departments(vec!["Sanitation".into()]))))
}

#[test]
fn complaint_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Suggestion").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT FEEDBACK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Enter your message").unwrap(), "missing {}; on screen: {:?}", "text:Enter your message", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CF_DEPT".into(), "QV0S0".into()), ("CF_HIDE".into(), "QV1S0".into()), ("CF_HIDE_HINT".into(), "QV2S0".into()), ("CF_KIND".into(), "QV3S0".into()), ("CF_KINDS".into(), "QV4S0 | QV4S1".into()), ("CF_NEED_DEPT".into(), "QV5S0".into()), ("CF_NEED_TEXT".into(), "QV6S0".into()), ("CF_OFF".into(), "QV7S0".into()), ("CF_ON".into(), "QV8S0".into()), ("CF_PHONE".into(), "QV9S0".into()), ("CF_PHONE_HINT".into(), "QV10S0".into()), ("CF_PICK".into(), "QV11S0".into()), ("CF_SEND".into(), "QV12S0".into()), ("CF_TEXT".into(), "QV13S0".into()), ("CF_TEXT_HINT".into(), "QV14S0".into()), ("CF_TITLE".into(), "QV15S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(complaint_form().departments(vec!["Sanitation".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(complaint_form().departments(vec!["Sanitation".into()]))))
}

#[test]
fn complaint_form_overrides_copy() {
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
