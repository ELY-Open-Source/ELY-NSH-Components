//! 2161 TradeWindow: generated from compose; renders and answers its checks.

use ely_nsh_game::{trade_window};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trade_window().partner("Bo").mine(vec!["Rope".into()]).on_accept(move |v: &bool| said.set(format!("accept {v}").into())))))
}

#[test]
fn trade_window_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ACCEPT TRADE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:accept true").unwrap(), "missing {}; on screen: {:?}", "text:said:accept true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TW_ACCEPT".into(), "QV0S0".into()), ("TW_COIN".into(), "QV1S0".into()), ("TW_NO".into(), "QV2S0".into()), ("TW_NOTHING".into(), "QV3S0".into()), ("TW_THEIR_COIN".into(), "QV4S0 {n}".into()), ("TW_THEY_ACCEPTED".into(), "QV5S0".into()), ("TW_YES".into(), "QV6S0".into()), ("TW_YOU".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trade_window().partner("Bo").mine(vec!["Rope".into()]).on_accept(move |v: &bool| said.set(format!("accept {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trade_window().partner("Bo").mine(vec!["Rope".into()]).on_accept(move |v: &bool| said.set(format!("accept {v}").into())))))
}

#[test]
fn trade_window_overrides_copy() {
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
