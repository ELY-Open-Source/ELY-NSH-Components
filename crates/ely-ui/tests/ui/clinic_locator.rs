//! 0851 ClinicLocator: generated from compose; renders and answers its checks.

use ely_nsh_medical::{clinic_locator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(clinic_locator().clinics(vec!["Sentrum Clinic".into(), "Majorstuen Clinic".into()]).places(vec![vec![0.4, 0.2], vec![-1.2, 0.8]]).open(vec![0])))
}

#[test]
fn clinic_locator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SENTRUM CLINIC").unwrap(), "missing {}; on screen: {:?}", "text:SENTRUM CLINIC", app.screen().texts());
    app.press("text:ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:MAJORSTUEN CLINIC").unwrap(), "missing {}; on screen: {:?}", "text:MAJORSTUEN CLINIC", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CL_LIST".into(), "QV0S0".into()), ("CL_MAP".into(), "QV1S0".into()), ("CL_NONE".into(), "QV2S0".into()), ("CL_SERIES".into(), "QV3S0".into()), ("CL_SHOW".into(), "QV4S0".into()), ("CL_SHOWS".into(), "QV5S0 | QV5S1".into()), ("CL_UNITS".into(), "QV6S0 | QV6S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(clinic_locator().clinics(vec!["Sentrum Clinic".into(), "Majorstuen Clinic".into()]).places(vec![vec![0.4, 0.2], vec![-1.2, 0.8]]).open(vec![0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(clinic_locator().clinics(vec!["Sentrum Clinic".into(), "Majorstuen Clinic".into()]).places(vec![vec![0.4, 0.2], vec![-1.2, 0.8]]).open(vec![0])))
}

#[test]
fn clinic_locator_overrides_copy() {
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
