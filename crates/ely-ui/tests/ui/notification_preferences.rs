//! 0472 NotificationPreferences: generated from compose; renders and answers its checks.

use ely_nsh_finance::{notification_preferences};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(notification_preferences().values(vec![vec![0]]).on_change(move |e: &ely_nsh_finance::NotificationPreferencesEvent| { let ely_nsh_finance::NotificationPreferencesEvent::Change(a, b, c) = e; said.set(format!("pref {a} {b} {c}").into()) })))
}

#[test]
fn notification_preferences_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Quiet hours start").unwrap(), "missing {}; on screen: {:?}", "label:Quiet hours start", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("NP_CHANNELS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("NP_EVENTS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("NP_OFF".into(), "QV2S0".into()), ("NP_ON".into(), "QV3S0".into()), ("NP_QUIET_FROM".into(), "QV4S0".into()), ("NP_QUIET_TO".into(), "QV5S0".into()), ("NP_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(notification_preferences().values(vec![vec![0]]).on_change(move |e: &ely_nsh_finance::NotificationPreferencesEvent| { let ely_nsh_finance::NotificationPreferencesEvent::Change(a, b, c) = e; said.set(format!("pref {a} {b} {c}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(notification_preferences().values(vec![vec![0]]).on_change(move |e: &ely_nsh_finance::NotificationPreferencesEvent| { let ely_nsh_finance::NotificationPreferencesEvent::Change(a, b, c) = e; said.set(format!("pref {a} {b} {c}").into()) })))
}

#[test]
fn notification_preferences_overrides_copy() {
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
