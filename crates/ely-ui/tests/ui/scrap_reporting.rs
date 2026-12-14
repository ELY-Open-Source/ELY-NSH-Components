//! 2236 ScrapReporting: generated from compose; renders and answers its checks.

use ely_nsh_industry::{ScrapReportingEvent, scrap_reporting};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scrap_reporting().order("WO-881").reasons(vec!["Burr".into(), "Crack".into()]).on_report(move |e: &ScrapReportingEvent| { let ScrapReportingEvent::Report(r, q) = e; said.set(format!("scrap {r} {q}").into()) }))))
}

#[test]
fn scrap_reporting_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Crack$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:LOG SCRAP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:scrap 1 1").unwrap(), "missing {}; on screen: {:?}", "text:said:scrap 1 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SV_PHOTO".into(), "QV0S0".into()), ("SV_PHOTO_WORDS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 | QV1S5".into()), ("SV_QUANTITY".into(), "QV2S0".into()), ("SV_REASON".into(), "QV3S0".into()), ("SV_REPORT".into(), "QV4S0".into()), ("SV_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scrap_reporting().order("WO-881").reasons(vec!["Burr".into(), "Crack".into()]).on_report(move |e: &ScrapReportingEvent| { let ScrapReportingEvent::Report(r, q) = e; said.set(format!("scrap {r} {q}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scrap_reporting().order("WO-881").reasons(vec!["Burr".into(), "Crack".into()]).on_report(move |e: &ScrapReportingEvent| { let ScrapReportingEvent::Report(r, q) = e; said.set(format!("scrap {r} {q}").into()) }))))
}

#[test]
fn scrap_reporting_overrides_copy() {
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
