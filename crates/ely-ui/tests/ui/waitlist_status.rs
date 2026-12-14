//! 1013 WaitlistStatus: generated from compose; renders and answers its checks.

use ely_nsh_education::{waitlist_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(waitlist_status().course("BIO 101-A").place(4).on_leave(move || said.set("leave".into()))))
}

#[test]
fn waitlist_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LEAVE WAITLIST").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:LEAVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:leave").unwrap(), "missing {}; on screen: {:?}", "text:said:leave", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WL_CANCEL".into(), "QV0S0".into()), ("WL_CONFIRM".into(), "QV1S0".into()), ("WL_FREED".into(), "QV2S0".into()), ("WL_INDEX".into(), "QV3S0".into()), ("WL_LEAVE".into(), "QV4S0".into()), ("WL_LEFT".into(), "QV5S0".into()), ("WL_NONE".into(), "QV6S0".into()), ("WL_PLACE".into(), "QV7S0".into()), ("WL_PROMPT".into(), "QV8S0".into()), ("WL_TREND".into(), "QV9S0".into()), ("WL_UNIT".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(waitlist_status().course("BIO 101-A").place(4).on_leave(move || said.set("leave".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(waitlist_status().course("BIO 101-A").place(4).on_leave(move || said.set("leave".into()))))
}

#[test]
fn waitlist_status_overrides_copy() {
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
