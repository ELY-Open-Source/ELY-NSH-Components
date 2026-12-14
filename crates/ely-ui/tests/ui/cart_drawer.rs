//! 0627 CartDrawer: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{cart_drawer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cart_drawer().names(vec!["LAMP".into()]).quantities(vec![2]).prices(vec![49.0]).currency("USD").on_checkout(move || said.set("checkout".into()))))
}

#[test]
fn cart_drawer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OPEN CART").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:Subtotal 98.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Subtotal 98.00 USD", app.screen().texts());
    app.press("text:CHECKOUT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:checkout").unwrap(), "missing {}; on screen: {:?}", "text:said:checkout", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CD_CHECKOUT".into(), "QV0S0".into()), ("CD_CLOSE".into(), "QV1S0".into()), ("CD_COUNT".into(), "QV2S0".into()), ("CD_COUNT_SAY".into(), "QV3S0 {n}".into()), ("CD_EMPTY".into(), "QV4S0".into()), ("CD_EMPTY_BODY".into(), "QV5S0".into()), ("CD_GRABBER".into(), "QV6S0".into()), ("CD_LINE".into(), "QV7S0 {n} {amount}".into()), ("CD_OPEN".into(), "QV8S0".into()), ("CD_REMOVE".into(), "QV9S0 {name}".into()), ("CD_SUBTOTAL".into(), "QV10S0".into()), ("CD_TITLE".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cart_drawer().names(vec!["LAMP".into()]).quantities(vec![2]).prices(vec![49.0]).currency("USD").on_checkout(move || said.set("checkout".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cart_drawer().names(vec!["LAMP".into()]).quantities(vec![2]).prices(vec![49.0]).currency("USD").on_checkout(move || said.set("checkout".into()))))
}

#[test]
fn cart_drawer_overrides_copy() {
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
