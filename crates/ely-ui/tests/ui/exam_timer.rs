//! 0978 ExamTimer: generated from compose; renders and answers its checks.

use ely_nsh_education::{exam_timer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exam_timer().starts(0.0).ends(1.0)))
}

#[test]
fn exam_timer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Less than 5 minutes remaining. Review and submit your answers.").unwrap(), "missing {}; on screen: {:?}", "text:Less than 5 minutes remaining. Review and submit your answers.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ET_LEFT".into(), "QV0S0".into()), ("ET_NOTE".into(), "QV1S0".into()), ("ET_OVER".into(), "QV2S0".into()), ("ET_READOUT".into(), "QV3S0 {value}".into()), ("ET_UNITS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("ET_USED".into(), "QV5S0".into()), ("ET_WARNING".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exam_timer().starts(0.0).ends(1.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exam_timer().starts(0.0).ends(1.0)))
}

#[test]
fn exam_timer_overrides_copy() {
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
