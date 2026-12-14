//! 1943 ReportUserFlow: generated from compose; renders and answers its checks.

use ely_nsh_social::{report_user_flow};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(report_user_flow().name("spammer42").on_submit(move |i: &u32| said.set(format!("report {i}").into())))))
}

#[test]
fn report_user_flow_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:IMPERSONATION").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:NEXT").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:report 2").unwrap(), "missing {}; on screen: {:?}", "text:said:report 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RF_BACK".into(), "QV0S0".into()), ("RF_BLOCK".into(), "QV1S0 {name}".into()), ("RF_BLOCK_HINT".into(), "QV2S0".into()), ("RF_NEXT".into(), "QV3S0".into()), ("RF_REASONS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4".into()), ("RF_SEND".into(), "QV5S0".into()), ("RF_STEP".into(), "QV6S0 {n} {total} {name}".into()), ("RF_STEPS".into(), "QV7S0 | QV7S1 | QV7S2".into()), ("RF_WHAT".into(), "QV8S0".into()), ("RF_WHAT_HINT".into(), "QV9S0".into()), ("RF_WHY".into(), "QV10S0 {name}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(report_user_flow().name("spammer42").on_submit(move |i: &u32| said.set(format!("report {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(report_user_flow().name("spammer42").on_submit(move |i: &u32| said.set(format!("report {i}").into())))))
}

#[test]
fn report_user_flow_overrides_copy() {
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
