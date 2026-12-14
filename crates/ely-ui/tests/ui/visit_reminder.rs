//! 0850 VisitReminder: generated from compose; renders and answers its checks.

use ely_nsh_medical::{visit_reminder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(visit_reminder().visit("Dr. Lund · Tue 14:30").bring("Bring your insurance card.").time("NOW").on_action(move |i: &u32| said.set(format!("action {i}").into()))))
}

#[test]
fn visit_reminder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Bring your insurance card.").unwrap(), "missing {}; on screen: {:?}", "text:Bring your insurance card.", app.screen().texts());
    app.press("text:CONFIRM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:action 0").unwrap(), "missing {}; on screen: {:?}", "text:said:action 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VR_DISMISS".into(), "QV0S0".into()), ("VR_EARLY".into(), "QV1S0".into()), ("VR_KEYS".into(), "QV2S0 | QV2S1".into()), ("VR_OFF".into(), "QV3S0".into()), ("VR_ON".into(), "QV4S0".into()), ("VR_UNREAD".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(visit_reminder().visit("Dr. Lund · Tue 14:30").bring("Bring your insurance card.").time("NOW").on_action(move |i: &u32| said.set(format!("action {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(visit_reminder().visit("Dr. Lund · Tue 14:30").bring("Bring your insurance card.").time("NOW").on_action(move |i: &u32| said.set(format!("action {i}").into()))))
}

#[test]
fn visit_reminder_overrides_copy() {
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
