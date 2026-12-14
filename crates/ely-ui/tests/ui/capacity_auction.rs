//! 2374 CapacityAuction: generated from compose; renders and answers its checks.

use ely_nsh_energy::{capacity_auction};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(capacity_auction().round(1).offer(240.0).on_offer(move |v: &f64| said.set(format!("offer {v}").into())))))
}

#[test]
fn capacity_auction_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBMIT OFFER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:offer 240").unwrap(), "missing {}; on screen: {:?}", "text:said:offer 240", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CK_CLOSED".into(), "QV0S0".into()), ("CK_CLOSES".into(), "QV1S0".into()), ("CK_COMPLETE".into(), "QV2S0".into()), ("CK_CURRENT".into(), "QV3S0".into()), ("CK_MW".into(), "QV4S0".into()), ("CK_OFFER".into(), "QV5S0".into()), ("CK_PRICE".into(), "QV6S0".into()), ("CK_ROUNDS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("CK_STEP".into(), "QV8S0 {n} {total} {name} {state}".into()), ("CK_SUBMIT".into(), "QV9S0".into()), ("CK_UNIT".into(), "QV10S0".into()), ("CK_UNITS".into(), "QV11S0 | QV11S1 | QV11S2 | QV11S3".into()), ("CK_UPCOMING".into(), "QV12S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(capacity_auction().round(1).offer(240.0).on_offer(move |v: &f64| said.set(format!("offer {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(capacity_auction().round(1).offer(240.0).on_offer(move |v: &f64| said.set(format!("offer {v}").into())))))
}

#[test]
fn capacity_auction_overrides_copy() {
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
