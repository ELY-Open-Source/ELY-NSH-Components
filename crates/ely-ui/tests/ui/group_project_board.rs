//! 0966 GroupProjectBoard: generated from compose; renders and answers its checks.

use ely_nsh_education::{group_project_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(group_project_board().project("River study").members(vec!["Omar".into()]).tasks(vec!["Collect samples".into(), "Write intro".into()]).lanes(vec![2, 0])))
}

#[test]
fn group_project_board_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:COLLECT SAMPLES").unwrap(), "missing {}; on screen: {:?}", "text:COLLECT SAMPLES", app.screen().texts());
    assert!(app.screen().matches("text:WRITE INTRO").unwrap(), "missing {}; on screen: {:?}", "text:WRITE INTRO", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GP_ADD".into(), "QV0S0".into()), ("GP_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("GP_DONE".into(), "QV2S0".into()), ("GP_EMPTY".into(), "QV3S0".into()), ("GP_FORMAT".into(), "QV4S0 {value}".into()), ("GP_LABEL".into(), "QV5S0".into()), ("GP_MORE".into(), "QV6S0 {n}".into()), ("GP_OVERFLOW".into(), "QV7S0 {n}".into()), ("GP_SHIFT".into(), "QV8S0 {card} {column}".into()), ("GP_TEAM".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(group_project_board().project("River study").members(vec!["Omar".into()]).tasks(vec!["Collect samples".into(), "Write intro".into()]).lanes(vec![2, 0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(group_project_board().project("River study").members(vec!["Omar".into()]).tasks(vec!["Collect samples".into(), "Write intro".into()]).lanes(vec![2, 0])))
}

#[test]
fn group_project_board_overrides_copy() {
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
