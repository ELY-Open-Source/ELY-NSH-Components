//! 0507 NearbyTransfer: generated from compose; renders and answers its checks.

use ely_nsh_banking::{nearby_transfer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(nearby_transfer().name("ANA").strength(4).amount(20.0).currency("USD")))
}

#[test]
fn nearby_transfer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Paired Connected").unwrap(), "missing {}; on screen: {:?}", "label:Paired Connected", app.screen().texts());
    assert!(app.screen().matches("label:Amount to send 20.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Amount to send 20.00 USD", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("NT_AMOUNT".into(), "QV0S0".into()), ("NT_BARS".into(), "QV1S0 | QV1S1 {bars} {total}".into()), ("NT_HOLD".into(), "QV2S0".into()), ("NT_NEAR".into(), "QV3S0".into()), ("NT_OFF".into(), "QV4S0".into()), ("NT_ON".into(), "QV5S0".into()), ("NT_PAIRED".into(), "QV6S0".into()), ("NT_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(nearby_transfer().name("ANA").strength(4).amount(20.0).currency("USD")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(nearby_transfer().name("ANA").strength(4).amount(20.0).currency("USD")))
}

#[test]
fn nearby_transfer_overrides_copy() {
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
