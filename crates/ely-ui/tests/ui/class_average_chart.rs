//! 1035 ClassAverageChart: generated from compose; renders and answers its checks.

use ely_nsh_education::{class_average_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(class_average_chart().classes(vec!["7A".into(), "7B".into()]).assessments(vec!["Q1".into(), "Q2".into()]).averages(vec![vec![70.0, 74.0], vec![66.0, 71.0]]).target(72.0)))
}

#[test]
fn class_average_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:7B").unwrap(), "missing {}; on screen: {:?}", "text:7B", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CA_HIDDEN".into(), "QV0S0".into()), ("CA_LABEL".into(), "QV1S0".into()), ("CA_LEGEND".into(), "QV2S0".into()), ("CA_TARGET".into(), "QV3S0".into()), ("CA_UNIT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(class_average_chart().classes(vec!["7A".into(), "7B".into()]).assessments(vec!["Q1".into(), "Q2".into()]).averages(vec![vec![70.0, 74.0], vec![66.0, 71.0]]).target(72.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(class_average_chart().classes(vec!["7A".into(), "7B".into()]).assessments(vec!["Q1".into(), "Q2".into()]).averages(vec![vec![70.0, 74.0], vec![66.0, 71.0]]).target(72.0)))
}

#[test]
fn class_average_chart_overrides_copy() {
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
