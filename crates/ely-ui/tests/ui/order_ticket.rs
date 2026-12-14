//! 0380 OrderTicket: generated from compose; renders and answers its checks.

use ely_nsh_finance::{order_ticket};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_ticket().symbol("AAPL").price(10.0).power(1000.0).on_submit(move |e: &ely_nsh_finance::OrderTicketEvent| { let ely_nsh_finance::OrderTicketEvent::Submit(s, k, q, _) = e; said.set(format!("send {s} {k} {q}").into()) })))
}

#[test]
fn order_ticket_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:10.00").unwrap(), "missing {}; on screen: {:?}", "text:10.00", app.screen().texts());
    app.press("text:SUBMIT BUY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send 0 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:send 0 0 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OT_DAY".into(), "QV0S0".into()), ("OT_GTC".into(), "QV1S0".into()), ("OT_IOC".into(), "QV2S0".into()), ("OT_LIMIT".into(), "QV3S0".into()), ("OT_QTY".into(), "QV4S0".into()), ("OT_SEND_BUY".into(), "QV5S0".into()), ("OT_SEND_SELL".into(), "QV6S0".into()), ("OT_SHORT".into(), "QV7S0".into()), ("OT_SIDE".into(), "QV8S0".into()), ("OT_SIDES".into(), "QV9S0 | QV9S1".into()), ("OT_SUMMARY".into(), "QV10S0".into()), ("OT_TERMS".into(), "QV11S0 | QV11S1".into()), ("OT_TIF".into(), "QV12S0".into()), ("OT_TYPE".into(), "QV13S0".into()), ("OT_TYPES".into(), "QV14S0 | QV14S1 | QV14S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_ticket().symbol("AAPL").price(10.0).power(1000.0).on_submit(move |e: &ely_nsh_finance::OrderTicketEvent| { let ely_nsh_finance::OrderTicketEvent::Submit(s, k, q, _) = e; said.set(format!("send {s} {k} {q}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_ticket().symbol("AAPL").price(10.0).power(1000.0).on_submit(move |e: &ely_nsh_finance::OrderTicketEvent| { let ely_nsh_finance::OrderTicketEvent::Submit(s, k, q, _) = e; said.set(format!("send {s} {k} {q}").into()) })))
}

#[test]
fn order_ticket_overrides_copy() {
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
