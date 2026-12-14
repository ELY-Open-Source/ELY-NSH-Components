//! 0937 ContinueLearning: generated from compose; renders and answers its checks.

use ely_nsh_education::{continue_learning};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(continue_learning().course("Data Basics").lesson("Pivot tables").watched(60.0).on_resume(move || said.set("resume".into()))))
}

#[test]
fn continue_learning_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Pivot tables").unwrap(), "missing {}; on screen: {:?}", "text:Pivot tables", app.screen().texts());
    app.press("text:RESUME LESSON").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resume").unwrap(), "missing {}; on screen: {:?}", "text:said:resume", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CL_FORMAT".into(), "QV0S0 {value}".into()), ("CL_RESUME".into(), "QV1S0".into()), ("CL_THUMB".into(), "QV2S0 {label}".into()), ("CL_TITLE".into(), "QV3S0".into()), ("CL_WATCHED".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(continue_learning().course("Data Basics").lesson("Pivot tables").watched(60.0).on_resume(move || said.set("resume".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(continue_learning().course("Data Basics").lesson("Pivot tables").watched(60.0).on_resume(move || said.set("resume".into()))))
}

#[test]
fn continue_learning_overrides_copy() {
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
