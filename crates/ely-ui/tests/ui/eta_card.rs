//! 0708 EtaCard: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{eta_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(eta_card().window("14:00-16:00").confidence(0.8).stage(1)))
}

#[test]
fn eta_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:14:00-16:00").unwrap(), "missing {}; on screen: {:?}", "text:14:00-16:00", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EC_ARRIVED".into(), "QV0S0".into()), ("EC_CONFIDENCE".into(), "QV1S0".into()), ("EC_COUNTDOWN".into(), "QV2S0".into()), ("EC_DONE".into(), "QV3S0".into()), ("EC_FORMAT".into(), "QV4S0 {value}".into()), ("EC_LEGS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("EC_NEXT".into(), "QV6S0".into()), ("EC_NOW".into(), "QV7S0".into()), ("EC_STEP".into(), "QV8S0 {n} {total} {name} {state}".into()), ("EC_TITLE".into(), "QV9S0".into()), ("EC_UNITS".into(), "QV10S0 | QV10S1 | QV10S2 | QV10S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(eta_card().window("14:00-16:00").confidence(0.8).stage(1)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(eta_card().window("14:00-16:00").confidence(0.8).stage(1)))
}

#[test]
fn eta_card_overrides_copy() {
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
