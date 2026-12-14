//! 0714 ShipmentDocuments: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{shipment_documents};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipment_documents().files(vec!["CMR-0412.pdf".into()]).sizes(vec![48000.0]).dates(vec!["APR 2".into()]).on_all(move || said.set("all".into()))))
}

#[test]
fn shipment_documents_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CMR-0412.PDF").unwrap(), "missing {}; on screen: {:?}", "text:CMR-0412.PDF", app.screen().texts());
    app.press("text:DOWNLOAD ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:all").unwrap(), "missing {}; on screen: {:?}", "text:said:all", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SD_ACCEPT".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("SD_ALL".into(), "QV1S0".into()), ("SD_DROP".into(), "QV2S0".into()), ("SD_DROP_WORDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 {n}".into()), ("SD_LABEL".into(), "QV4S0".into()), ("SD_WORDS".into(), "QV5S0 {name} | QV5S1 {name} | QV5S2 | QV5S3 | QV5S4 {n} | QV5S5 | QV5S6 | QV5S7 | QV5S8".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipment_documents().files(vec!["CMR-0412.pdf".into()]).sizes(vec![48000.0]).dates(vec!["APR 2".into()]).on_all(move || said.set("all".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipment_documents().files(vec!["CMR-0412.pdf".into()]).sizes(vec![48000.0]).dates(vec!["APR 2".into()]).on_all(move || said.set("all".into()))))
}

#[test]
fn shipment_documents_overrides_copy() {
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
