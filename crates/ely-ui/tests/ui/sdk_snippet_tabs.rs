//! 1222 SdkSnippetTabs: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{sdk_snippet_tabs};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sdk_snippet_tabs().languages(vec!["Rust".into(), "Go".into()]).installs(vec!["cargo add ely".into(), "go get ely".into()]).snippets(vec!["ely::run()".into(), "ely.Run()".into()])))
}

#[test]
fn sdk_snippet_tabs_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:GO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:go get ely").unwrap(), "missing {}; on screen: {:?}", "text:go get ely", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SN_COPY".into(), "QV0S0".into()), ("SN_LANGUAGE".into(), "QV1S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sdk_snippet_tabs().languages(vec!["Rust".into(), "Go".into()]).installs(vec!["cargo add ely".into(), "go get ely".into()]).snippets(vec!["ely::run()".into(), "ely.Run()".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sdk_snippet_tabs().languages(vec!["Rust".into(), "Go".into()]).installs(vec!["cargo add ely".into(), "go get ely".into()]).snippets(vec!["ely::run()".into(), "ely.Run()".into()])))
}

#[test]
fn sdk_snippet_tabs_overrides_copy() {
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
