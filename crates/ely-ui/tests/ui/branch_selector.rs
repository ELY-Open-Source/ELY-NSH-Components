//! 1165 BranchSelector: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{branch_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(branch_selector().branches(vec!["main".into(), "dev".into()]).tags(vec!["v1.0".into()]).current("main")))
}

#[test]
fn branch_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MAIN").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:TAGS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:FIND REF").unwrap(), "missing {}; on screen: {:?}", "text:FIND REF", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BS_CLOSE".into(), "QV0S0".into()), ("BS_CREATE".into(), "QV1S0 {name}".into()), ("BS_FIND".into(), "QV2S0".into()), ("BS_FIND_HINT".into(), "QV3S0".into()), ("BS_KIND".into(), "QV4S0".into()), ("BS_KINDS".into(), "QV5S0 | QV5S1".into()), ("BS_NONE".into(), "QV6S0".into()), ("BS_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(branch_selector().branches(vec!["main".into(), "dev".into()]).tags(vec!["v1.0".into()]).current("main")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(branch_selector().branches(vec!["main".into(), "dev".into()]).tags(vec!["v1.0".into()]).current("main")))
}

#[test]
fn branch_selector_overrides_copy() {
    let mut pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    pre_app.press("text:MAIN").unwrap();
    assert!(pre_app.settle(), "the app never settled");
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    live.press("text:MAIN").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
