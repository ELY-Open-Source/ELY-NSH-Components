//! 2247 NonconformanceReport: generated from compose; renders and answers its checks.

use ely_nsh_industry::{NonconformanceReportEvent, nonconformance_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(nonconformance_report().part("Bracket B-12").number("NCR-310").on_raise(move |e: &NonconformanceReportEvent| { let NonconformanceReportEvent::Raise(_, s, d) = e; said.set(format!("raise {s} {d}").into()) }))))
}

#[test]
fn nonconformance_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/NCR-310/i").unwrap(), "missing {}; on screen: {:?}", "text:/NCR-310/i", app.screen().texts());
    app.press("text:MAJOR").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:USE AS IS").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:RAISE NCR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:raise 1 2").unwrap(), "missing {}; on screen: {:?}", "text:said:raise 1 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("NC_CLEAR".into(), "QV0S0".into()), ("NC_DISPOSITION".into(), "QV1S0".into()), ("NC_DISPOSITIONS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("NC_EVIDENCE".into(), "QV3S0".into()), ("NC_FILE_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 {name} | QV4S4 {name} {limit} | QV4S5 {n} | QV4S6 | QV4S7 | QV4S8 | QV4S9".into()), ("NC_RAISE".into(), "QV5S0".into()), ("NC_SEVERITIES".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("NC_SEVERITY".into(), "QV7S0".into()), ("NC_TITLE".into(), "QV8S0 {n} {part}".into()), ("NC_WHAT".into(), "QV9S0".into()), ("NC_WHAT_HINT".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(nonconformance_report().part("Bracket B-12").number("NCR-310").on_raise(move |e: &NonconformanceReportEvent| { let NonconformanceReportEvent::Raise(_, s, d) = e; said.set(format!("raise {s} {d}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(nonconformance_report().part("Bracket B-12").number("NCR-310").on_raise(move |e: &NonconformanceReportEvent| { let NonconformanceReportEvent::Raise(_, s, d) = e; said.set(format!("raise {s} {d}").into()) }))))
}

#[test]
fn nonconformance_report_overrides_copy() {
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
