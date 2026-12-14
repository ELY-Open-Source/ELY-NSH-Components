//! 1194 CronScheduleEditor: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{cron_schedule_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cron_schedule_editor().value("*/5 * * * *").on_change(move |v: &String| said.set(format!("cron {v}").into()))))
}

#[test]
fn cron_schedule_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DAILY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:cron 0 0 * * *").unwrap(), "missing {}; on screen: {:?}", "text:said:cron 0 0 * * *", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CS_FIELDS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("CS_LABEL".into(), "QV1S0".into()), ("CS_LINE".into(), "QV2S0".into()), ("CS_PRESET".into(), "QV3S0".into()), ("CS_PRESETS".into(), "QV4S0 | QV4S1 | QV4S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cron_schedule_editor().value("*/5 * * * *").on_change(move |v: &String| said.set(format!("cron {v}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cron_schedule_editor().value("*/5 * * * *").on_change(move |v: &String| said.set(format!("cron {v}").into()))))
}

#[test]
fn cron_schedule_editor_overrides_copy() {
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
