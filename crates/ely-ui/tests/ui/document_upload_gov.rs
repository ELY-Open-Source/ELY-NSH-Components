//! 2416 DocumentUploadGov: generated from compose; renders and answers its checks.

use ely_nsh_gov::{document_upload_gov};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(document_upload_gov().needed(vec!["Passport copy".into(), "Lease".into()]).received(vec![0]).files(vec!["passport.pdf".into()]).sizes(vec![182000.0]))))
}

#[test]
fn document_upload_gov_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Passport copy$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Passport copy$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^passport.pdf$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^passport.pdf$/i", app.screen().texts());
    assert!(app.screen().matches("text:Required").unwrap(), "missing {}; on screen: {:?}", "text:Required", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DU_DROP".into(), "QV0S0".into()), ("DU_DROP_WORDS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 {n} | QV1S5".into()), ("DU_FILE_WORDS".into(), "QV2S0 {name} | QV2S1 {name} | QV2S2 | QV2S3 | QV2S4 {n} | QV2S5 | QV2S6 | QV2S7 | QV2S8".into()), ("DU_FORMAT".into(), "QV3S0 {value}".into()), ("DU_IN".into(), "QV4S0".into()), ("DU_MISSING".into(), "QV5S0".into()), ("DU_NEEDED".into(), "QV6S0".into()), ("DU_NONE".into(), "QV7S0".into()), ("DU_PROGRESS".into(), "QV8S0".into()), ("DU_SENT".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(document_upload_gov().needed(vec!["Passport copy".into(), "Lease".into()]).received(vec![0]).files(vec!["passport.pdf".into()]).sizes(vec![182000.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(document_upload_gov().needed(vec!["Passport copy".into(), "Lease".into()]).received(vec![0]).files(vec!["passport.pdf".into()]).sizes(vec![182000.0]))))
}

#[test]
fn document_upload_gov_overrides_copy() {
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
