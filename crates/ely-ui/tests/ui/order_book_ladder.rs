//! 0365 OrderBookLadder: generated from compose; renders and answers its checks.

use ely_nsh_finance::{order_book_ladder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_book_ladder().bids(vec![vec![189.30, 400.0], vec![189.29, 900.0]]).asks(vec![vec![189.31, 300.0]]).decimals(2u32)
    .on_price(move |p: &f64| said.set(format!("price {p}").into()))))
}

#[test]
fn order_book_ladder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:189.29").unwrap(), "missing {}; on screen: {:?}", "text:189.29", app.screen().texts());
    app.press("text:189.29").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:price 189.29").unwrap(), "missing {}; on screen: {:?}", "text:said:price 189.29", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OB_ASK".into(), "QV0S0".into()), ("OB_ASK_SIZE".into(), "QV1S0".into()), ("OB_BID".into(), "QV2S0".into()), ("OB_BID_SIZE".into(), "QV3S0".into()), ("OB_IMBALANCE".into(), "QV4S0".into()), ("OB_READOUT".into(), "QV5S0 {value}".into()), ("OB_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_book_ladder().bids(vec![vec![189.30, 400.0], vec![189.29, 900.0]]).asks(vec![vec![189.31, 300.0]]).decimals(2u32)
    .on_price(move |p: &f64| said.set(format!("price {p}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_book_ladder().bids(vec![vec![189.30, 400.0], vec![189.29, 900.0]]).asks(vec![vec![189.31, 300.0]]).decimals(2u32)
    .on_price(move |p: &f64| said.set(format!("price {p}").into()))))
}

#[test]
fn order_book_ladder_overrides_copy() {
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
