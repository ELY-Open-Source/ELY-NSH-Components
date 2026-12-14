//! 2018 ScheduledPublish: generated from compose; renders and answers its checks.

use ely_nsh_media::{scheduled_publish};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scheduled_publish().when("2026-12-18T09:00").zone("CET").on_schedule(move |w: &String| said.set(format!("at {w}").into())))))
}

#[test]
fn scheduled_publish_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SCHEDULE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:at 2026-12-18T09:00").unwrap(), "missing {}; on screen: {:?}", "text:said:at 2026-12-18T09:00", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SD_IN".into(), "QV0S0".into()), ("SD_KEYS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("SD_LIVE".into(), "QV2S0".into()), ("SD_MONTHS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5 | QV3S6 | QV3S7 | QV3S8 | QV3S9 | QV3S10 | QV3S11".into()), ("SD_SCHEDULE".into(), "QV4S0".into()), ("SD_UNITS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("SD_WEEKDAYS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6".into()), ("SD_WHEN".into(), "QV7S0".into()), ("SD_ZONE".into(), "QV8S0 {zone}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_media::copy::register();
    ely_nsh_base::copy::set("media", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scheduled_publish().when("2026-12-18T09:00").zone("CET").on_schedule(move |w: &String| said.set(format!("at {w}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_media::copy::register(); ely_nsh_base::copy::set("media", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scheduled_publish().when("2026-12-18T09:00").zone("CET").on_schedule(move |w: &String| said.set(format!("at {w}").into())))))
}

#[test]
fn scheduled_publish_overrides_copy() {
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
