//! 1019 EventCalendar: generated from compose; renders and answers its checks.

use ely_nsh_education::{event_calendar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(event_calendar().events(vec![vec!["2026-12-18".into(), "18:00".into(), "20:00".into(), "Winter concert".into(), "Hall".into()]]).kinds(vec!["Arts".into()])))
}

#[test]
fn event_calendar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:WINTER CONCERT").unwrap(), "missing {}; on screen: {:?}", "text:WINTER CONCERT", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EC_CONTROLS".into(), "QV0S0 | QV0S1".into()), ("EC_EMPTY".into(), "QV1S0".into()), ("EC_KINDS".into(), "QV2S0".into()), ("EC_LABEL".into(), "QV3S0".into()), ("EC_MONTH".into(), "QV4S0".into()), ("EC_MONTHS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 | QV5S6 | QV5S7 | QV5S8 | QV5S9 | QV5S10 | QV5S11".into()), ("EC_TODAY".into(), "QV6S0".into()), ("EC_WEEKDAYS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 | QV7S5 | QV7S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(event_calendar().events(vec![vec!["2026-12-18".into(), "18:00".into(), "20:00".into(), "Winter concert".into(), "Hall".into()]]).kinds(vec!["Arts".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(event_calendar().events(vec![vec!["2026-12-18".into(), "18:00".into(), "20:00".into(), "Winter concert".into(), "Hall".into()]]).kinds(vec!["Arts".into()])))
}

#[test]
fn event_calendar_overrides_copy() {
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
