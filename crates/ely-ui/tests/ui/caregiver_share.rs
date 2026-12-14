//! 0929 CaregiverShare: generated from compose; renders and answers its checks.

use ely_nsh_medical::{caregiver_share};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(caregiver_share().caregivers(vec!["Kari Nordmann".into()]).roles(vec!["Daughter".into()]).on_revoke(move |i: &u32| said.set(format!("revoke {i}").into()))))
}

#[test]
fn caregiver_share_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:KARI NORDMANN").unwrap(), "missing {}; on screen: {:?}", "text:KARI NORDMANN", app.screen().texts());
    app.press("text:REVOKE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:REVOKE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:revoke 0").unwrap(), "missing {}; on screen: {:?}", "text:said:revoke 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CG_ACCESS".into(), "QV0S0".into()), ("CG_CANCEL".into(), "QV1S0".into()), ("CG_CONFIRM".into(), "QV2S0".into()), ("CG_DONE".into(), "QV3S0".into()), ("CG_EMAIL".into(), "QV4S0".into()), ("CG_EMAIL_HINT".into(), "QV5S0".into()), ("CG_INVITE".into(), "QV6S0".into()), ("CG_ITEMS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("CG_MORE".into(), "QV8S0 {n}".into()), ("CG_MORE_SPOKEN".into(), "QV9S0 {n}".into()), ("CG_NONE".into(), "QV10S0".into()), ("CG_PEOPLE".into(), "QV11S0".into()), ("CG_PROMPT".into(), "QV12S0".into()), ("CG_REVOKE".into(), "QV13S0".into()), ("CG_SHARE".into(), "QV14S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(caregiver_share().caregivers(vec!["Kari Nordmann".into()]).roles(vec!["Daughter".into()]).on_revoke(move |i: &u32| said.set(format!("revoke {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(caregiver_share().caregivers(vec!["Kari Nordmann".into()]).roles(vec!["Daughter".into()]).on_revoke(move |i: &u32| said.set(format!("revoke {i}").into()))))
}

#[test]
fn caregiver_share_overrides_copy() {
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
