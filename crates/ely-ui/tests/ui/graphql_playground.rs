//! 1221 GraphqlPlayground: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{graphql_playground};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(graphql_playground().operations(vec!["Me".into()]).queries(vec!["{ me { id } }".into()]).result("{}").on_run(move |q: &String| said.set(format!("run {}", q.len()).into())))))
}

#[test]
fn graphql_playground_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RUN QUERY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run 13").unwrap(), "missing {}; on screen: {:?}", "text:said:run 13", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GQ_CHECKED".into(), "QV0S0 {item}".into()), ("GQ_COLLAPSE".into(), "QV1S0".into()), ("GQ_COPIED".into(), "QV2S0".into()), ("GQ_COPY".into(), "QV3S0".into()), ("GQ_EDITOR_WORDS".into(), "QV4S0 {line} {col} | QV4S1 | QV4S2 | QV4S3".into()), ("GQ_EXPAND".into(), "QV5S0".into()), ("GQ_FILE".into(), "QV6S0".into()), ("GQ_QUERY".into(), "QV7S0".into()), ("GQ_RESULT".into(), "QV8S0".into()), ("GQ_RUN".into(), "QV9S0".into()), ("GQ_SAVED".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(graphql_playground().operations(vec!["Me".into()]).queries(vec!["{ me { id } }".into()]).result("{}").on_run(move |q: &String| said.set(format!("run {}", q.len()).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(graphql_playground().operations(vec!["Me".into()]).queries(vec!["{ me { id } }".into()]).result("{}").on_run(move |q: &String| said.set(format!("run {}", q.len()).into())))))
}

#[test]
fn graphql_playground_overrides_copy() {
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
