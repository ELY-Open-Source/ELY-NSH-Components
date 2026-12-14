//! 1270 AiChatSidebar: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{ai_chat_sidebar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ai_chat_sidebar().authors(vec!["me".into(), "ai".into()]).messages(vec!["Why does this panic?".into(), "The index is out of range.".into()]).times(vec!["09:12".into(), "09:12".into()]).me("me").files(vec!["main.rs".into()]))))
}

#[test]
fn ai_chat_sidebar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:The index is out of range.").unwrap(), "missing {}; on screen: {:?}", "text:The index is out of range.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AS_ASK".into(), "QV0S0".into()), ("AS_ASK_HINT".into(), "QV1S0".into()), ("AS_COMPOSER_WORDS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 {n} {max} | QV2S4".into()), ("AS_CONTEXT".into(), "QV3S0".into()), ("AS_LABEL".into(), "QV4S0".into()), ("AS_TITLE".into(), "QV5S0".into()), ("AS_WORDS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 {n} | QV6S5".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ai_chat_sidebar().authors(vec!["me".into(), "ai".into()]).messages(vec!["Why does this panic?".into(), "The index is out of range.".into()]).times(vec!["09:12".into(), "09:12".into()]).me("me").files(vec!["main.rs".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(ai_chat_sidebar().authors(vec!["me".into(), "ai".into()]).messages(vec!["Why does this panic?".into(), "The index is out of range.".into()]).times(vec!["09:12".into(), "09:12".into()]).me("me").files(vec!["main.rs".into()]))))
}

#[test]
fn ai_chat_sidebar_overrides_copy() {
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
