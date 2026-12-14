//! 0900 DrugInteractionAlert: generated from compose; renders and answers its checks.

use ely_nsh_medical::{drug_interaction_alert};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(drug_interaction_alert().title("WARFARIN + IBUPROFEN").body("Higher bleeding risk.").severity(2).on_change(move || said.set("change".into()))))
}

#[test]
fn drug_interaction_alert_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Higher bleeding risk.").unwrap(), "missing {}; on screen: {:?}", "text:Higher bleeding risk.", app.screen().texts());
    app.press("text:CHANGE ORDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:change").unwrap(), "missing {}; on screen: {:?}", "text:said:change", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DI_ACTIONS".into(), "QV0S0".into()), ("DI_DETAILS".into(), "QV1S0".into()), ("DI_KEYS".into(), "QV2S0 | QV2S1".into()), ("DI_REASON".into(), "QV3S0".into()), ("DI_REASONS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("DI_TERMS".into(), "QV5S0 | QV5S1 | QV5S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(drug_interaction_alert().title("WARFARIN + IBUPROFEN").body("Higher bleeding risk.").severity(2).on_change(move || said.set("change".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(drug_interaction_alert().title("WARFARIN + IBUPROFEN").body("Higher bleeding risk.").severity(2).on_change(move || said.set("change".into()))))
}

#[test]
fn drug_interaction_alert_overrides_copy() {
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
