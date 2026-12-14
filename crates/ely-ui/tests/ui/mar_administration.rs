//! 0902 MarAdministration: generated from compose; renders and answers its checks.

use ely_nsh_medical::{MarAdministrationEvent, mar_administration};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mar_administration().rows(vec![vec!["08:00".into(), "Metoprolol".into(), "25 mg".into(), "PO".into()]]).on_record(move |e: &MarAdministrationEvent| { let MarAdministrationEvent::Record(i, k) = e; said.set(format!("record {i} {k}").into()) })))
}

#[test]
fn mar_administration_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Metoprolol").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:HELD >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:record 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:record 0 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MA_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("MA_COUNTS".into(), "QV1S0".into()), ("MA_DUE".into(), "QV2S0".into()), ("MA_EMPTY".into(), "QV3S0".into()), ("MA_LABEL".into(), "QV4S0".into()), ("MA_MARK".into(), "QV5S0".into()), ("MA_STATUSES".into(), "QV6S0 | QV6S1 | QV6S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mar_administration().rows(vec![vec!["08:00".into(), "Metoprolol".into(), "25 mg".into(), "PO".into()]]).on_record(move |e: &MarAdministrationEvent| { let MarAdministrationEvent::Record(i, k) = e; said.set(format!("record {i} {k}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mar_administration().rows(vec![vec!["08:00".into(), "Metoprolol".into(), "25 mg".into(), "PO".into()]]).on_record(move |e: &MarAdministrationEvent| { let MarAdministrationEvent::Record(i, k) = e; said.set(format!("record {i} {k}").into()) })))
}

#[test]
fn mar_administration_overrides_copy() {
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
