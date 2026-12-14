//! 0469 MarketDataAgreement: generated from compose; renders and answers its checks.

use ely_nsh_finance::{market_data_agreement};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(market_data_agreement().terms(vec!["Data is for personal use.".into()]).on_decline(move || said.set("decline".into()))))
}

#[test]
fn market_data_agreement_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DECLINE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:decline").unwrap(), "missing {}; on screen: {:?}", "text:said:decline", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MD_ACCEPT".into(), "QV0S0".into()), ("MD_DECLINE".into(), "QV1S0".into()), ("MD_HINT".into(), "QV2S0".into()), ("MD_OPTIONAL".into(), "QV3S0".into()), ("MD_REQUIRED".into(), "QV4S0".into()), ("MD_STATUS".into(), "QV5S0".into()), ("MD_STATUSES".into(), "QV6S0 | QV6S1".into()), ("MD_STATUS_HINTS".into(), "QV7S0 | QV7S1".into()), ("MD_TITLE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(market_data_agreement().terms(vec!["Data is for personal use.".into()]).on_decline(move || said.set("decline".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(market_data_agreement().terms(vec!["Data is for personal use.".into()]).on_decline(move || said.set("decline".into()))))
}

#[test]
fn market_data_agreement_overrides_copy() {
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
