//! 0771 TemperatureLog: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{temperature_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(temperature_log().ticks(vec!["08:00".into(), "09:00".into()]).readings(vec![4.0, 9.5]).limits(vec![2.0, 8.0]).excursions(vec!["09:00 · 25 MIN".into()])))
}

#[test]
fn temperature_log_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:09:00 · 25 MIN").unwrap(), "missing {}; on screen: {:?}", "text:09:00 · 25 MIN", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TG_CHART".into(), "QV0S0".into()), ("TG_EXCURSIONS".into(), "QV1S0".into()), ("TG_IN".into(), "QV2S0".into()), ("TG_NONE".into(), "QV3S0".into()), ("TG_OUT".into(), "QV4S0".into()), ("TG_RANGE".into(), "QV5S0".into()), ("TG_SERIES".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("TG_UNIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(temperature_log().ticks(vec!["08:00".into(), "09:00".into()]).readings(vec![4.0, 9.5]).limits(vec![2.0, 8.0]).excursions(vec!["09:00 · 25 MIN".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(temperature_log().ticks(vec!["08:00".into(), "09:00".into()]).readings(vec![4.0, 9.5]).limits(vec![2.0, 8.0]).excursions(vec!["09:00 · 25 MIN".into()])))
}

#[test]
fn temperature_log_overrides_copy() {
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
