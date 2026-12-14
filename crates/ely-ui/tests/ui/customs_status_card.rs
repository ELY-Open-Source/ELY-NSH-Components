//! 0711 CustomsStatusCard: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{customs_status_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customs_status_card().stage(2).hold("INVOICE MISSING").duty(42.5).currency("USD").on_pay(move || said.set("pay".into()))))
}

#[test]
fn customs_status_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:INVOICE MISSING").unwrap(), "missing {}; on screen: {:?}", "text:INVOICE MISSING", app.screen().texts());
    assert!(app.screen().matches("label:Assessed duty 42.50 USD").unwrap(), "missing {}; on screen: {:?}", "label:Assessed duty 42.50 USD", app.screen().texts());
    app.press("text:PAY DUTIES").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pay").unwrap(), "missing {}; on screen: {:?}", "text:said:pay", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CS_DECLARATION".into(), "QV0S0".into()), ("CS_DONE".into(), "QV1S0".into()), ("CS_DUTY".into(), "QV2S0".into()), ("CS_HELD".into(), "QV3S0".into()), ("CS_NEXT".into(), "QV4S0".into()), ("CS_NOW".into(), "QV5S0".into()), ("CS_PAY".into(), "QV6S0".into()), ("CS_STAGES".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("CS_STEP".into(), "QV8S0 {n} {total} {name} {state}".into()), ("CS_TERMS".into(), "QV9S0 | QV9S1 | QV9S2".into()), ("CS_TITLE".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customs_status_card().stage(2).hold("INVOICE MISSING").duty(42.5).currency("USD").on_pay(move || said.set("pay".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customs_status_card().stage(2).hold("INVOICE MISSING").duty(42.5).currency("USD").on_pay(move || said.set("pay".into()))))
}

#[test]
fn customs_status_card_overrides_copy() {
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
