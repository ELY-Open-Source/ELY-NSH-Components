//! 1124 NotificationSettings: generated from compose; renders and answers its checks.

use ely_nsh_saas::{notification_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(notification_settings().channels(vec!["Email".into(), "Slack".into()]).events(vec!["Invoice paid".into(), "Seat added".into()]).on(vec![vec![0], vec![]]).on_change(move |e: &ely_nsh_saas::NotificationSettingsEvent| { if let ely_nsh_saas::NotificationSettingsEvent::Change(c, v) = e { said.set(format!("ch {c} {v:?}").into()) } }))))
}

#[test]
fn notification_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SLACK").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:Seat added").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ch 1 [1]").unwrap(), "missing {}; on screen: {:?}", "text:said:ch 1 [1]", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("NS_CHANNELS".into(), "QV0S0".into()), ("NS_DIGEST".into(), "QV1S0".into()), ("NS_DIGESTS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("NS_EVENTS".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(notification_settings().channels(vec!["Email".into(), "Slack".into()]).events(vec!["Invoice paid".into(), "Seat added".into()]).on(vec![vec![0], vec![]]).on_change(move |e: &ely_nsh_saas::NotificationSettingsEvent| { if let ely_nsh_saas::NotificationSettingsEvent::Change(c, v) = e { said.set(format!("ch {c} {v:?}").into()) } }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(notification_settings().channels(vec!["Email".into(), "Slack".into()]).events(vec!["Invoice paid".into(), "Seat added".into()]).on(vec![vec![0], vec![]]).on_change(move |e: &ely_nsh_saas::NotificationSettingsEvent| { if let ely_nsh_saas::NotificationSettingsEvent::Change(c, v) = e { said.set(format!("ch {c} {v:?}").into()) } }))))
}

#[test]
fn notification_settings_overrides_copy() {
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
