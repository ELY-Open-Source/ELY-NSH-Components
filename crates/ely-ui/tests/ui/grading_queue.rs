//! 0995 GradingQueue: generated from compose; renders and answers its checks.

use ely_nsh_education::{grading_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(grading_queue().names(vec!["Omar".into(), "Lina".into()]).works(vec!["Essay · 09:12".into(), "Essay · 08:40".into()]).states(vec![0, 1])))
}

#[test]
fn grading_queue_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:OMAR").unwrap(), "missing {}; on screen: {:?}", "text:OMAR", app.screen().texts());
    assert!(!app.screen().matches("text:LINA").unwrap(), "still shows {}; on screen: {:?}", "text:LINA", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GQ_EMPTY".into(), "QV0S0".into()), ("GQ_FORMAT".into(), "QV1S0 {value}".into()), ("GQ_LABEL".into(), "QV2S0".into()), ("GQ_MARKED".into(), "QV3S0".into()), ("GQ_NEXT".into(), "QV4S0".into()), ("GQ_TABS".into(), "QV5S0".into()), ("GQ_TAB_NAMES".into(), "QV6S0 | QV6S1 | QV6S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(grading_queue().names(vec!["Omar".into(), "Lina".into()]).works(vec!["Essay · 09:12".into(), "Essay · 08:40".into()]).states(vec![0, 1])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(grading_queue().names(vec!["Omar".into(), "Lina".into()]).works(vec!["Essay · 09:12".into(), "Essay · 08:40".into()]).states(vec![0, 1])))
}

#[test]
fn grading_queue_overrides_copy() {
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
