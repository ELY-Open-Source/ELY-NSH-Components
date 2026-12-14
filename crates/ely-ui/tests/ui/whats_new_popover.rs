//! 1142 WhatsNewPopover: generated from compose; renders and answers its checks.

use ely_nsh_saas::{whats_new_popover};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(whats_new_popover().titles(vec!["Dark mode".into()]).dates(vec!["2 Dec".into()]).unseen(1).on_seen(move || said.set("seen".into()))))
}

#[test]
fn whats_new_popover_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:WHAT'S NEW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:seen").unwrap(), "missing {}; on screen: {:?}", "text:said:seen", app.screen().texts());
    assert!(app.screen().matches("text:DARK MODE").unwrap(), "missing {}; on screen: {:?}", "text:DARK MODE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WN_ALL".into(), "QV0S0".into()), ("WN_ANNOUNCE".into(), "QV1S0 {n}".into()), ("WN_CLOSE".into(), "QV2S0".into()), ("WN_COUNT".into(), "QV3S0".into()), ("WN_LABEL".into(), "QV4S0".into()), ("WN_NONE".into(), "QV5S0".into()), ("WN_OPEN".into(), "QV6S0".into()), ("WN_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(whats_new_popover().titles(vec!["Dark mode".into()]).dates(vec!["2 Dec".into()]).unseen(1).on_seen(move || said.set("seen".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(whats_new_popover().titles(vec!["Dark mode".into()]).dates(vec!["2 Dec".into()]).unseen(1).on_seen(move || said.set("seen".into()))))
}

#[test]
fn whats_new_popover_overrides_copy() {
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
