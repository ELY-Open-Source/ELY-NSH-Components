//! 1201 TraceWaterfall: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{trace_waterfall};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(trace_waterfall().spans(vec!["GET /".into(), "db".into()]).services(vec!["web".into(), "pg".into()]).starts(vec![0, 5]).durations(vec![40, 20]))))
}

#[test]
fn trace_waterfall_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:web").unwrap(), "missing {}; on screen: {:?}", "text:web", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TW_BAR".into(), "QV0S0 {task} {start} {end}".into()), ("TW_CHOSEN".into(), "QV1S0".into()), ("TW_LABEL".into(), "QV2S0".into()), ("TW_MARKS".into(), "QV3S0 | QV3S1 {n}".into()), ("TW_MS".into(), "QV4S0 {n}".into()), ("TW_STATS".into(), "QV5S0".into()), ("TW_STAT_NAMES".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("TW_TERMS".into(), "QV7S0 | QV7S1 | QV7S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(trace_waterfall().spans(vec!["GET /".into(), "db".into()]).services(vec!["web".into(), "pg".into()]).starts(vec![0, 5]).durations(vec![40, 20]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(trace_waterfall().spans(vec!["GET /".into(), "db".into()]).services(vec!["web".into(), "pg".into()]).starts(vec![0, 5]).durations(vec![40, 20]))))
}

#[test]
fn trace_waterfall_overrides_copy() {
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
