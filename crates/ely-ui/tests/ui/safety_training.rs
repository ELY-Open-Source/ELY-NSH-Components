//! 2279 SafetyTraining: generated from compose; renders and answers its checks.

use ely_nsh_industry::{safety_training};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(safety_training().person("R. Ortiz").courses(vec!["Lockout".into()]).progress(vec![40.0]).due(vec!["May 1".into()]).overdue(1).on_start(move |i: &u32| said.set(format!("start {i}").into())))))
}

#[test]
fn safety_training_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Lockout/").unwrap(), "missing {}; on screen: {:?}", "label:/Lockout/", app.screen().texts());
    app.press("text:LAUNCH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start 0").unwrap(), "missing {}; on screen: {:?}", "text:said:start 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ST_DUE".into(), "QV0S0 {date}".into()), ("ST_OVERDUE".into(), "QV1S0".into()), ("ST_PERCENT".into(), "QV2S0 {value}".into()), ("ST_START".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(safety_training().person("R. Ortiz").courses(vec!["Lockout".into()]).progress(vec![40.0]).due(vec!["May 1".into()]).overdue(1).on_start(move |i: &u32| said.set(format!("start {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(safety_training().person("R. Ortiz").courses(vec!["Lockout".into()]).progress(vec![40.0]).due(vec!["May 1".into()]).overdue(1).on_start(move |i: &u32| said.set(format!("start {i}").into())))))
}

#[test]
fn safety_training_overrides_copy() {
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
