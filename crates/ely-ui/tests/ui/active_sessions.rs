//! 1956 ActiveSessions: generated from compose; renders and answers its checks.

use ely_nsh_social::{active_sessions};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(active_sessions().devices(vec!["Laptop".into()]).places(vec!["Oslo".into()]).times(vec!["Now".into()]))))
}

#[test]
fn active_sessions_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Oslo").unwrap(), "missing {}; on screen: {:?}", "text:Oslo", app.screen().texts());
    assert!(app.screen().matches("text:Select a session to inspect or sign out.").unwrap(), "missing {}; on screen: {:?}", "text:Select a session to inspect or sign out.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AX_ALL".into(), "QV0S0".into()), ("AX_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("AX_EMPTY".into(), "QV2S0".into()), ("AX_LABEL".into(), "QV3S0".into()), ("AX_MARK".into(), "QV4S0 {device}".into()), ("AX_OUT".into(), "QV5S0 {device}".into()), ("AX_PICK".into(), "QV6S0".into()), ("AX_SORT".into(), "QV7S0 {column}".into()), ("AX_THIS".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(active_sessions().devices(vec!["Laptop".into()]).places(vec!["Oslo".into()]).times(vec!["Now".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(active_sessions().devices(vec!["Laptop".into()]).places(vec!["Oslo".into()]).times(vec!["Now".into()]))))
}

#[test]
fn active_sessions_overrides_copy() {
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
