//! 0407 CashBalanceCard: generated from compose; renders and answers its checks.

use ely_nsh_finance::{cash_balance_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cash_balance_card().currencies(vec!["USD".into(), "EUR".into()]).balances(vec![vec![1000.0, 50.0, 950.0], vec![200.0, 0.0, 200.0]]).on_deposit(move || said.set("deposit".into()))))
}

#[test]
fn cash_balance_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:950.00").unwrap(), "missing {}; on screen: {:?}", "text:950.00", app.screen().texts());
    app.press("text:DEPOSIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:deposit").unwrap(), "missing {}; on screen: {:?}", "text:said:deposit", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CA_CURRENCY".into(), "QV0S0".into()), ("CA_DEPOSIT".into(), "QV1S0".into()), ("CA_DETAIL".into(), "QV2S0".into()), ("CA_SETTLED".into(), "QV3S0".into()), ("CA_TERMS".into(), "QV4S0 | QV4S1".into()), ("CA_TITLE".into(), "QV5S0".into()), ("CA_WITHDRAW".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cash_balance_card().currencies(vec!["USD".into(), "EUR".into()]).balances(vec![vec![1000.0, 50.0, 950.0], vec![200.0, 0.0, 200.0]]).on_deposit(move || said.set("deposit".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cash_balance_card().currencies(vec!["USD".into(), "EUR".into()]).balances(vec![vec![1000.0, 50.0, 950.0], vec![200.0, 0.0, 200.0]]).on_deposit(move || said.set("deposit".into()))))
}

#[test]
fn cash_balance_card_overrides_copy() {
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
