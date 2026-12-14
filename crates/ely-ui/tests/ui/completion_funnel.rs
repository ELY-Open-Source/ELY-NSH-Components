//! 1033 CompletionFunnel: generated from compose; renders and answers its checks.

use ely_nsh_education::{completion_funnel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(completion_funnel().stages(vec!["Enrolled".into(), "Finished".into()]).counts(vec![400.0, 100.0])))
}

#[test]
fn completion_funnel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ENROLLED").unwrap(), "missing {}; on screen: {:?}", "text:ENROLLED", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CF2_FUNNEL".into(), "QV0S0".into()), ("CF2_LEFT".into(), "QV1S0".into()), ("CF2_PERCENT".into(), "QV2S0".into()), ("CF2_RATE".into(), "QV3S0".into()), ("CF2_SERIES".into(), "QV4S0".into()), ("CF2_UNIT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(completion_funnel().stages(vec!["Enrolled".into(), "Finished".into()]).counts(vec![400.0, 100.0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(completion_funnel().stages(vec!["Enrolled".into(), "Finished".into()]).counts(vec![400.0, 100.0])))
}

#[test]
fn completion_funnel_overrides_copy() {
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
