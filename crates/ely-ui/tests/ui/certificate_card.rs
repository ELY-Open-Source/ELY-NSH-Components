//! 0948 CertificateCard: generated from compose; renders and answers its checks.

use ely_nsh_education::{certificate_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(certificate_card().school("Fjord Academy").name("Mia Holm").course("Data Basics").link("https://example.org/c/1").on_action(move |i: &u32| said.set(format!("key {i}").into()))))
}

#[test]
fn certificate_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:MIA HOLM").unwrap(), "missing {}; on screen: {:?}", "text:MIA HOLM", app.screen().texts());
    app.press("text:COPY LINK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 1").unwrap(), "missing {}; on screen: {:?}", "text:said:key 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CF_ACTIONS".into(), "QV0S0".into()), ("CF_AWARDED".into(), "QV1S0".into()), ("CF_DETAILS".into(), "QV2S0".into()), ("CF_KEYS".into(), "QV3S0 | QV3S1".into()), ("CF_QR".into(), "QV4S0".into()), ("CF_TAG".into(), "QV5S0".into()), ("CF_TERMS".into(), "QV6S0 | QV6S1 | QV6S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(certificate_card().school("Fjord Academy").name("Mia Holm").course("Data Basics").link("https://example.org/c/1").on_action(move |i: &u32| said.set(format!("key {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(certificate_card().school("Fjord Academy").name("Mia Holm").course("Data Basics").link("https://example.org/c/1").on_action(move |i: &u32| said.set(format!("key {i}").into()))))
}

#[test]
fn certificate_card_overrides_copy() {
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
