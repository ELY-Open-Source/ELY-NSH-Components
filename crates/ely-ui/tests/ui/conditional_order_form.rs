//! 0391 ConditionalOrderForm: generated from compose; renders and answers its checks.

use ely_nsh_finance::{conditional_order_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(conditional_order_form().symbol("AAPL").price(100.0).on_submit(move |e: &ely_nsh_finance::ConditionalOrderFormEvent| { let ely_nsh_finance::ConditionalOrderFormEvent::Submit(t, c, h, s, q) = e; said.set(format!("arm {t} {c} {h} {s} {q}").into()) })))
}

#[test]
fn conditional_order_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ARM ORDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:arm 0 0 100 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:arm 0 0 100 0 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CO_ARM".into(), "QV0S0".into()), ("CO_COMPARE".into(), "QV1S0".into()), ("CO_COMPARES".into(), "QV2S0 | QV2S1".into()), ("CO_QTY".into(), "QV3S0".into()), ("CO_READBACK".into(), "QV4S0 {trigger} {compare} {threshold} {side} {qty} {symbol}".into()), ("CO_SIDE".into(), "QV5S0".into()), ("CO_SIDES".into(), "QV6S0 | QV6S1".into()), ("CO_THRESHOLD".into(), "QV7S0".into()), ("CO_TITLE".into(), "QV8S0".into()), ("CO_TRIGGER".into(), "QV9S0".into()), ("CO_TRIGGERS".into(), "QV10S0 | QV10S1 | QV10S2 | QV10S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(conditional_order_form().symbol("AAPL").price(100.0).on_submit(move |e: &ely_nsh_finance::ConditionalOrderFormEvent| { let ely_nsh_finance::ConditionalOrderFormEvent::Submit(t, c, h, s, q) = e; said.set(format!("arm {t} {c} {h} {s} {q}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(conditional_order_form().symbol("AAPL").price(100.0).on_submit(move |e: &ely_nsh_finance::ConditionalOrderFormEvent| { let ely_nsh_finance::ConditionalOrderFormEvent::Submit(t, c, h, s, q) = e; said.set(format!("arm {t} {c} {h} {s} {q}").into()) })))
}

#[test]
fn conditional_order_form_overrides_copy() {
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
