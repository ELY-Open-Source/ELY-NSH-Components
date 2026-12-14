//! 0924 BreathingExercise: generated from compose; renders and answers its checks.

use ely_nsh_medical::{breathing_exercise};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(breathing_exercise().phase(1).progress(0.5).on_stop(move || said.set("stop".into()))))
}

#[test]
fn breathing_exercise_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:START SESSION").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:START SESSION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stop").unwrap(), "missing {}; on screen: {:?}", "text:said:stop", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BE_DONE".into(), "QV0S0 {n}".into()), ("BE_NEXT".into(), "QV1S0".into()), ("BE_NOW".into(), "QV2S0".into()), ("BE_PAST".into(), "QV3S0".into()), ("BE_PATTERN".into(), "QV4S0".into()), ("BE_PATTERNS".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("BE_PERCENT".into(), "QV6S0 {value}".into()), ("BE_PHASES".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("BE_RING".into(), "QV8S0".into()), ("BE_ROUNDS".into(), "QV9S0".into()), ("BE_START".into(), "QV10S0".into()), ("BE_STEP".into(), "QV11S0 {n} {total} {name} {state}".into()), ("BE_TITLE".into(), "QV12S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(breathing_exercise().phase(1).progress(0.5).on_stop(move || said.set("stop".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(breathing_exercise().phase(1).progress(0.5).on_stop(move || said.set("stop".into()))))
}

#[test]
fn breathing_exercise_overrides_copy() {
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
