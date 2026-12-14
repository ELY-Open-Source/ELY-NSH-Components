//! 0460 PriceAlertForm: generated from compose; renders and answers its checks.

use ely_nsh_finance::{price_alert_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(price_alert_form().symbol("AAPL").price(190.0).on_submit(move |e: &ely_nsh_finance::PriceAlertFormEvent| { let ely_nsh_finance::PriceAlertFormEvent::Submit(l, d, c, _) = e; said.set(format!("alert {l} {d} {}", c.len()).into()) })))
}

#[test]
fn price_alert_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CREATE ALERT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:alert 190 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:alert 190 0 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PA2_CHANNELS".into(), "QV0S0".into()), ("PA2_CHANNEL_NAMES".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("PA2_DIRECTION".into(), "QV2S0".into()), ("PA2_DIRECTIONS".into(), "QV3S0 | QV3S1".into()), ("PA2_LEVEL".into(), "QV4S0".into()), ("PA2_NO_CHANNEL".into(), "QV5S0".into()), ("PA2_OFF".into(), "QV6S0".into()), ("PA2_ON".into(), "QV7S0".into()), ("PA2_PUSH".into(), "QV8S0".into()), ("PA2_REPEAT".into(), "QV9S0".into()), ("PA2_SET".into(), "QV10S0".into()), ("PA2_TITLE".into(), "QV11S0 {symbol}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(price_alert_form().symbol("AAPL").price(190.0).on_submit(move |e: &ely_nsh_finance::PriceAlertFormEvent| { let ely_nsh_finance::PriceAlertFormEvent::Submit(l, d, c, _) = e; said.set(format!("alert {l} {d} {}", c.len()).into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(price_alert_form().symbol("AAPL").price(190.0).on_submit(move |e: &ely_nsh_finance::PriceAlertFormEvent| { let ely_nsh_finance::PriceAlertFormEvent::Submit(l, d, c, _) = e; said.set(format!("alert {l} {d} {}", c.len()).into()) })))
}

#[test]
fn price_alert_form_overrides_copy() {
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
