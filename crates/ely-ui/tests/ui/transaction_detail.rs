//! 0478 TransactionDetail: generated from compose; renders and answers its checks.

use ely_nsh_banking::{transaction_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transaction_detail().merchant("CAFE").amount(-4.5).currency("USD").on_dispute(move || said.set("dispute".into()))))
}

#[test]
fn transaction_detail_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Amount -4.50 USD").unwrap(), "missing {}; on screen: {:?}", "label:Amount -4.50 USD", app.screen().texts());
    app.press("text:DISPUTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:dispute").unwrap(), "missing {}; on screen: {:?}", "text:said:dispute", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TD_AMOUNT".into(), "QV0S0".into()), ("TD_COPY_REF".into(), "QV1S0".into()), ("TD_DISPUTE".into(), "QV2S0".into()), ("TD_SPLIT".into(), "QV3S0".into()), ("TD_TERMS".into(), "QV4S0".into()), ("TD_TERM_NAMES".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4".into()), ("TD_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transaction_detail().merchant("CAFE").amount(-4.5).currency("USD").on_dispute(move || said.set("dispute".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transaction_detail().merchant("CAFE").amount(-4.5).currency("USD").on_dispute(move || said.set("dispute".into()))))
}

#[test]
fn transaction_detail_overrides_copy() {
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
