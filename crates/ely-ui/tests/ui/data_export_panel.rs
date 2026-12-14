//! 1132 DataExportPanel: generated from compose; renders and answers its checks.

use ely_nsh_saas::{data_export_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(data_export_panel().sets(vec!["Members".into(), "Invoices".into()]).on_export(move |e: &ely_nsh_saas::DataExportPanelEvent| { if let ely_nsh_saas::DataExportPanelEvent::Export(s, f, _) = e { said.set(format!("export {s:?} {f}").into()) } }))))
}

#[test]
fn data_export_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Invoices").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:JSON").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:START EXPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:export [\"Invoices\"] 1").unwrap(), "missing {}; on screen: {:?}", "text:said:export [\"Invoices\"] 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DE_EXPORT".into(), "QV0S0".into()), ("DE_FORMAT".into(), "QV1S0".into()), ("DE_FORMATS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("DE_KEYS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("DE_MONTHS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5 | QV4S6 | QV4S7 | QV4S8 | QV4S9 | QV4S10 | QV4S11".into()), ("DE_RUNS".into(), "QV5S0".into()), ("DE_RUN_WORDS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 {name} | QV6S6 {rate} | QV6S7 {eta} | QV6S8 {n} {total} | QV6S9 | QV6S10 | QV6S11 | QV6S12".into()), ("DE_SETS".into(), "QV7S0".into()), ("DE_SPAN".into(), "QV8S0".into()), ("DE_WEEKDAYS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3 | QV9S4 | QV9S5 | QV9S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(data_export_panel().sets(vec!["Members".into(), "Invoices".into()]).on_export(move |e: &ely_nsh_saas::DataExportPanelEvent| { if let ely_nsh_saas::DataExportPanelEvent::Export(s, f, _) = e { said.set(format!("export {s:?} {f}").into()) } }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1000.0)).child(data_export_panel().sets(vec!["Members".into(), "Invoices".into()]).on_export(move |e: &ely_nsh_saas::DataExportPanelEvent| { if let ely_nsh_saas::DataExportPanelEvent::Export(s, f, _) = e { said.set(format!("export {s:?} {f}").into()) } }))))
}

#[test]
fn data_export_panel_overrides_copy() {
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
