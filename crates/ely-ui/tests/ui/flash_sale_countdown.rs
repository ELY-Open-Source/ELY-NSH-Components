//! 0665 FlashSaleCountdown: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{flash_sale_countdown};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(flash_sale_countdown().ends(0.0).claimed(0.6).price("$29").was("$49").on_buy(move || said.set("buy".into()))))
}

#[test]
fn flash_sale_countdown_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$29").unwrap(), "missing {}; on screen: {:?}", "text:$29", app.screen().texts());
    app.press("text:CLAIM DEAL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:buy").unwrap(), "missing {}; on screen: {:?}", "text:said:buy", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FL_BUY".into(), "QV0S0".into()), ("FL_CLAIMED".into(), "QV1S0".into()), ("FL_CLAIMED_FORMAT".into(), "QV2S0 {value}".into()), ("FL_ENDS".into(), "QV3S0".into()), ("FL_OVER".into(), "QV4S0".into()), ("FL_TITLE".into(), "QV5S0".into()), ("FL_UNITS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("FL_WAS".into(), "QV7S0 {price}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(flash_sale_countdown().ends(0.0).claimed(0.6).price("$29").was("$49").on_buy(move || said.set("buy".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(flash_sale_countdown().ends(0.0).claimed(0.6).price("$29").was("$49").on_buy(move || said.set("buy".into()))))
}

#[test]
fn flash_sale_countdown_overrides_copy() {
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
