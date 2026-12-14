//! 0970 AssignmentSubmit: generated from compose; renders and answers its checks.

use ely_nsh_education::{assignment_submit};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(assignment_submit().title("Essay: Rivers").files(vec!["rivers.docx".into()]).sizes(vec![48000.0]).on_submit(move |_: &String| said.set("submit".into()))))
}

#[test]
fn assignment_submit_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:This is my own work").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT WORK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:submit").unwrap(), "missing {}; on screen: {:?}", "text:said:submit", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AS_ACCEPT".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("AS_DROP".into(), "QV1S0".into()), ("AS_DROP_WORDS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 {n} | QV2S5".into()), ("AS_FILES".into(), "QV3S0".into()), ("AS_FILE_WORDS".into(), "QV4S0 {name} | QV4S1 {name} | QV4S2 | QV4S3 | QV4S4 {n} | QV4S5 | QV4S6 | QV4S7 | QV4S8".into()), ("AS_INDEX".into(), "QV5S0".into()), ("AS_NOTE".into(), "QV6S0".into()), ("AS_NOTE_HINT".into(), "QV7S0".into()), ("AS_PLEDGE".into(), "QV8S0".into()), ("AS_SUBMIT".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(assignment_submit().title("Essay: Rivers").files(vec!["rivers.docx".into()]).sizes(vec![48000.0]).on_submit(move |_: &String| said.set("submit".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(assignment_submit().title("Essay: Rivers").files(vec!["rivers.docx".into()]).sizes(vec![48000.0]).on_submit(move |_: &String| said.set("submit".into()))))
}

#[test]
fn assignment_submit_overrides_copy() {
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
