//! 2628 ContentPolicyLog: generated from compose; renders and answers its checks.

use ely_nsh_ai::{content_policy_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(content_policy_log().filters(vec!["Blocked".into()]).rows(vec![vec!["09:12".into(), "Self-harm".into(), "Blocked".into(), "...".into()]]).on_clear(move || said.set("clear".into())))))
}

#[test]
fn content_policy_log_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:09:12").unwrap(), "missing {}; on screen: {:?}", "text:09:12", app.screen().texts());
    app.press("text:CLEAR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clear").unwrap(), "missing {}; on screen: {:?}", "text:said:clear", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CP_ADD".into(), "QV0S0".into()), ("CP_CLEAR".into(), "QV1S0".into()), ("CP_COLUMNS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("CP_COUNT".into(), "QV3S0 {n}".into()), ("CP_EMPTY".into(), "QV4S0".into()), ("CP_FILTERS".into(), "QV5S0".into()), ("CP_REMOVE".into(), "QV6S0 {name}".into()), ("CP_SORT".into(), "QV7S0 {column}".into()), ("CP_TITLE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(content_policy_log().filters(vec!["Blocked".into()]).rows(vec![vec!["09:12".into(), "Self-harm".into(), "Blocked".into(), "...".into()]]).on_clear(move || said.set("clear".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(content_policy_log().filters(vec!["Blocked".into()]).rows(vec![vec!["09:12".into(), "Self-harm".into(), "Blocked".into(), "...".into()]]).on_clear(move || said.set("clear".into())))))
}

#[test]
fn content_policy_log_overrides_copy() {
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
