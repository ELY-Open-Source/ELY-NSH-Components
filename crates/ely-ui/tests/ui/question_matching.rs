//! 0974 QuestionMatching: generated from compose; renders and answers its checks.

use ely_nsh_education::{question_matching};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_matching().prompts(vec!["H2O".into()]).matches(vec!["Water".into(), "Salt".into()]).answers(vec![0])))
}

#[test]
fn question_matching_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CHECK MATCHES").unwrap(), "missing {}; on screen: {:?}", "text:CHECK MATCHES", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("QM_CHECK".into(), "QV0S0".into()), ("QM_CLEAR".into(), "QV1S0".into()), ("QM_PICK".into(), "QV2S0".into()), ("QM_SCORE".into(), "QV3S0 {n} {total}".into()), ("QM_TASK".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_matching().prompts(vec!["H2O".into()]).matches(vec!["Water".into(), "Salt".into()]).answers(vec![0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_matching().prompts(vec!["H2O".into()]).matches(vec!["Water".into(), "Salt".into()]).answers(vec![0])))
}

#[test]
fn question_matching_overrides_copy() {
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
