//! 1166 PullRequestCard: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{pull_request_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pull_request_card().title("Add file tree").number(42).author("ada").checks(vec![3, 4]).on_open(move || said.set("open".into()))))
}

#[test]
fn pull_request_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OPEN PR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open").unwrap(), "missing {}; on screen: {:?}", "text:said:open", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PR_BY".into(), "QV0S0 {n} {author}".into()), ("PR_CHECKS".into(), "QV1S0".into()), ("PR_CHECKS_FORMAT".into(), "QV2S0 {value}".into()), ("PR_COMMENTS".into(), "QV3S0".into()), ("PR_COMMENTS_SAY".into(), "QV4S0 {n}".into()), ("PR_MORE".into(), "QV5S0 {n}".into()), ("PR_MORE_SAY".into(), "QV6S0 {n}".into()), ("PR_OPEN".into(), "QV7S0".into()), ("PR_REVIEWERS".into(), "QV8S0".into()), ("PR_STATES".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pull_request_card().title("Add file tree").number(42).author("ada").checks(vec![3, 4]).on_open(move || said.set("open".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pull_request_card().title("Add file tree").number(42).author("ada").checks(vec![3, 4]).on_open(move || said.set("open".into()))))
}

#[test]
fn pull_request_card_overrides_copy() {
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
