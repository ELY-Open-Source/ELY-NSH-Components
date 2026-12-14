//! 0837 DoctorSearch: generated from compose; renders and answers its checks.

use ely_nsh_medical::{doctor_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(doctor_search().doctors(vec!["Dr. Eva Lund".into(), "Dr. Nils Berg".into()]).details(vec!["Cardiology".into(), "Dermatology".into()]).specialties(vec!["Cardiology".into(), "Dermatology".into()])))
}

#[test]
fn doctor_search_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:DR. NILS BERG").unwrap(), "missing {}; on screen: {:?}", "text:DR. NILS BERG", app.screen().texts());
    app.press("text:CARDIOLOGY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:DR. NILS BERG").unwrap(), "still shows {}; on screen: {:?}", "text:DR. NILS BERG", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DS_CLEAR".into(), "QV0S0".into()), ("DS_EMPTY".into(), "QV1S0".into()), ("DS_PLACEHOLDER".into(), "QV2S0".into()), ("DS_RECENT".into(), "QV3S0".into()), ("DS_RESULTS".into(), "QV4S0".into()), ("DS_SCOPE".into(), "QV5S0".into()), ("DS_SCOPES".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("DS_SPECIALTY".into(), "QV7S0".into()), ("DS_SUBMIT".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(doctor_search().doctors(vec!["Dr. Eva Lund".into(), "Dr. Nils Berg".into()]).details(vec!["Cardiology".into(), "Dermatology".into()]).specialties(vec!["Cardiology".into(), "Dermatology".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(doctor_search().doctors(vec!["Dr. Eva Lund".into(), "Dr. Nils Berg".into()]).details(vec!["Cardiology".into(), "Dermatology".into()]).specialties(vec!["Cardiology".into(), "Dermatology".into()])))
}

#[test]
fn doctor_search_overrides_copy() {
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
