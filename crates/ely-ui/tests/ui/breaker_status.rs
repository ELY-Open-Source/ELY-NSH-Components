//! 2301 BreakerStatus: generated from compose; renders and answers its checks.

use ely_nsh_energy::{breaker_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(breaker_status().name("Q12").checked(true).ratings(vec!["2000 A".into()]))))
}

#[test]
fn breaker_status_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Q12 Closed/i").unwrap(), "missing {}; on screen: {:?}", "label:/Q12 Closed/i", app.screen().texts());
    assert!(app.screen().matches("text:2000 A").unwrap(), "missing {}; on screen: {:?}", "text:2000 A", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BS_CLOSE".into(), "QV0S0".into()), ("BS_CLOSED".into(), "QV1S0".into()), ("BS_OPEN".into(), "QV2S0".into()), ("BS_RATINGS".into(), "QV3S0".into()), ("BS_SINCE".into(), "QV4S0".into()), ("BS_TERMS".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("BS_TRIP".into(), "QV6S0".into()), ("BS_UNITS".into(), "QV7S0 | QV7S1 {n} | QV7S2 {n} | QV7S3 {n} | QV7S4 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(breaker_status().name("Q12").checked(true).ratings(vec!["2000 A".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(breaker_status().name("Q12").checked(true).ratings(vec!["2000 A".into()]))))
}

#[test]
fn breaker_status_overrides_copy() {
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
