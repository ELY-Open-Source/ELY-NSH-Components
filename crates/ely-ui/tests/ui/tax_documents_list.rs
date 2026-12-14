//! 0463 TaxDocumentsList: generated from compose; renders and answers its checks.

use ely_nsh_finance::{tax_documents_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tax_documents_list().years(vec!["2025".into()]).forms(vec!["1099-B".into()]).sizes(vec![120000.0]).dates(vec!["2026-02-14".into()])))
}

#[test]
fn tax_documents_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1099-B").unwrap(), "missing {}; on screen: {:?}", "text:1099-B", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TD_LABELS".into(), "QV0S0 {name} | QV0S1 {name} | QV0S2 | QV0S3 | QV0S4 {n} | QV0S5 | QV0S6 | QV0S7 | QV0S8".into()), ("TD_NOTE".into(), "QV1S0".into()), ("TD_NOTE_TITLE".into(), "QV2S0".into()), ("TD_READY".into(), "QV3S0 {n}".into()), ("TD_TITLE".into(), "QV4S0".into()), ("TD_YEAR".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tax_documents_list().years(vec!["2025".into()]).forms(vec!["1099-B".into()]).sizes(vec![120000.0]).dates(vec!["2026-02-14".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tax_documents_list().years(vec!["2025".into()]).forms(vec!["1099-B".into()]).sizes(vec![120000.0]).dates(vec!["2026-02-14".into()])))
}

#[test]
fn tax_documents_list_overrides_copy() {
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
