//! 1173 IssueDetail: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{issue_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(issue_detail().title("Crash on load").number(7).report("It crashes.").facts(vec!["ada".into(), "bug".into(), "v2".into()]).on_toggle(move |b: &bool| said.set(format!("closed {b}").into())))))
}

#[test]
fn issue_detail_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CLOSE ISSUE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:closed true").unwrap(), "missing {}; on screen: {:?}", "text:said:closed true", app.screen().texts());
    assert!(app.screen().matches("text:CLOSED").unwrap(), "missing {}; on screen: {:?}", "text:CLOSED", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ID_ABOUT".into(), "QV0S0".into()), ("ID_NUMBER".into(), "QV1S0 {n}".into()), ("ID_STATES".into(), "QV2S0 | QV2S1".into()), ("ID_TERMS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("ID_THREAD".into(), "QV4S0".into()), ("ID_TOGGLE".into(), "QV5S0 | QV5S1".into()), ("ID_WORDS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(issue_detail().title("Crash on load").number(7).report("It crashes.").facts(vec!["ada".into(), "bug".into(), "v2".into()]).on_toggle(move |b: &bool| said.set(format!("closed {b}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(issue_detail().title("Crash on load").number(7).report("It crashes.").facts(vec!["ada".into(), "bug".into(), "v2".into()]).on_toggle(move |b: &bool| said.set(format!("closed {b}").into())))))
}

#[test]
fn issue_detail_overrides_copy() {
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
