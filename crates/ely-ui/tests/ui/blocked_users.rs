//! 1899 BlockedUsers: generated from compose; renders and answers its checks.

use ely_nsh_social::{blocked_users};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(blocked_users().names(vec!["Spam Bot".into()]).dates(vec!["1 May".into()]).on_unblock(move |i: &u32| said.set(format!("unblock {i}").into())))))
}

#[test]
fn blocked_users_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:UNBLOCK").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:UNBLOCK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:unblock 0").unwrap(), "missing {}; on screen: {:?}", "text:said:unblock 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BU_ASK".into(), "QV0S0 {name}".into()), ("BU_CANCEL".into(), "QV1S0".into()), ("BU_CONFIRM".into(), "QV2S0".into()), ("BU_COUNT".into(), "QV3S0 {n}".into()), ("BU_DONE".into(), "QV4S0".into()), ("BU_EMPTY".into(), "QV5S0".into()), ("BU_EMPTY_BODY".into(), "QV6S0".into()), ("BU_TITLE".into(), "QV7S0".into()), ("BU_UNBLOCK".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(blocked_users().names(vec!["Spam Bot".into()]).dates(vec!["1 May".into()]).on_unblock(move |i: &u32| said.set(format!("unblock {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(blocked_users().names(vec!["Spam Bot".into()]).dates(vec!["1 May".into()]).on_unblock(move |i: &u32| said.set(format!("unblock {i}").into())))))
}

#[test]
fn blocked_users_overrides_copy() {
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
