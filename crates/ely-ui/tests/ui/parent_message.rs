//! 0998 ParentMessage: generated from compose; renders and answers its checks.

use ely_nsh_education::{parent_message};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(parent_message().guardian("M. Haddad").student("Lina")))
}

#[test]
fn parent_message_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:M. Haddad").unwrap(), "missing {}; on screen: {:?}", "text:M. Haddad", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PM_CLEAR".into(), "QV0S0".into()), ("PM_HEADER".into(), "QV1S0".into()), ("PM_HINT".into(), "QV2S0".into()), ("PM_MESSAGE".into(), "QV3S0".into()), ("PM_PICK".into(), "QV4S0".into()), ("PM_REPLY".into(), "QV5S0".into()), ("PM_SEND".into(), "QV6S0".into()), ("PM_TEMPLATE".into(), "QV7S0".into()), ("PM_TEMPLATES".into(), "QV8S0 | QV8S1 | QV8S2".into()), ("PM_TEMPLATE_TEXTS".into(), "QV9S0 | QV9S1 | QV9S2".into()), ("PM_TERMS".into(), "QV10S0 | QV10S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(parent_message().guardian("M. Haddad").student("Lina")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(parent_message().guardian("M. Haddad").student("Lina")))
}

#[test]
fn parent_message_overrides_copy() {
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
