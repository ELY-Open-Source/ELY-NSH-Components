//! 0465 TradingPermissionsCard: generated from compose; renders and answers its checks.

use ely_nsh_finance::{trading_permissions_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trading_permissions_card().on_request(move |p: &Vec<String>| said.set(format!("request {}", p.len()).into()))))
}

#[test]
fn trading_permissions_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REQUEST ACCESS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:request 0").unwrap(), "missing {}; on screen: {:?}", "text:said:request 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TP_HINTS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("TP_PERMISSIONS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4".into()), ("TP_REQUEST".into(), "QV2S0".into()), ("TP_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trading_permissions_card().on_request(move |p: &Vec<String>| said.set(format!("request {}", p.len()).into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trading_permissions_card().on_request(move |p: &Vec<String>| said.set(format!("request {}", p.len()).into()))))
}

#[test]
fn trading_permissions_card_overrides_copy() {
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
