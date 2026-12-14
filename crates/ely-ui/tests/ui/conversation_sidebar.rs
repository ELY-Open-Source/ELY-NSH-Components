//! 2536 ConversationSidebar: generated from compose; renders and answers its checks.

use ely_nsh_ai::{conversation_sidebar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(conversation_sidebar().rows(vec!["Trip plan".into(), "Tax memo".into()]).counts(vec![1, 1, 0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn conversation_sidebar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Tax memo").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CS_CLEAR".into(), "QV0S0".into()), ("CS_HINT".into(), "QV1S0".into()), ("CS_LIST".into(), "QV2S0".into()), ("CS_NEW".into(), "QV3S0".into()), ("CS_SEARCH".into(), "QV4S0".into()), ("CS_SECTIONS".into(), "QV5S0 | QV5S1 | QV5S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(conversation_sidebar().rows(vec!["Trip plan".into(), "Tax memo".into()]).counts(vec![1, 1, 0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(conversation_sidebar().rows(vec!["Trip plan".into(), "Tax memo".into()]).counts(vec![1, 1, 0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn conversation_sidebar_overrides_copy() {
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
