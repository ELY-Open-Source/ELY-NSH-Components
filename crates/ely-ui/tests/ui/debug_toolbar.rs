//! 1262 DebugToolbar: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{debug_toolbar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(debug_toolbar().halted(true).location("main.rs:12").on_use(move |i: &u32| said.set(format!("use {i}").into()))))
}

#[test]
fn debug_toolbar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Stop").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:use 5").unwrap(), "missing {}; on screen: {:?}", "text:said:use 5", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DB_AT".into(), "QV0S0 {where}".into()), ("DB_GROUPS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("DB_LABEL".into(), "QV2S0".into()), ("DB_MORE".into(), "QV3S0".into()), ("DB_PAUSE".into(), "QV4S0".into()), ("DB_RUNNING".into(), "QV5S0".into()), ("DB_STATES".into(), "QV6S0 | QV6S1".into()), ("DB_TOOLS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 | QV7S5".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(debug_toolbar().halted(true).location("main.rs:12").on_use(move |i: &u32| said.set(format!("use {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(debug_toolbar().halted(true).location("main.rs:12").on_use(move |i: &u32| said.set(format!("use {i}").into()))))
}

#[test]
fn debug_toolbar_overrides_copy() {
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
