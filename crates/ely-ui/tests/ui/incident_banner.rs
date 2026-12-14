//! 1151 IncidentBanner: generated from compose; renders and answers its checks.

use ely_nsh_saas::{incident_banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(incident_banner().message("Logins are slow").since(0.0).on_dismiss(move || said.set("hide".into()))))
}

#[test]
fn incident_banner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Logins are slow").unwrap(), "missing {}; on screen: {:?}", "text:Logins are slow", app.screen().texts());
    app.press("label:Dismiss banner").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:Logins are slow").unwrap(), "still shows {}; on screen: {:?}", "text:Logins are slow", app.screen().texts());
    assert!(app.screen().matches("text:said:hide").unwrap(), "missing {}; on screen: {:?}", "text:said:hide", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IN_DISMISS".into(), "QV0S0".into()), ("IN_LIVE".into(), "QV1S0".into()), ("IN_OFF".into(), "QV2S0".into()), ("IN_ON".into(), "QV3S0".into()), ("IN_SINCE".into(), "QV4S0".into()), ("IN_UNITS".into(), "QV5S0 | QV5S1 {n} | QV5S2 {n} | QV5S3 {n} | QV5S4 {n}".into()), ("IN_VIEW".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(incident_banner().message("Logins are slow").since(0.0).on_dismiss(move || said.set("hide".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(incident_banner().message("Logins are slow").since(0.0).on_dismiss(move || said.set("hide".into()))))
}

#[test]
fn incident_banner_overrides_copy() {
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
