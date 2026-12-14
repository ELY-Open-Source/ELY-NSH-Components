//! 1834 CheckInReminder: generated from compose; renders and answers its checks.

use ely_nsh_travel::{check_in_reminder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(check_in_reminder().flight("TP 1351 at 07:40").on_action(move |i: &u32| said.set(format!("key {i}").into())))))
}

#[test]
fn check_in_reminder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/Check in/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 0").unwrap(), "missing {}; on screen: {:?}", "text:said:key 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CI_ACTIONS".into(), "QV0S0 | QV0S1".into()), ("CI_DISMISS".into(), "QV1S0".into()), ("CI_OPENS".into(), "QV2S0".into()), ("CI_OPEN_NOW".into(), "QV3S0".into()), ("CI_TIME".into(), "QV4S0".into()), ("CI_TITLE".into(), "QV5S0".into()), ("CI_UNITS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("CI_UNREAD".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_travel::copy::register();
    ely_nsh_base::copy::set("travel", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(check_in_reminder().flight("TP 1351 at 07:40").on_action(move |i: &u32| said.set(format!("key {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_travel::copy::register(); ely_nsh_base::copy::set("travel", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(check_in_reminder().flight("TP 1351 at 07:40").on_action(move |i: &u32| said.set(format!("key {i}").into())))))
}

#[test]
fn check_in_reminder_overrides_copy() {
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
