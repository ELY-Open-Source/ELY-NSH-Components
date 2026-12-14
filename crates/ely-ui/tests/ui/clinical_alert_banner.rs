//! 0862 ClinicalAlertBanner: generated from compose; renders and answers its checks.

use ely_nsh_medical::{clinical_alert_banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(clinical_alert_banner().title("Drug interaction").body("Warfarin with aspirin raises bleeding risk.").severity(2).on_review(move || said.set("review".into()))))
}

#[test]
fn clinical_alert_banner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Warfarin with aspirin raises bleeding risk.").unwrap(), "missing {}; on screen: {:?}", "text:Warfarin with aspirin raises bleeding risk.", app.screen().texts());
    app.press("text:REVIEW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:review").unwrap(), "missing {}; on screen: {:?}", "text:said:review", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CA_CANCEL".into(), "QV0S0".into()), ("CA_CONFIRM".into(), "QV1S0".into()), ("CA_DONE".into(), "QV2S0".into()), ("CA_OVERRIDE".into(), "QV3S0".into()), ("CA_PROMPT".into(), "QV4S0".into()), ("CA_REVIEW".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(clinical_alert_banner().title("Drug interaction").body("Warfarin with aspirin raises bleeding risk.").severity(2).on_review(move || said.set("review".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(clinical_alert_banner().title("Drug interaction").body("Warfarin with aspirin raises bleeding risk.").severity(2).on_review(move || said.set("review".into()))))
}

#[test]
fn clinical_alert_banner_overrides_copy() {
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
