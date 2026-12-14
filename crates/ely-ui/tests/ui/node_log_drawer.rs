//! 2613 NodeLogDrawer: generated from compose; renders and answers its checks.

use ely_nsh_ai::{node_log_drawer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(node_log_drawer().open(true).node("Summarize").lines(vec!["INFO: 180 tokens".into()]))))
}

#[test]
fn node_log_drawer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/180 tokens/").unwrap(), "missing {}; on screen: {:?}", "text:/180 tokens/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ND_CLOSE".into(), "QV0S0".into()), ("ND_COPY".into(), "QV1S0".into()), ("ND_FILTER".into(), "QV2S0".into()), ("ND_FOLLOW".into(), "QV3S0".into()), ("ND_GRAB".into(), "QV4S0".into()), ("ND_LEVELS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("ND_LOG".into(), "QV6S0".into()), ("ND_PAUSED".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(node_log_drawer().open(true).node("Summarize").lines(vec!["INFO: 180 tokens".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(node_log_drawer().open(true).node("Summarize").lines(vec!["INFO: 180 tokens".into()]))))
}

#[test]
fn node_log_drawer_overrides_copy() {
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
