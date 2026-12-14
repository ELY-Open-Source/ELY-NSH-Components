//! 0582 SuspiciousTxnConfirm: generated from compose; renders and answers its checks.

use ely_nsh_banking::{suspicious_txn_confirm};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(suspicious_txn_confirm().details(vec!["VELD".into()]).on_block(move || said.set("block".into())))))
}

#[test]
fn suspicious_txn_confirm_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:VELD").unwrap(), "missing {}; on screen: {:?}", "text:VELD", app.screen().texts());
    app.press("text:BLOCK TRANSFER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:block").unwrap(), "missing {}; on screen: {:?}", "text:said:block", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SX_ASK".into(), "QV0S0".into()), ("SX_BLOCKED".into(), "QV1S0".into()), ("SX_DEADLINE".into(), "QV2S0".into()), ("SX_DETAILS".into(), "QV3S0".into()), ("SX_DETAIL_NAMES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("SX_HELD".into(), "QV5S0".into()), ("SX_NO".into(), "QV6S0".into()), ("SX_UNITS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("SX_YES".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(suspicious_txn_confirm().details(vec!["VELD".into()]).on_block(move || said.set("block".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(suspicious_txn_confirm().details(vec!["VELD".into()]).on_block(move || said.set("block".into())))))
}

#[test]
fn suspicious_txn_confirm_overrides_copy() {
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
