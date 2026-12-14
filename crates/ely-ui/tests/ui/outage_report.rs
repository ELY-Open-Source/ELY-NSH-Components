//! 2387 OutageReport: generated from compose; renders and answers its checks.

use ely_nsh_energy::{OutageReportEvent, outage_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(outage_report().address("12 Elm St").on_report(move |e: &OutageReportEvent| { let OutageReportEvent::Report(p, a, _, _) = e; said.set(format!("report {p} {a}").into()) }))))
}

#[test]
fn outage_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Partial power").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:report 1 12 Elm St").unwrap(), "missing {}; on screen: {:?}", "text:said:report 1 12 Elm St", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OR_ADDRESS".into(), "QV0S0".into()), ("OR_ADDRESS_HINT".into(), "QV1S0".into()), ("OR_NEED_ADDRESS".into(), "QV2S0".into()), ("OR_NOTES".into(), "QV3S0".into()), ("OR_NOTES_HINT".into(), "QV4S0".into()), ("OR_PROBLEM".into(), "QV5S0".into()), ("OR_PROBLEMS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("OR_SEND".into(), "QV7S0".into()), ("OR_TITLE".into(), "QV8S0".into()), ("OR_UPDATES".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(outage_report().address("12 Elm St").on_report(move |e: &OutageReportEvent| { let OutageReportEvent::Report(p, a, _, _) = e; said.set(format!("report {p} {a}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(outage_report().address("12 Elm St").on_report(move |e: &OutageReportEvent| { let OutageReportEvent::Report(p, a, _, _) = e; said.set(format!("report {p} {a}").into()) }))))
}

#[test]
fn outage_report_overrides_copy() {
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
