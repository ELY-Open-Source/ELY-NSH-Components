//! 0655 InvoiceDownload: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{invoice_download};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invoice_download().files(vec!["INV-1.PDF".into()]).sizes(vec![42000.0]).dates(vec!["APR 2".into()])))
}

#[test]
fn invoice_download_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:INV-1.PDF").unwrap(), "missing {}; on screen: {:?}", "text:INV-1.PDF", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IV_FORMAT".into(), "QV0S0".into()), ("IV_FORMATS".into(), "QV1S0 | QV1S1".into()), ("IV_LABELS".into(), "QV2S0 {name} | QV2S1 {name} | QV2S2 | QV2S3 | QV2S4 {n} | QV2S5 | QV2S6 | QV2S7 | QV2S8".into()), ("IV_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invoice_download().files(vec!["INV-1.PDF".into()]).sizes(vec![42000.0]).dates(vec!["APR 2".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invoice_download().files(vec!["INV-1.PDF".into()]).sizes(vec![42000.0]).dates(vec!["APR 2".into()])))
}

#[test]
fn invoice_download_overrides_copy() {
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
