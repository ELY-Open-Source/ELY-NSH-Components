//! 1907 ModeratorTools: generated from compose; renders and answers its checks.

use ely_nsh_social::{moderator_tools};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(moderator_tools().member("spammer42").on_timeout(move |i: &u32| said.set(format!("timeout {i}").into())))))
}

#[test]
fn moderator_tools_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TIMEOUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:timeout 0").unwrap(), "missing {}; on screen: {:?}", "text:said:timeout 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MT_BAN".into(), "QV0S0".into()), ("MT_CANCEL".into(), "QV1S0".into()), ("MT_KICK".into(), "QV2S0".into()), ("MT_KICKED".into(), "QV3S0".into()), ("MT_KICK_ASK".into(), "QV4S0".into()), ("MT_KICK_YES".into(), "QV5S0".into()), ("MT_META".into(), "QV6S0".into()), ("MT_SPAN".into(), "QV7S0".into()), ("MT_SPANS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3".into()), ("MT_TIMEOUT".into(), "QV9S0".into()), ("MT_TITLE".into(), "QV10S0 {name}".into()), ("MT_WARN".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(moderator_tools().member("spammer42").on_timeout(move |i: &u32| said.set(format!("timeout {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(moderator_tools().member("spammer42").on_timeout(move |i: &u32| said.set(format!("timeout {i}").into())))))
}

#[test]
fn moderator_tools_overrides_copy() {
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
