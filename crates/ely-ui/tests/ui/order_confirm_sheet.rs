//! 0385 OrderConfirmSheet: generated from compose; renders and answers its checks.

use ely_nsh_finance::{order_confirm_sheet};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_confirm_sheet().open(true).terms(vec!["AAPL".into(), "BUY".into()]).on_close(move || said.set("close".into()))))
}

#[test]
fn order_confirm_sheet_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:AAPL").unwrap(), "missing {}; on screen: {:?}", "text:AAPL", app.screen().texts());
    app.press("label:Resize confirmation sheet").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CANCEL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:close").unwrap(), "missing {}; on screen: {:?}", "text:said:close", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CS_CANCEL".into(), "QV0S0".into()), ("CS_CAUTION".into(), "QV1S0".into()), ("CS_CLOSE".into(), "QV2S0".into()), ("CS_GRABBER".into(), "QV3S0".into()), ("CS_SEND".into(), "QV4S0".into()), ("CS_TERMS".into(), "QV5S0".into()), ("CS_TERM_NAMES".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5".into()), ("CS_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_confirm_sheet().open(true).terms(vec!["AAPL".into(), "BUY".into()]).on_close(move || said.set("close".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_confirm_sheet().open(true).terms(vec!["AAPL".into(), "BUY".into()]).on_close(move || said.set("close".into()))))
}

#[test]
fn order_confirm_sheet_overrides_copy() {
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
