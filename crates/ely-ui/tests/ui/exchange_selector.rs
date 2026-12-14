//! 0653 ExchangeSelector: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{ExchangeSelectorEvent, exchange_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exchange_selector().product("SHIRT").colors(vec!["SAND".into()]).sizes(vec!["M".into(), "L".into()]).differences(vec![0.0, 4.0]).currency("USD").on_confirm(move |e: &ExchangeSelectorEvent| { let ExchangeSelectorEvent::Confirm(c, s) = e; said.set(format!("swap {c} {s}").into()) })))
}

#[test]
fn exchange_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:L").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CONFIRM EXCHANGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:swap 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:swap 0 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("XC_COLOR".into(), "QV0S0".into()), ("XC_CONFIRM".into(), "QV1S0".into()), ("XC_DIFFERENCE".into(), "QV2S0".into()), ("XC_SIZE".into(), "QV3S0".into()), ("XC_SWAP".into(), "QV4S0 {product}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exchange_selector().product("SHIRT").colors(vec!["SAND".into()]).sizes(vec!["M".into(), "L".into()]).differences(vec![0.0, 4.0]).currency("USD").on_confirm(move |e: &ExchangeSelectorEvent| { let ExchangeSelectorEvent::Confirm(c, s) = e; said.set(format!("swap {c} {s}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exchange_selector().product("SHIRT").colors(vec!["SAND".into()]).sizes(vec!["M".into(), "L".into()]).differences(vec![0.0, 4.0]).currency("USD").on_confirm(move |e: &ExchangeSelectorEvent| { let ExchangeSelectorEvent::Confirm(c, s) = e; said.set(format!("swap {c} {s}").into()) })))
}

#[test]
fn exchange_selector_overrides_copy() {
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
