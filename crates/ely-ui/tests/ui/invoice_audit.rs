//! 0803 InvoiceAudit: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{invoice_audit};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invoice_audit().invoice("INV-1").charges(vec!["LINEHAUL".into(), "FUEL".into()]).billed(vec![800.0, 120.0]).contracted(vec![800.0, 96.0]).currency("EUR").on_dispute(move |x: &f64| said.set(format!("dispute {x}").into()))))
}

#[test]
fn invoice_audit_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:+24.00").unwrap(), "missing {}; on screen: {:?}", "text:+24.00", app.screen().texts());
    app.press("text:DISPUTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:dispute 24").unwrap(), "missing {}; on screen: {:?}", "text:said:dispute 24", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AU_ACTIONS".into(), "QV0S0".into()), ("AU_ACTION_NAMES".into(), "QV1S0 | QV1S1".into()), ("AU_COLUMNS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("AU_EMPTY".into(), "QV3S0".into()), ("AU_LINES".into(), "QV4S0".into()), ("AU_OVER".into(), "QV5S0".into()), ("AU_OVER_BODY".into(), "QV6S0 {amount}".into()), ("AU_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invoice_audit().invoice("INV-1").charges(vec!["LINEHAUL".into(), "FUEL".into()]).billed(vec![800.0, 120.0]).contracted(vec![800.0, 96.0]).currency("EUR").on_dispute(move |x: &f64| said.set(format!("dispute {x}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invoice_audit().invoice("INV-1").charges(vec!["LINEHAUL".into(), "FUEL".into()]).billed(vec![800.0, 120.0]).contracted(vec![800.0, 96.0]).currency("EUR").on_dispute(move |x: &f64| said.set(format!("dispute {x}").into()))))
}

#[test]
fn invoice_audit_overrides_copy() {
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
