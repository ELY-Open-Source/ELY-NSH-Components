//! 0918 SpO2Gauge: generated from compose; renders and answers its checks.

use ely_nsh_medical::{sp_o2_gauge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sp_o2_gauge().value(88.0).pulse(96.0).alarm(90.0)))
}

#[test]
fn sp_o2_gauge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Rest, recheck sensor placement, and seek medical advice if below 92%.").unwrap(), "missing {}; on screen: {:?}", "text:Rest, recheck sensor placement, and seek medical advice if below 92%.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OX_BPM".into(), "QV0S0".into()), ("OX_LOW".into(), "QV1S0".into()), ("OX_LOW_BODY".into(), "QV2S0".into()), ("OX_MARKS".into(), "QV3S0 | QV3S1".into()), ("OX_PERCENT".into(), "QV4S0".into()), ("OX_PULSE".into(), "QV5S0".into()), ("OX_SPO2".into(), "QV6S0".into()), ("OX_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sp_o2_gauge().value(88.0).pulse(96.0).alarm(90.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sp_o2_gauge().value(88.0).pulse(96.0).alarm(90.0)))
}

#[test]
fn sp_o2_gauge_overrides_copy() {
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
