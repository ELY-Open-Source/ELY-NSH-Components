//! 1172 IssueList: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{issue_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(issue_list().titles(vec!["Crash on load".into(), "Typo".into()]).numbers(vec![7, 8]).tags(vec!["bug".into(), "docs".into()]).closed(vec![1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn issue_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().matches("text:/typo/i").unwrap(), "still shows {}; on screen: {:?}", "text:/typo/i", app.screen().texts());
    app.press("text:CRASH ON LOAD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IL_CLEAR".into(), "QV0S0".into()), ("IL_FIND".into(), "QV1S0".into()), ("IL_FIND_HINT".into(), "QV2S0".into()), ("IL_LABEL".into(), "QV3S0".into()), ("IL_LINE".into(), "QV4S0 {n} {labels}".into()), ("IL_NEW".into(), "QV5S0".into()), ("IL_NONE".into(), "QV6S0".into()), ("IL_STATES".into(), "QV7S0 | QV7S1".into()), ("IL_VIEWS".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(issue_list().titles(vec!["Crash on load".into(), "Typo".into()]).numbers(vec![7, 8]).tags(vec!["bug".into(), "docs".into()]).closed(vec![1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(issue_list().titles(vec!["Crash on load".into(), "Typo".into()]).numbers(vec![7, 8]).tags(vec!["bug".into(), "docs".into()]).closed(vec![1]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn issue_list_overrides_copy() {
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
