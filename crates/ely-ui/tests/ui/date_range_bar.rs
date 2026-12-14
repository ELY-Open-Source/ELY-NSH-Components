//! 1065 DateRangeBar: generated from compose; renders and answers its checks.

use ely_nsh_saas::{date_range_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(date_range_bar().value("2026-12-01/2026-12-07").on_preset(move |i: &u32| said.set(format!("preset {i}").into()))))
}

#[test]
fn date_range_bar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:90D").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:preset 2").unwrap(), "missing {}; on screen: {:?}", "text:said:preset 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DR_COMPARE".into(), "QV0S0".into()), ("DR_KEYS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("DR_MONTHS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5 | QV2S6 | QV2S7 | QV2S8 | QV2S9 | QV2S10 | QV2S11".into()), ("DR_OFF".into(), "QV3S0".into()), ("DR_ON".into(), "QV4S0".into()), ("DR_PERIOD".into(), "QV5S0".into()), ("DR_PRESETS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("DR_RANGE".into(), "QV7S0".into()), ("DR_WEEKDAYS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3 | QV8S4 | QV8S5 | QV8S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(date_range_bar().value("2026-12-01/2026-12-07").on_preset(move |i: &u32| said.set(format!("preset {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(date_range_bar().value("2026-12-01/2026-12-07").on_preset(move |i: &u32| said.set(format!("preset {i}").into()))))
}

#[test]
fn date_range_bar_overrides_copy() {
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
