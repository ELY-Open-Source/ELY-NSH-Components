//! 1044 AiTutorPanel: generated from compose; renders and answers its checks.

use ely_nsh_education::{AiTutorPanelEvent, ai_tutor_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ai_tutor_panel().topic("Fractions").me("Lina").on_ask(move |e: &AiTutorPanelEvent| { let AiTutorPanelEvent::Ask(_, h) = e; said.set(format!("ask {h}").into()) })))
}

#[test]
fn ai_tutor_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EXPLAIN STEP 2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ask true").unwrap(), "missing {}; on screen: {:?}", "text:said:ask true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AT_ASK".into(), "QV0S0".into()), ("AT_COMPOSER".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 {n} {max} | QV1S4".into()), ("AT_HINTS".into(), "QV2S0".into()), ("AT_HINTS_HINT".into(), "QV3S0".into()), ("AT_LABEL".into(), "QV4S0".into()), ("AT_OFF".into(), "QV5S0".into()), ("AT_ON".into(), "QV6S0".into()), ("AT_PLACEHOLDER".into(), "QV7S0".into()), ("AT_SUGGEST".into(), "QV8S0".into()), ("AT_SUGGESTIONS".into(), "QV9S0 | QV9S1 | QV9S2".into()), ("AT_THREAD".into(), "QV10S0 | QV10S1 | QV10S2 | QV10S3 | QV10S4 {n} | QV10S5".into()), ("AT_TITLE".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ai_tutor_panel().topic("Fractions").me("Lina").on_ask(move |e: &AiTutorPanelEvent| { let AiTutorPanelEvent::Ask(_, h) = e; said.set(format!("ask {h}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ai_tutor_panel().topic("Fractions").me("Lina").on_ask(move |e: &AiTutorPanelEvent| { let AiTutorPanelEvent::Ask(_, h) = e; said.set(format!("ask {h}").into()) })))
}

#[test]
fn ai_tutor_panel_overrides_copy() {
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
