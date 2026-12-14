//! 2389 PaymentHistoryEnergy: generated from compose; renders and answers its checks.

use ely_nsh_energy::{payment_history_energy};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(payment_history_energy().balance(84.12).on_pay(move || said.set("pay".into())))))
}

#[test]
fn payment_history_energy_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PAY NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pay").unwrap(), "missing {}; on screen: {:?}", "text:said:pay", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PH_BALANCE".into(), "QV0S0".into()), ("PH_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("PH_CURRENCY".into(), "QV2S0".into()), ("PH_EMPTY".into(), "QV3S0".into()), ("PH_PAY".into(), "QV4S0".into()), ("PH_SORT".into(), "QV5S0 {column}".into()), ("PH_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(payment_history_energy().balance(84.12).on_pay(move || said.set("pay".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(payment_history_energy().balance(84.12).on_pay(move || said.set("pay".into())))))
}

#[test]
fn payment_history_energy_overrides_copy() {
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
