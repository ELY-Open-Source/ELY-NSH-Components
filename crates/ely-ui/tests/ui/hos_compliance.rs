//! 0773 HosCompliance: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{hos_compliance};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(hos_compliance().driver("ANA LUND").left(vec![3.5, 6.0, 41.0]).limits(vec![9.0, 13.0, 56.0]).violation("DAILY DRIVING LIMIT")))
}

#[test]
fn hos_compliance_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:DAILY DRIVING LIMIT").unwrap(), "missing {}; on screen: {:?}", "text:DAILY DRIVING LIMIT", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HS_BREAK".into(), "QV0S0".into()), ("HS_BREAK_NOW".into(), "QV1S0".into()), ("HS_CLOCKS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("HS_HOURS".into(), "QV3S0 {h} {value}".into()), ("HS_TITLE".into(), "QV4S0".into()), ("HS_UNITS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("HS_VIOLATION".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(hos_compliance().driver("ANA LUND").left(vec![3.5, 6.0, 41.0]).limits(vec![9.0, 13.0, 56.0]).violation("DAILY DRIVING LIMIT")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(hos_compliance().driver("ANA LUND").left(vec![3.5, 6.0, 41.0]).limits(vec![9.0, 13.0, 56.0]).violation("DAILY DRIVING LIMIT")))
}

#[test]
fn hos_compliance_overrides_copy() {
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
