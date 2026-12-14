//! 0956 AttendanceRoll: generated from compose; renders and answers its checks.

use ely_nsh_education::{attendance_roll};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(attendance_roll().date("Mon 12 Jan").names(vec!["Omar".into(), "Lina".into()]).numbers(vec!["01".into(), "02".into()]).on_submit(move |v: &Vec<String>| said.set(format!("submit {}", v.len()).into()))))
}

#[test]
fn attendance_roll_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MARK ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE ROLL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:submit 2").unwrap(), "missing {}; on screen: {:?}", "text:said:submit 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AR_ALL".into(), "QV0S0".into()), ("AR_COUNTS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("AR_INDEX".into(), "QV2S0".into()), ("AR_LABEL".into(), "QV3S0".into()), ("AR_SUBMIT".into(), "QV4S0".into()), ("AR_TOTALS".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(attendance_roll().date("Mon 12 Jan").names(vec!["Omar".into(), "Lina".into()]).numbers(vec!["01".into(), "02".into()]).on_submit(move |v: &Vec<String>| said.set(format!("submit {}", v.len()).into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(attendance_roll().date("Mon 12 Jan").names(vec!["Omar".into(), "Lina".into()]).numbers(vec!["01".into(), "02".into()]).on_submit(move |v: &Vec<String>| said.set(format!("submit {}", v.len()).into()))))
}

#[test]
fn attendance_roll_overrides_copy() {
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
