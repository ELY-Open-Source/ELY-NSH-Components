//! 0493 ExportTransactions: generated from compose; renders and answers its checks.

use ely_nsh_banking::{export_transactions};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(export_transactions()))
}

#[test]
fn export_transactions_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Select a date range and export format.").unwrap(), "missing {}; on screen: {:?}", "text:Select a date range and export format.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EX_FORMAT".into(), "QV0S0".into()), ("EX_FORMATS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("EX_FORMAT_HINTS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("EX_KEYS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("EX_MONTHS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5 | QV4S6 | QV4S7 | QV4S8 | QV4S9 | QV4S10 | QV4S11".into()), ("EX_OFF".into(), "QV5S0".into()), ("EX_ON".into(), "QV6S0".into()), ("EX_PENDING".into(), "QV7S0".into()), ("EX_PICK".into(), "QV8S0".into()), ("EX_RANGE".into(), "QV9S0".into()), ("EX_SUBMIT".into(), "QV10S0".into()), ("EX_TITLE".into(), "QV11S0".into()), ("EX_WEEKDAYS".into(), "QV12S0 | QV12S1 | QV12S2 | QV12S3 | QV12S4 | QV12S5 | QV12S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(export_transactions()))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(export_transactions()))
}

#[test]
fn export_transactions_overrides_copy() {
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
