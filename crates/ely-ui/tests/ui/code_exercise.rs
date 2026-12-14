//! 0945 CodeExercise: generated from compose; renders and answers its checks.

use ely_nsh_education::{code_exercise};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(code_exercise().brief("Return the mean.").filename("mean.py").value("def mean(xs):").output(vec!["2 of 3 checks passed".into()]).on_run(move |c: &String| said.set(format!("run {c}").into()))))
}

#[test]
fn code_exercise_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:2 of 3 checks passed").unwrap(), "missing {}; on screen: {:?}", "text:2 of 3 checks passed", app.screen().texts());
    app.press("text:RUN CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run def mean(xs):").unwrap(), "missing {}; on screen: {:?}", "text:said:run def mean(xs):", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CE_CONSOLE".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("CE_EDITOR".into(), "QV1S0".into()), ("CE_EDITOR_WORDS".into(), "QV2S0 {line} {col} | QV2S1 | QV2S2 | QV2S3".into()), ("CE_OFF".into(), "QV3S0".into()), ("CE_ON".into(), "QV4S0".into()), ("CE_OUTPUT".into(), "QV5S0".into()), ("CE_PASSED".into(), "QV6S0".into()), ("CE_PROMPT".into(), "QV7S0".into()), ("CE_RUN".into(), "QV8S0".into()), ("CE_TASK".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(code_exercise().brief("Return the mean.").filename("mean.py").value("def mean(xs):").output(vec!["2 of 3 checks passed".into()]).on_run(move |c: &String| said.set(format!("run {c}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(code_exercise().brief("Return the mean.").filename("mean.py").value("def mean(xs):").output(vec!["2 of 3 checks passed".into()]).on_run(move |c: &String| said.set(format!("run {c}").into()))))
}

#[test]
fn code_exercise_overrides_copy() {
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
