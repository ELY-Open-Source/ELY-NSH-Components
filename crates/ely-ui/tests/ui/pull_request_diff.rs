//! 1167 PullRequestDiff: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{pull_request_diff};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(pull_request_diff().files(vec!["a.rs".into(), "b.rs".into()]).befores(vec!["x".into(), "y".into()]).afters(vec!["x\nz".into(), "w".into()]).on_viewed(move |e: &ely_nsh_devtools::PullRequestDiffEvent| { let ely_nsh_devtools::PullRequestDiffEvent::Viewed(f, v) = e; said.set(format!("viewed {f} {v}").into()) }))))
}

#[test]
fn pull_request_diff_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:VIEWED").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:viewed 0 true").unwrap(), "missing {}; on screen: {:?}", "text:said:viewed 0 true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PD_COUNTS".into(), "QV0S0 {n} | QV0S1 {n}".into()), ("PD_FILES".into(), "QV1S0".into()), ("PD_LABEL".into(), "QV2S0".into()), ("PD_MODES".into(), "QV3S0 | QV3S1".into()), ("PD_SIDES".into(), "QV4S0 | QV4S1".into()), ("PD_TALLY".into(), "QV5S0 {added} {removed}".into()), ("PD_VIEWED".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(pull_request_diff().files(vec!["a.rs".into(), "b.rs".into()]).befores(vec!["x".into(), "y".into()]).afters(vec!["x\nz".into(), "w".into()]).on_viewed(move |e: &ely_nsh_devtools::PullRequestDiffEvent| { let ely_nsh_devtools::PullRequestDiffEvent::Viewed(f, v) = e; said.set(format!("viewed {f} {v}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(pull_request_diff().files(vec!["a.rs".into(), "b.rs".into()]).befores(vec!["x".into(), "y".into()]).afters(vec!["x\nz".into(), "w".into()]).on_viewed(move |e: &ely_nsh_devtools::PullRequestDiffEvent| { let ely_nsh_devtools::PullRequestDiffEvent::Viewed(f, v) = e; said.set(format!("viewed {f} {v}").into()) }))))
}

#[test]
fn pull_request_diff_overrides_copy() {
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
