//! 0433 EconomicCalendar: generated from compose; renders and answers its checks.

use ely_nsh_finance::{economic_calendar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(economic_calendar().start("2026-05-04").releases(vec![vec!["0".into(), "08:30".into(), "09:00".into(), "CPI".into()]])))
}

#[test]
fn economic_calendar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Impact level").unwrap(), "missing {}; on screen: {:?}", "label:Impact level", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EV_IMPACT".into(), "QV0S0".into()), ("EV_LEVELS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("EV_NOW".into(), "QV2S0".into()), ("EV_TITLE".into(), "QV3S0".into()), ("EV_WEEKDAYS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5 | QV4S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(economic_calendar().start("2026-05-04").releases(vec![vec!["0".into(), "08:30".into(), "09:00".into(), "CPI".into()]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(economic_calendar().start("2026-05-04").releases(vec![vec!["0".into(), "08:30".into(), "09:00".into(), "CPI".into()]])))
}

#[test]
fn economic_calendar_overrides_copy() {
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
