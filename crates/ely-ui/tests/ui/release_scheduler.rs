//! 1385 ReleaseScheduler: generated from compose; renders and answers its checks.

use ely_nsh_audio::{release_scheduler};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(release_scheduler().date("2026-12-18").stores(vec!["Spotify".into(), "Bandcamp".into()]).on_schedule(move || said.set("schedule".into())))))
}

#[test]
fn release_scheduler_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SCHEDULE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:schedule").unwrap(), "missing {}; on screen: {:?}", "text:said:schedule", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RL_COUNTDOWN".into(), "QV0S0".into()), ("RL_DATE".into(), "QV1S0".into()), ("RL_GO".into(), "QV2S0".into()), ("RL_KEYS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("RL_MONTHS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5 | QV4S6 | QV4S7 | QV4S8 | QV4S9 | QV4S10 | QV4S11".into()), ("RL_OUT".into(), "QV5S0".into()), ("RL_STORES".into(), "QV6S0".into()), ("RL_UNITS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("RL_WEEKDAYS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3 | QV8S4 | QV8S5 | QV8S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(release_scheduler().date("2026-12-18").stores(vec!["Spotify".into(), "Bandcamp".into()]).on_schedule(move || said.set("schedule".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(release_scheduler().date("2026-12-18").stores(vec!["Spotify".into(), "Bandcamp".into()]).on_schedule(move || said.set("schedule".into())))))
}

#[test]
fn release_scheduler_overrides_copy() {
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
