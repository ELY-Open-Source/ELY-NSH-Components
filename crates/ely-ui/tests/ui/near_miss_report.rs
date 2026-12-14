//! 2272 NearMissReport: generated from compose; renders and answers its checks.

use ely_nsh_industry::{NearMissReportEvent, near_miss_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(near_miss_report().site("North site").on_send(move |e: &NearMissReportEvent| { let NearMissReportEvent::Send(k, _, _) = e; said.set(format!("send {k}").into()) }))))
}

#[test]
fn near_miss_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/North site/i").unwrap(), "missing {}; on screen: {:?}", "text:/North site/i", app.screen().texts());
    app.press("text:CHEMICAL").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 2").unwrap(), "missing {}; on screen: {:?}", "text:said:send 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("NM_ANON".into(), "QV0S0".into()), ("NM_ANON_HINT".into(), "QV1S0".into()), ("NM_CLEAR".into(), "QV2S0".into()), ("NM_KIND".into(), "QV3S0".into()), ("NM_KINDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("NM_NO".into(), "QV5S0".into()), ("NM_SEND".into(), "QV6S0".into()), ("NM_TITLE".into(), "QV7S0 {site}".into()), ("NM_WHAT".into(), "QV8S0".into()), ("NM_WHAT_HINT".into(), "QV9S0".into()), ("NM_WHERE".into(), "QV10S0".into()), ("NM_WHERE_HINT".into(), "QV11S0".into()), ("NM_YES".into(), "QV12S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(near_miss_report().site("North site").on_send(move |e: &NearMissReportEvent| { let NearMissReportEvent::Send(k, _, _) = e; said.set(format!("send {k}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(near_miss_report().site("North site").on_send(move |e: &NearMissReportEvent| { let NearMissReportEvent::Send(k, _, _) = e; said.set(format!("send {k}").into()) }))))
}

#[test]
fn near_miss_report_overrides_copy() {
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
