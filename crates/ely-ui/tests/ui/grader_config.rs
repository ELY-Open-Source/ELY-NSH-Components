//! 2591 GraderConfig: generated from compose; renders and answers its checks.

use ely_nsh_ai::{GraderConfigEvent, grader_config};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(grader_config().pass(0.7).on_save(move |e: &GraderConfigEvent| { let GraderConfigEvent::Save(k, _, p) = e; said.set(format!("save {k} {p}").into()) }))))
}

#[test]
fn grader_config_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:JUDGE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE GRADER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 2 0.7").unwrap(), "missing {}; on screen: {:?}", "text:said:save 2 0.7", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GC_FORMAT".into(), "QV0S0 {value}".into()), ("GC_HINTS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("GC_KIND".into(), "QV2S0".into()), ("GC_KINDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("GC_PASS".into(), "QV4S0".into()), ("GC_RUBRIC".into(), "QV5S0".into()), ("GC_RUBRIC_HINT".into(), "QV6S0".into()), ("GC_SAVE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(grader_config().pass(0.7).on_save(move |e: &GraderConfigEvent| { let GraderConfigEvent::Save(k, _, p) = e; said.set(format!("save {k} {p}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(grader_config().pass(0.7).on_save(move |e: &GraderConfigEvent| { let GraderConfigEvent::Save(k, _, p) = e; said.set(format!("save {k} {p}").into()) }))))
}

#[test]
fn grader_config_overrides_copy() {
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
