//! 1037 LearningGoals: generated from compose; renders and answers its checks.

use ely_nsh_education::{learning_goals};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(learning_goals().goals(vec!["Finish unit 3".into(), "Read 2 books".into()]).dates(vec!["20 Dec".into(), "31 Dec".into()]).met(vec!["Finish unit 3".into()])))
}

#[test]
fn learning_goals_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:FINISH UNIT 3").unwrap(), "missing {}; on screen: {:?}", "text:FINISH UNIT 3", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LG_ADD".into(), "QV0S0".into()), ("LG_FORMAT".into(), "QV1S0 {value}".into()), ("LG_HINT".into(), "QV2S0".into()), ("LG_LABEL".into(), "QV3S0".into()), ("LG_MET".into(), "QV4S0".into()), ("LG_NEW".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(learning_goals().goals(vec!["Finish unit 3".into(), "Read 2 books".into()]).dates(vec!["20 Dec".into(), "31 Dec".into()]).met(vec!["Finish unit 3".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(learning_goals().goals(vec!["Finish unit 3".into(), "Read 2 books".into()]).dates(vec!["20 Dec".into(), "31 Dec".into()]).met(vec!["Finish unit 3".into()])))
}

#[test]
fn learning_goals_overrides_copy() {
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
