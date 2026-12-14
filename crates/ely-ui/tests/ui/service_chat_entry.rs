//! 0659 ServiceChatEntry: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{service_chat_entry};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(service_chat_entry().agents(3).wait("2 MIN").topics(vec!["MY ORDER".into()]).on_start(move |i: &u32| said.set(format!("start {i}").into()))))
}

#[test]
fn service_chat_entry_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUPPORT CHAT").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:MY ORDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start 0").unwrap(), "missing {}; on screen: {:?}", "text:said:start 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CE_CLOSE".into(), "QV0S0".into()), ("CE_OFFLINE".into(), "QV1S0".into()), ("CE_ONLINE".into(), "QV2S0".into()), ("CE_OPEN".into(), "QV3S0".into()), ("CE_TITLE".into(), "QV4S0".into()), ("CE_WAIT".into(), "QV5S0 {wait}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(service_chat_entry().agents(3).wait("2 MIN").topics(vec!["MY ORDER".into()]).on_start(move |i: &u32| said.set(format!("start {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(service_chat_entry().agents(3).wait("2 MIN").topics(vec!["MY ORDER".into()]).on_start(move |i: &u32| said.set(format!("start {i}").into()))))
}

#[test]
fn service_chat_entry_overrides_copy() {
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
