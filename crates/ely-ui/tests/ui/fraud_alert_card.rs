//! 0581 FraudAlertCard: generated from compose; renders and answers its checks.

use ely_nsh_banking::{fraud_alert_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fraud_alert_card().title("$940.00 AT VELD").time("02:14").on_not_mine(move || said.set("fraud".into()))))
}

#[test]
fn fraud_alert_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:02:14").unwrap(), "missing {}; on screen: {:?}", "text:02:14", app.screen().texts());
    app.press("text:NOT ME").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fraud").unwrap(), "missing {}; on screen: {:?}", "text:said:fraud", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FA_ACTIONS".into(), "QV0S0 | QV0S1".into()), ("FA_ASK".into(), "QV1S0".into()), ("FA_CHARGE".into(), "QV2S0".into()), ("FA_CHARGE_NAMES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("FA_TITLE".into(), "QV4S0".into()), ("FA_UNREAD".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fraud_alert_card().title("$940.00 AT VELD").time("02:14").on_not_mine(move || said.set("fraud".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fraud_alert_card().title("$940.00 AT VELD").time("02:14").on_not_mine(move || said.set("fraud".into()))))
}

#[test]
fn fraud_alert_card_overrides_copy() {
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
