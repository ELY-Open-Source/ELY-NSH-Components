//! 2526 CivicCalendar: generated from compose; renders and answers its checks.

use ely_nsh_gov::{civic_calendar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(civic_calendar().day("2026-12-09").events(vec![vec!["2026-12-09".into(), "10:00".into(), "Tree planting".into(), "Hill Park".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn civic_calendar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Tree planting$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CV_DAY".into(), "QV0S0".into()), ("CV_LINE".into(), "QV1S0 {time} {place}".into()), ("CV_MONTH".into(), "QV2S0".into()), ("CV_MONTHS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5 | QV3S6 | QV3S7 | QV3S8 | QV3S9 | QV3S10 | QV3S11".into()), ("CV_MONTH_KEYS".into(), "QV4S0 | QV4S1".into()), ("CV_NONE".into(), "QV5S0".into()), ("CV_WEEKDAYS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(civic_calendar().day("2026-12-09").events(vec![vec!["2026-12-09".into(), "10:00".into(), "Tree planting".into(), "Hill Park".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(civic_calendar().day("2026-12-09").events(vec![vec!["2026-12-09".into(), "10:00".into(), "Tree planting".into(), "Hill Park".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn civic_calendar_overrides_copy() {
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
