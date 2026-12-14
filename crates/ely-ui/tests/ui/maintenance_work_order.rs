//! 2208 MaintenanceWorkOrder: generated from compose; renders and answers its checks.

use ely_nsh_industry::{MaintenanceWorkOrderEvent, maintenance_work_order};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(maintenance_work_order().asset("P-101A").number("WO-5521").on_submit(move |e: &MaintenanceWorkOrderEvent| { let MaintenanceWorkOrderEvent::Submit(t, p, _) = e; said.set(format!("raise {p}").into()) }))))
}

#[test]
fn maintenance_work_order_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/WO-5521/").unwrap(), "missing {}; on screen: {:?}", "text:/WO-5521/", app.screen().texts());
    app.press("text:NORMAL").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CREATE ORDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:raise 2").unwrap(), "missing {}; on screen: {:?}", "text:said:raise 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MW_DUE".into(), "QV0S0".into()), ("MW_PRIORITIES".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("MW_PRIORITY".into(), "QV2S0".into()), ("MW_PROBLEM".into(), "QV3S0".into()), ("MW_PROBLEM_HINT".into(), "QV4S0".into()), ("MW_RESET".into(), "QV5S0".into()), ("MW_SUBMIT".into(), "QV6S0".into()), ("MW_SUMMARY".into(), "QV7S0".into()), ("MW_SUMMARY_HINT".into(), "QV8S0".into()), ("MW_TITLE".into(), "QV9S0 {n} {asset}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(maintenance_work_order().asset("P-101A").number("WO-5521").on_submit(move |e: &MaintenanceWorkOrderEvent| { let MaintenanceWorkOrderEvent::Submit(t, p, _) = e; said.set(format!("raise {p}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(maintenance_work_order().asset("P-101A").number("WO-5521").on_submit(move |e: &MaintenanceWorkOrderEvent| { let MaintenanceWorkOrderEvent::Submit(t, p, _) = e; said.set(format!("raise {p}").into()) }))))
}

#[test]
fn maintenance_work_order_overrides_copy() {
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
