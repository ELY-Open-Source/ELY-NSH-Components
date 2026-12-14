//! 0865 NursingTaskList: generated from compose; renders and answers its checks.

use ely_nsh_medical::{nursing_task_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(nursing_task_list().tasks(vec!["08:00 4A-01 Insulin".into()]).lanes(vec![0])))
}

#[test]
fn nursing_task_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:08:00 4A-01 INSULIN").unwrap(), "missing {}; on screen: {:?}", "text:08:00 4A-01 INSULIN", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("NT_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("NT_EMPTY".into(), "QV1S0".into()), ("NT_LABEL".into(), "QV2S0".into()), ("NT_OVERDUE".into(), "QV3S0 {n}".into()), ("NT_SHIFT".into(), "QV4S0 {card} {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(nursing_task_list().tasks(vec!["08:00 4A-01 Insulin".into()]).lanes(vec![0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(nursing_task_list().tasks(vec!["08:00 4A-01 Insulin".into()]).lanes(vec![0])))
}

#[test]
fn nursing_task_list_overrides_copy() {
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
