//! 0990 Gradebook: generated from compose; renders and answers its checks.

use ely_nsh_education::{gradebook};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(gradebook().assignments(vec!["Quiz 1".into(), "Essay".into()]).students(vec!["Omar".into()]).marks(vec![vec!["80".into(), "90".into()]])))
}

#[test]
fn gradebook_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:85.0").unwrap(), "missing {}; on screen: {:?}", "text:85.0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GB_AVERAGE".into(), "QV0S0".into()), ("GB_CLASS".into(), "QV1S0 {mean}".into()), ("GB_EDIT".into(), "QV2S0 {cell}".into()), ("GB_INVALID".into(), "QV3S0".into()), ("GB_LABEL".into(), "QV4S0".into()), ("GB_STUDENT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(gradebook().assignments(vec!["Quiz 1".into(), "Essay".into()]).students(vec!["Omar".into()]).marks(vec![vec!["80".into(), "90".into()]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(gradebook().assignments(vec!["Quiz 1".into(), "Essay".into()]).students(vec!["Omar".into()]).marks(vec![vec!["80".into(), "90".into()]])))
}

#[test]
fn gradebook_overrides_copy() {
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
