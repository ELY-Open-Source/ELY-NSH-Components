//! 2550 TaskProgressList: generated from compose; renders and answers its checks.

use ely_nsh_ai::{task_progress_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(task_progress_list().tasks(vec!["Read inbox".into(), "Draft reply".into()]).progress(vec![100.0, 40.0]).states(vec![2, 1]))))
}

#[test]
fn task_progress_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Draft reply/i").unwrap(), "missing {}; on screen: {:?}", "text:/Draft reply/i", app.screen().texts());
    assert!(app.screen().matches("text:RUNNING >> nth=0").unwrap(), "missing {}; on screen: {:?}", "text:RUNNING >> nth=0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TP_PERCENT".into(), "QV0S0 {value}".into()), ("TP_STATES".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("TP_TITLE".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(task_progress_list().tasks(vec!["Read inbox".into(), "Draft reply".into()]).progress(vec![100.0, 40.0]).states(vec![2, 1]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(task_progress_list().tasks(vec!["Read inbox".into(), "Draft reply".into()]).progress(vec![100.0, 40.0]).states(vec![2, 1]))))
}

#[test]
fn task_progress_list_overrides_copy() {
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
