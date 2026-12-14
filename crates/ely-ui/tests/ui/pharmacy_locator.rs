//! 0908 PharmacyLocator: generated from compose; renders and answers its checks.

use ely_nsh_medical::{pharmacy_locator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pharmacy_locator().pharmacies(vec!["Apotek 1 Storo".into()]).lines(vec!["0.8 KM · 08-22".into()]).places(vec![vec![0.5, 0.6]]).services(vec![vec![0]])))
}

#[test]
fn pharmacy_locator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:0.8 KM · 08-22").unwrap(), "missing {}; on screen: {:?}", "text:0.8 KM · 08-22", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PF_FILTER".into(), "QV0S0".into()), ("PF_LIST".into(), "QV1S0".into()), ("PF_MAP".into(), "QV2S0".into()), ("PF_SERIES".into(), "QV3S0".into()), ("PF_SERVICES".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("PF_UNITS".into(), "QV5S0 | QV5S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pharmacy_locator().pharmacies(vec!["Apotek 1 Storo".into()]).lines(vec!["0.8 KM · 08-22".into()]).places(vec![vec![0.5, 0.6]]).services(vec![vec![0]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pharmacy_locator().pharmacies(vec!["Apotek 1 Storo".into()]).lines(vec!["0.8 KM · 08-22".into()]).places(vec![vec![0.5, 0.6]]).services(vec![vec![0]])))
}

#[test]
fn pharmacy_locator_overrides_copy() {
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
