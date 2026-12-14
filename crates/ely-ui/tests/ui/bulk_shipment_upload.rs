//! 0721 BulkShipmentUpload: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{bulk_shipment_upload};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bulk_shipment_upload().rows(vec![vec!["REF-1".into(), "A. BERG".into(), "OSLO".into(), "4".into()]]).errors(vec!["ROW 7: POSTCODE MISSING".into()])))
}

#[test]
fn bulk_shipment_upload_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:REF-1").unwrap(), "missing {}; on screen: {:?}", "text:REF-1", app.screen().texts());
    assert!(app.screen().matches("text:ROW 7: POSTCODE MISSING").unwrap(), "missing {}; on screen: {:?}", "text:ROW 7: POSTCODE MISSING", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BU_ACCEPT".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("BU_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("BU_CREATE".into(), "QV2S0 {n}".into()), ("BU_DROP".into(), "QV3S0".into()), ("BU_DROP_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 {n}".into()), ("BU_EMPTY".into(), "QV5S0".into()), ("BU_JUMP".into(), "QV6S0 {field}".into()), ("BU_PREVIEW".into(), "QV7S0".into()), ("BU_PROBLEMS".into(), "QV8S0 {n}".into()), ("BU_PROBLEMS_LABEL".into(), "QV9S0".into()), ("BU_UPLOADS".into(), "QV10S0".into()), ("BU_WORDS".into(), "QV11S0 | QV11S1 | QV11S2 | QV11S3 | QV11S4 | QV11S5 {name}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bulk_shipment_upload().rows(vec![vec!["REF-1".into(), "A. BERG".into(), "OSLO".into(), "4".into()]]).errors(vec!["ROW 7: POSTCODE MISSING".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bulk_shipment_upload().rows(vec![vec!["REF-1".into(), "A. BERG".into(), "OSLO".into(), "4".into()]]).errors(vec!["ROW 7: POSTCODE MISSING".into()])))
}

#[test]
fn bulk_shipment_upload_overrides_copy() {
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
