//! 2045 PayoutDashboard: generated from compose; renders and answers its checks.

use ely_nsh_media::{payout_dashboard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(payout_dashboard().balance(120.0).floor(100.0).currency("EUR").on_withdraw(move || said.set("withdraw".into())))))
}

#[test]
fn payout_dashboard_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:WITHDRAW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:withdraw").unwrap(), "missing {}; on screen: {:?}", "text:said:withdraw", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PO_BALANCE".into(), "QV0S0".into()), ("PO_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("PO_EMPTY".into(), "QV2S0".into()), ("PO_FLOOR".into(), "QV3S0 {amount}".into()), ("PO_FORMAT".into(), "QV4S0 {value}".into()), ("PO_HISTORY".into(), "QV5S0".into()), ("PO_SORT".into(), "QV6S0 {column}".into()), ("PO_WITHDRAW".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(payout_dashboard().balance(120.0).floor(100.0).currency("EUR").on_withdraw(move || said.set("withdraw".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(payout_dashboard().balance(120.0).floor(100.0).currency("EUR").on_withdraw(move || said.set("withdraw".into())))))
}

#[test]
fn payout_dashboard_overrides_copy() {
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
