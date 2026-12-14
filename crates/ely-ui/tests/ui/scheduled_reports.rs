//! 1078 ScheduledReports: generated from compose; renders and answers its checks.

use ely_nsh_saas::{scheduled_reports};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(scheduled_reports().names(vec!["Weekly revenue".into()]).cadences(vec![1]).recipients(vec![3]).next(vec!["Mon 09:00".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn scheduled_reports_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Weekly revenue").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SR_ADD".into(), "QV0S0".into()), ("SR_AT".into(), "QV1S0".into()), ("SR_CADENCES".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("SR_COLUMNS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("SR_EMAIL".into(), "QV4S0".into()), ("SR_EMPTY".into(), "QV5S0".into()), ("SR_EVERY".into(), "QV6S0".into()), ("SR_LABEL".into(), "QV7S0".into()), ("SR_REMOVE".into(), "QV8S0 {tag}".into()), ("SR_SCHEDULE".into(), "QV9S0".into()), ("SR_SORT".into(), "QV10S0 {column}".into()), ("SR_TO".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(scheduled_reports().names(vec!["Weekly revenue".into()]).cadences(vec![1]).recipients(vec![3]).next(vec!["Mon 09:00".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(scheduled_reports().names(vec!["Weekly revenue".into()]).cadences(vec![1]).recipients(vec![3]).next(vec!["Mon 09:00".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn scheduled_reports_overrides_copy() {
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
