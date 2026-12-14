//! 1077 ReportBuilder: generated from compose; renders and answers its checks.

use ely_nsh_saas::{report_builder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(report_builder().fields(vec!["Plan".into()]).metrics(vec!["MRR".into(), "Seats".into()]).on_save(move |_e: &ely_nsh_saas::ReportBuilderEvent| said.set("save".into())))))
}

#[test]
fn report_builder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE REPORT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save").unwrap(), "missing {}; on screen: {:?}", "text:said:save", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RB_ADD".into(), "QV0S0".into()), ("RB_GROUP".into(), "QV1S0".into()), ("RB_JOINS".into(), "QV2S0 | QV2S1".into()), ("RB_METRICS".into(), "QV3S0".into()), ("RB_OPERATORS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("RB_PICK".into(), "QV5S0".into()), ("RB_PREVIEW".into(), "QV6S0".into()), ("RB_QUERY".into(), "QV7S0".into()), ("RB_REMOVE".into(), "QV8S0 {n}".into()), ("RB_RULES".into(), "QV9S0".into()), ("RB_SAVE".into(), "QV10S0".into()), ("RB_VALUE".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(report_builder().fields(vec!["Plan".into()]).metrics(vec!["MRR".into(), "Seats".into()]).on_save(move |_e: &ely_nsh_saas::ReportBuilderEvent| said.set("save".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(report_builder().fields(vec!["Plan".into()]).metrics(vec!["MRR".into(), "Seats".into()]).on_save(move |_e: &ely_nsh_saas::ReportBuilderEvent| said.set("save".into())))))
}

#[test]
fn report_builder_overrides_copy() {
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
