//! 0813 CustomerBillingStatement: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{customer_billing_statement};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customer_billing_statement().customer("NORDHUS").total(4120.5).currency("EUR").on_download(move || said.set("download".into()))))
}

#[test]
fn customer_billing_statement_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Amount due 4120.50 EUR").unwrap(), "missing {}; on screen: {:?}", "label:Amount due 4120.50 EUR", app.screen().texts());
    app.press("text:DOWNLOAD PDF").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:download").unwrap(), "missing {}; on screen: {:?}", "text:said:download", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BS_ACCOUNT".into(), "QV0S0".into()), ("BS_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("BS_DOWNLOAD".into(), "QV2S0".into()), ("BS_DUE".into(), "QV3S0".into()), ("BS_EMPTY".into(), "QV4S0".into()), ("BS_LINES".into(), "QV5S0".into()), ("BS_TERMS".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("BS_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customer_billing_statement().customer("NORDHUS").total(4120.5).currency("EUR").on_download(move || said.set("download".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customer_billing_statement().customer("NORDHUS").total(4120.5).currency("EUR").on_download(move || said.set("download".into()))))
}

#[test]
fn customer_billing_statement_overrides_copy() {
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
