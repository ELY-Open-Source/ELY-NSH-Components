//! 0624 PersonalizedFeed: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{personalized_feed};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(personalized_feed().names(vec!["LAMP".into()]).reasons(vec!["LIKE YOUR DESK".into()]).on_tab(move |i: &u32| said.set(format!("tab {i}").into()))))
}

#[test]
fn personalized_feed_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LIKE YOUR DESK").unwrap(), "missing {}; on screen: {:?}", "text:LIKE YOUR DESK", app.screen().texts());
    app.press("text:SAVED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tab 2").unwrap(), "missing {}; on screen: {:?}", "text:said:tab 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PF_ERROR".into(), "QV0S0".into()), ("PF_LABEL".into(), "QV1S0".into()), ("PF_LABELS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("PF_TABS".into(), "QV3S0".into()), ("PF_TAB_NAMES".into(), "QV4S0 | QV4S1 | QV4S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(personalized_feed().names(vec!["LAMP".into()]).reasons(vec!["LIKE YOUR DESK".into()]).on_tab(move |i: &u32| said.set(format!("tab {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(personalized_feed().names(vec!["LAMP".into()]).reasons(vec!["LIKE YOUR DESK".into()]).on_tab(move |i: &u32| said.set(format!("tab {i}").into()))))
}

#[test]
fn personalized_feed_overrides_copy() {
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
